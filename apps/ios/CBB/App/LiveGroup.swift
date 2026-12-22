// SPDX-License-Identifier: AGPL-3.0-only

import AVFoundation
import CBBKit
import CryptoKit
import Foundation
import LocalAuthentication
import Network
import os
import Security
import UIKit
import UniformTypeIdentifiers
import UserNotifications

private let relayLog = Logger(subsystem: "tools.cbb", category: "relay")
private let browseLog = Logger(subsystem: "tools.cbb", category: "browse")
private let pairLog = Logger(subsystem: "tools.cbb", category: "pair")
private let modeLog = Logger(subsystem: "tools.cbb", category: "mode")
private let keysLog = Logger(subsystem: "tools.cbb", category: "keys")
private let imageLog = Logger(subsystem: "tools.cbb", category: "images")
private let syncLog = Logger(subsystem: "tools.cbb", category: "sync")

/// The recovery sheet of a new group: its QR code and its text, which the
/// app shows once and keeps nowhere.
struct RecoverySheet: Equatable, Sendable {
    var qr: String
    var text: String
}

/// The recovery key the person gives to change the root: the sheet's QR
/// code or its typed text, or the PIN of a YubiKey that holds it.
enum RecoveryInput: Equatable, Sendable {
    case qr(String)
    case text(String)
    case card(pin: String)
}

/// A device that proved it knows an invitation's secret, which the person
/// admits or not: its name, its system and the fingerprint it shows.
struct Asking: Equatable, Sendable {
    var name: String
    var os: String
    var fingerprint: String
}

/// The phone's group (docs/protocol.md, section 9), through the app API's
/// engine inside the app (docs/api.md, "The engine inside the app"): the
/// engine runs the member, the pairing and the processes on the group in
/// the app group's folder; the phone keeps its keys and signs for the
/// engine, the member key in the keychain, the root or admin key in the
/// Secure Enclave and only after Face ID or the passcode (a keychain key
/// where there is no Secure Enclave, as in the simulator). It finds the
/// computers with Bonjour and hands their addresses to the engine, and
/// announces its own home window.
///
/// The screens call it on the main actor; the engine's calls block, so they
/// run off it, and its events come back to it in order.
@MainActor
final class LiveGroup: GroupController {
    /// Something in the engine broke (its `engine_bug` event): what broke,
    /// for the bug report, which takes the engine's own recent lines
    /// (docs/core-api.md, "Bug reports"); the engine starts the member again
    /// by itself.
    var onPanic: ((String) -> Void)?
    enum Failure: Error, Equatable {
        case unreachable, noNetwork, timedOut, notAdmin, notRoot, noWindow, twoWindows, needsRoot, noGroup, rootLeaves([String]), hubUnreachable
        /// The device a command or a fetch needs is not connected, nor is a
        /// hub that passes it on.
        case notConnected
        /// An admin muted this phone: its copies do not reach the group.
        case muted
        /// The device keeps its keys in a file (D-151), or is a rootless
        /// install (D-79): it is never an admin.
        case fileKey, rootless
        /// The group requires attestation, which this phone's own key does
        /// not pass.
        case belowKeyLevel
    }

    /// A device refused a command (docs/protocol.md, section 15): why is
    /// the catalogue's word the app gives advice for (docs/reference/errors.md,
    /// "Refused commands"), empty for one it does not know; reason is the
    /// device's own text, for the log; device is its name.
    struct CommandRefused: Error {
        let reason: String
        var why = ""
        var device = ""
    }

    /// The clipboard holds something the app could not read as text: the
    /// paste was not allowed, or it is not text. The button leaves it as it
    /// is rather than put an older text over it.
    struct ClipboardUnreadable: Error {
        let items: Int
        let hasStrings: Bool
        let types: [String]
        let changeCount: Int
    }

    nonisolated static let caLabel = "tools.cbb.group-root"
    /// The admin key of a phone that joined another phone's group.
    nonisolated static let adminLabel = "tools.cbb.admin"
    /// How long joining by the six digits browses for a home window, and
    /// then for a second one.
    static let browseFor: TimeInterval = 10
    static let pairingSettle: TimeInterval = 2
    /// How long one Face ID check covers the root key's signatures for the
    /// actions that follow it: 30 seconds, as on every device (docs/design.md,
    /// "Confirming admin actions").
    static let authorizedFor: TimeInterval = 30
    static let memberLabel = Shared.memberLabel
    /// Whether the root and admin keys live in the Secure Enclave behind
    /// Face ID. The simulator reports a Secure Enclave but cannot make a key
    /// that needs user presence, so there they are keychain keys.
    nonisolated static var secureEnclave: Bool {
        #if targetEnvironment(simulator)
        return false
        #else
        return SecureEnclave.isAvailable
        #endif
    }
    /// The label under which the phone notes that its watch keeps the
    /// password of the key under a label (D-145): set once the watch took
    /// it, cleared when the watch forgets it or the key goes.
    nonisolated static func watchKeepsKey(_ label: String) -> String { "watchKeepsPassword.\(label)" }

    /// Makes the root or the admin key under label: in the Secure Enclave,
    /// where there is one, with a new application password that the phone
    /// keeps behind Face ID and its watch may keep a copy of (D-145).
    @discardableResult
    nonisolated static func makeGroupKey(label: String) throws -> SecKey {
        UserDefaults.standard.removeObject(forKey: watchKeepsKey(label))
        guard secureEnclave else { return try KeychainIdentity.makeKey(label: label) }
        let password = try KeyPassword.random()
        try KeyPassword.save(password, label: label)
        do {
            return try KeychainIdentity.makeKey(label: label, secureEnclave: true, password: password)
        } catch {
            KeyPassword.remove(label: label)
            throw error
        }
    }

    /// The password the person's watch sent with an action it confirmed on
    /// the wrist, while the phone runs that action (WatchLink.near): it
    /// opens the phone's key in place of Face ID (D-145).
    @TaskLocal static var watchPassword: Data?
    /// The context that holds the watch's password for its last action.
    private var watchContext: AnyObject?

    /// Whether the watch near this phone may act with its rights: it holds
    /// a root or an admin key whose password the watch keeps.
    var watchActsNear: Bool {
        guard isAdmin, let label = groupKeyLabel else { return false }
        return UserDefaults.standard.bool(forKey: Self.watchKeepsKey(label)) && KeyPassword.exists(label: label)
    }

    /// Whether the key this phone holds by its role has a password, so that
    /// its watch can keep one: a key made before D-145 has none.
    var keyHasPassword: Bool {
        guard isAdmin, let label = groupKeyLabel else { return false }
        return KeyPassword.exists(label: label)
    }

    /// The password of the key this phone holds by its role, after Face ID,
    /// for its watch to keep (D-145); the phone notes that the watch keeps
    /// it once it answers (watchKept).
    func passwordForWatch() async throws -> Data {
        guard isAdmin, let label = groupKeyLabel else { throw Failure.notAdmin }
        let context = try await authorized(reason: String(localized: "Let your Apple Watch approve this iPhone's actions", bundle: .app))
        guard let p = try KeyPassword.load(label: label, context: context) else { throw Failure.notAdmin }
        return p
    }

    /// Notes whether the watch keeps the password of the key this phone
    /// holds by its role.
    func watchKept(_ keeps: Bool) {
        guard let label = groupKeyLabel else { return }
        UserDefaults.standard.set(keeps, forKey: Self.watchKeepsKey(label))
    }

    func near(_ devices: [String]) {
        guard let engine else { return }
        var n = Cbb_Api_V1_HostNear()
        n.devices = devices.compactMap { Data(hex: $0) }
        Task.detached {
            do { _ = try engine.call(.hostNear(n)) } catch {
                relayLog.error("near devices: \(String(reflecting: error), privacy: .public)")
            }
        }
    }

    /// How long the button waits for a computer to connect before it says
    /// none is, in milliseconds.
    static let connectWaitMS: UInt32 = 5000
    /// How often the phone reads the push face and renewals the member
    /// keeps, which come without an event.
    static let pushPoll: Duration = .seconds(15)
    /// The member port the phone takes members on on the local network, as the
    /// computers'; another when it is taken.
    static let memberPort: UInt32 = 8764

    let file: URL
    /// The engine; nil when it did not start (the log says why).
    private var engine: Engine?
    private let host = PhoneHost()
    /// Whether the engine runs a group.
    private var inGroup = false {
        // Share opens no engine and reads it there.
        didSet { Shared.hasGroup = inGroup }
    }
    /// The group as the engine said it last; nil outside a group.
    private var snapshot: Cbb_Api_V1_GroupSnapshotResult?
    /// The group's devices as the engine listed them last, this phone among
    /// them.
    private var list: [Cbb_Api_V1_Device] = []
    /// This phone's device ID in hex, once it is in a group.
    private var me: String?
    /// This phone's standing (its sync and its mute) as the engine said it
    /// last.
    private var standing: Cbb_Api_V1_Standing?
    /// The app's state as the engine sent it last (docs/api.md, "The app's
    /// state"): everything the screens show comes from it.
    private var state: Cbb_Api_V1_AppState?
    /// What runs on the main actor after each new revision of the state.
    private var onChange: (@MainActor () -> Void)?

    func observe(_ changed: @escaping @MainActor () -> Void) { onChange = changed }
    private var events: Task<Void, Never>?
    private var poll: Task<Void, Never>?
    private var browser: BonjourBrowser?
    private var relay: Relay?
    /// Whether the app is in front.
    private var foreground = false
    /// Whether the app is in the background, where the member closes its
    /// connections and makes none, but for a background refresh.
    private var background = false
    /// This phone's own sync mode.
    let modeBox: ModeBox
    /// The user's last Face ID check, good for authorizedFor.
    private let authorization = Authorization(lasts: LiveGroup.authorizedFor)

    /// What this phone says about itself: an iPhone or an iPad, its iOS and
    /// the app's version; iOS gives apps no MAC address.
    static var ownDevice: Member.DeviceInfo {
        Member.DeviceInfo(form: UIDevice.current.userInterfaceIdiom == .pad ? "tablet" : "phone",
                          osVersion: UIDevice.current.systemVersion,
                          version: Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String)
    }

    /// In the app group's container, where the share extension reads it.
    nonisolated static var defaultFile: URL { Shared.groupFile }

    init(file: URL = LiveGroup.defaultFile) {
        self.file = file
        modeBox = ModeBox(url: file.deletingLastPathComponent().appendingPathComponent("mode"))
        let stream = host.events
        events = Task { @MainActor [weak self] in
            for await e in stream { self?.onEvent(e) }
        }
        open()
        // The phone locked with the app in front: the keys sign without
        // asking no more, as when the app goes to the background.
        let authorization = authorization
        NotificationCenter.default.addObserver(forName: UIApplication.protectedDataWillBecomeUnavailableNotification,
                                               object: nil, queue: nil) { _ in authorization.end() }
    }

    var hasGroup: Bool { inGroup }

    /// The group's tag, the first 8 bytes of its ID in hex; nil without a
    /// group.
    var groupTag: String? {
        guard let g = snapshot?.group, let id = Data(base64Encoded: g), id.count >= 8 else { return nil }
        return id.prefix(8).hex
    }

    /// Whether this phone may add and remove devices: the root or an admin.
    /// A phone without a group makes one when it adds a computer.
    var isAdmin: Bool {
        guard inGroup else { return true }
        return snapshot?.role == .root || snapshot?.role == .admin
    }

    /// Whether this phone holds the group's root, which ends conflicts.
    var isRoot: Bool { inGroup && snapshot?.role == .root }

    // MARK: The engine

    /// What the phone does for the engine (Engine.Host): it signs with the
    /// member key, and with the root or admin key only while an action the
    /// person asked for holds it unlocked; it passes the engine's events
    /// on in order, logs its lines, and carries APDUs to the YubiKey of a
    /// card step.
    final class PhoneHost: Engine.Host, @unchecked Sendable {
        private let lock = NSLock()
        private var member: SecKeySigner?
        private var unlocked: [UUID: SecKeySigner] = [:]
        private var card: SmartCard?
        private let yield: AsyncStream<ApiEvent>.Continuation
        /// The engine's events, in the order it sent them.
        let events: AsyncStream<ApiEvent>

        init() {
            let (s, c) = AsyncStream<ApiEvent>.makeStream()
            (events, yield) = (s, c)
        }

        func setMember(_ s: SecKeySigner?) { lock.withLock { member = s } }

        /// Lets the key s sign for the engine until `lock(_:)` with the
        /// token it answers.
        func unlock(_ s: SecKeySigner) -> UUID {
            let t = UUID()
            lock.withLock { unlocked[t] = s }
            return t
        }

        func lock(_ token: UUID) { _ = lock.withLock { unlocked.removeValue(forKey: token) } }

        /// Runs body with c as the card the engine reaches.
        func with<T>(card c: SmartCard, _ body: () throws -> T) rethrows -> T {
            lock.withLock { card = c }
            defer { lock.withLock { card = nil } }
            return try body()
        }

        func sign(key: Data, digest: Data) throws -> Data {
            let (m, keys) = lock.withLock { (member, Array(unlocked.values)) }
            if let m, LiveGroup.point(m.publicKeyDER) == key { return try m.signature(digest: digest) }
            guard let s = keys.first(where: { LiveGroup.point($0.publicKeyDER) == key }) else {
                throw Engine.Failure(code: "app/locked", kind: .refused,
                                     message: "The group's key signs only for an action the person asked for.")
            }
            return try s.signature(digest: digest)
        }

        func event(_ event: ApiEvent) { yield.yield(event) }

        func log(_ line: String) {
            syncLog.notice("engine: \(line, privacy: .public)")
        }

        func transmit(_ apdu: Data, cap _: Int) -> Data? {
            // A YubiKey speaks APDUs here over NFC and USB-C alike: each
            // call carries one and gets its answer.
            guard let c = lock.withLock({ card }) else { return nil }
            do {
                return try c.transmit(apdu)
            } catch {
                syncLog.error("the YubiKey did not answer: \(String(reflecting: error), privacy: .public)")
                return nil
            }
        }
    }

    /// Sends op to the engine off the main actor and returns its answer; an
    /// error answer throws Engine.Failure.
    @discardableResult
    private func call(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? {
        guard let e = engine else { throw Failure.unreachable }
        return try await Task.detached(priority: .userInitiated) { try e.call(op) }.value
    }

    /// Sends op and returns what pick takes from the answer.
    private func ask<T: Sendable>(_ op: ApiRequest.OneOf_Op, _ what: String,
                                  _ pick: @escaping @Sendable (ApiResponse.OneOf_Result) -> T?) async throws -> T {
        guard let e = engine else { throw Failure.unreachable }
        return try await Task.detached(priority: .userInitiated) { try e.ask(op, what, pick) }.value
    }

    /// The engine's folder beside the group's file: the group's set, the
    /// clock's mark, the entry points and the copies with images or files.
    private var memberDir: URL { file.deletingLastPathComponent().appendingPathComponent("member", isDirectory: true) }

    /// Deletes what a group of CBB 0.6, or of a version before it, left on
    /// this phone beside the engine's folder, its keys too: the engine
    /// erases its folder itself. Nothing of such a group is read.
    private func eraseOldGroup() {
        let files = FileManager.default
        guard files.fileExists(atPath: file.path) || files.fileExists(atPath: memberDir.appendingPathComponent("group.cbor").path)
        else { return }
        deleteKeys()
        deleteBesideEngine()
        try? files.removeItem(at: file)
        syncLog.notice("the group of CBB 0.6 is erased")
    }

    /// Deletes every key the phone made for its group.
    private func deleteKeys() {
        for label in [Self.caLabel, Self.adminLabel, Self.memberLabel] {
            KeychainIdentity.removeKey(label: label)
            KeychainIdentity.removePublicKeys(label: label)
            KeychainIdentity.removeCertificates(label: label)
            KeyPassword.remove(label: label)
            UserDefaults.standard.removeObject(forKey: Self.watchKeepsKey(label))
        }
    }

    /// Deletes what lies beside the engine's folder for the group: what
    /// Share left for it, and an old group's files.
    private func deleteBesideEngine() {
        let dir = file.deletingLastPathComponent()
        for name in ["credentials.json", "entries.json", "attest-status", "share-queue", "mute.json"] {
            try? FileManager.default.removeItem(at: dir.appendingPathComponent(name))
        }
    }

    /// Opens the engine on the app's folder and, when it runs a group,
    /// starts finding the computers.
    private func open() {
        eraseOldGroup()
        let member: SecKeySigner
        do {
            member = try memberSigner()
            try FileManager.default.createDirectory(at: memberDir, withIntermediateDirectories: true)
            // The group's folder (the member's, the share queue) stays out
            // of the phone's backups.
            AppFolder.protect(memberDir.deletingLastPathComponent())
            AppFolder.protect(memberDir)
        } catch {
            keysLog.error("this phone's key: \(String(reflecting: error), privacy: .public)")
            return
        }
        host.setMember(member)
        var c = Cbb_Api_V1_EngineConfig()
        c.dir = memberDir.path
        c.name = Self.validName(UIDevice.current.name)
        c.os = "ios"
        c.osVersion = UIDevice.current.systemVersion
        c.version = Self.ownDevice.version ?? ""
        c.errors = Shared.showsErrorDetails ? .debug : .release
        c.deviceKey = Self.point(member.publicKeyDER)
        // The key that wraps the folder's local key, kept in the keychain
        // of this phone only.
        c.folderKey = AppFolder.key()
        // The group records where the key lives: a keychain key, as a
        // simulator's, is a key in a file to the group.
        let enclave = KeychainIdentity.inSecureEnclave(label: Self.memberLabel)
        keysLog.info("member key in the Secure Enclave: \(enclave.yes, privacy: .public) (\(enclave.found, privacy: .public))")
        c.keysInFile = !enclave.yes
        c.host = ["recovery.card", "push"]
        // The app browses itself: the core's own mDNS would need the
        // multicast entitlement.
        c.noMdns = true
        let e: Engine
        do {
            e = try Engine.open(c, host: host)
        } catch {
            syncLog.error("the engine did not start: \(String(reflecting: error), privacy: .public)")
            return
        }
        var hello = Cbb_Api_V1_EngineHello()
        (hello.app, hello.appVersion) = ("ios", c.version)
        let h = try? e.ask(.engineHello(hello), "engine.hello") { if case let .engineHello(h) = $0 { h } else { nil } }
        engine = e
        syncLog.notice("the engine is open, in a group: \(h?.inGroup == true, privacy: .public)")
        inGroup = h?.inGroup == true
        if inGroup { joined() }
    }

    /// The engine runs a group now, made or joined or kept from before: the
    /// phone reads the group, hands the engine the group's key it holds and
    /// the push registration, finds the computers, and sends what Share
    /// left.
    private func joined() {
        if !inGroup { inGroup = true }
        PushSetup.shared.sink = { [weak self] frame in self?.sendPush(frame) }
        Task {
            await tellAbilities()
            await refresh()
            await handGroupKey()
            sendPush(PushSetup.shared.frame())
            startBrowsing()
            startPoll()
            if background { _ = try? await call(.hostPause(.init())) }
            await sendShared()
        }
    }

    /// Tells the engine what this iPhone can do, for the app's state's
    /// capabilities: a camera, push and whether the system lets the app
    /// notify, a paired watch with the app. Again when the app comes back,
    /// since the person may have changed them in Settings.
    func tellAbilities() async {
        guard inGroup else { return }
        let notify = await UNUserNotificationCenter.current().notificationSettings().authorizationStatus
        var a = Cbb_Api_V1_HostAbilities()
        a.camera = AVCaptureDevice.default(for: .video) != nil
        a.push = true
        a.pushAllowed = notify == .authorized || notify == .provisional || notify == .ephemeral
        a.pairedWatch = WatchLink.shared.watchApp
        _ = try? await call(.hostAbilities(a))
        // Push follows iOS's permission (SE3): on once notifications are
        // allowed, and off, which takes this phone off the push list, once
        // they are turned off in iOS's settings.
        if PushSetup.accessGroup != nil, UserDefaults.standard.bool(forKey: PushSetup.onKey) != a.pushAllowed {
            PushSetup.shared.set(on: a.pushAllowed)
        }
    }

    /// Hands the engine the push registration, which the member sends to
    /// every member it connects to.
    private func sendPush(_ frame: Data?) {
        Task {
            var p = Cbb_Api_V1_HostPushSend()
            p.frame = frame ?? Data()
            do { try await call(.hostPushSend(p)) } catch {
                modeLog.error("handing the engine the push registration: \(String(reflecting: error), privacy: .public)")
            }
        }
    }

    private func startPoll() {
        poll?.cancel()
        poll = Task { @MainActor [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: Self.pushPoll)
                guard let self, self.inGroup else { return }
                await self.takePush()
            }
        }
    }

    /// The label of the group's key this phone holds by its role: the root
    /// key on the root, the admin key on an admin and on a member, which
    /// offers it to the root so that the root can make it an admin (D-141).
    private var groupKeyLabel: String? {
        switch snapshot?.role {
        case .root: Self.caLabel
        case .admin, .member: Self.adminLabel
        default: nil
        }
    }

    /// The public point of the group's key this phone holds by its role,
    /// empty for none.
    private func handedKey() -> Data {
        guard let label = groupKeyLabel, let k = try? KeychainIdentity.loadKey(label: label), let s = try? SecKeySigner(k) else { return Data() }
        return Self.point(s.publicKeyDER)
    }

    /// Hands the engine the group's key this phone holds by its role; an
    /// admin or a member without its admin key yet makes it, behind Face
    /// ID. The engine offers a member's key to the root (D-141): a key the
    /// root took back gives way to a new one, and the offer's proof, signed
    /// once a key, waits for Face ID while the app is in front.
    private func handGroupKey(renewed: Bool = false) async {
        if groupKeyLabel == Self.adminLabel, (try? KeychainIdentity.loadKey(label: Self.adminLabel)) == nil {
            do { try Self.makeGroupKey(label: Self.adminLabel) } catch {
                keysLog.error("making the admin key: \(String(reflecting: error), privacy: .public)")
            }
        }
        var k = Cbb_Api_V1_HostGroupKey()
        (k.key, k.offer) = (handedKey(), snapshot?.role == .member)
        do {
            try await call(.hostGroupKey(k))
            offerWaits = false
        } catch let f as Engine.Failure where f.code == "admin/taken_back" && !renewed {
            keysLog.notice("the group's root took the admin key back: making a new one")
            KeychainIdentity.removeKey(label: Self.adminLabel)
            KeychainIdentity.removePublicKeys(label: Self.adminLabel)
            KeyPassword.remove(label: Self.adminLabel)
            await handGroupKey(renewed: true)
        } catch let f as Engine.Failure where f.code == "admin/locked" {
            offerWaits = true
            await offerAdminKey()
        } catch {
            keysLog.error("handing the engine the group's key: \(String(reflecting: error), privacy: .public)")
        }
    }

    /// Whether this phone's admin key waits for Face ID to sign its offer
    /// to the root.
    private var offerWaits = false
    /// Whether this run of the app asked Face ID for the offer already: a
    /// person who cancels it is asked again only on the next start.
    private var offerAsked = false

    /// Signs the admin key's offer to the root behind Face ID, once a run
    /// of the app and only while it is in front.
    private func offerAdminKey() async {
        guard offerWaits, !offerAsked, foreground, !background, groupKeyLabel == Self.adminLabel else { return }
        offerAsked = true
        do {
            let s = try await signer(label: Self.adminLabel, reason: String(localized: "Allow this phone to be made an admin", bundle: .app))
            let token = host.unlock(s)
            defer { host.lock(token) }
            var k = Cbb_Api_V1_HostGroupKey()
            (k.key, k.offer) = (Self.point(s.publicKeyDER), true)
            try await call(.hostGroupKey(k))
            offerWaits = false
        } catch {
            keysLog.error("offering the admin key to the root: \(String(reflecting: error), privacy: .public)")
        }
    }

    /// What the engine's events change on the main actor.
    private func onEvent(_ e: ApiEvent) {
        switch e.event {
        case let .clipArrived(c)?:
            copyArrived(c)
        case let .clipStanding(s)?:
            standingChanged(s)
        case let .stateChanged(s)?:
            if apply(s) { onChange?() }
        case let .groupNotice(n)?:
            syncLog.notice("a notice about the group: \(n.kind, privacy: .public)")
        case let .groupRootChanged(r)?:
            // Every device shows it until the person saw it, and nobody
            // turns it off.
            syncLog.notice("the group's root changed (step \(r.rootGeneration, privacy: .public))")
            rootChanged = AppModel.RootChange(from: name(of: r.from), to: name(of: r.to), seq: r.rootGeneration)
            Task { await handGroupKey() }
        case let .engineBug(b)?:
            // The member broke; the engine starts it again by itself.
            syncLog.error("the engine broke: \(b.code, privacy: .public): \(b.details, privacy: .public)")
            onPanic?(b.details.isEmpty ? b.message : b.details)
        default:
            break
        }
    }

    /// An admin muted or unmuted this phone, or turned its sync off or on;
    /// the phone shows it and keeps the mode it means.
    private func standingChanged(_ s: Cbb_Api_V1_Standing) {
        let before = standing
        standing = s
        if let before, before.syncOff != s.syncOff {
            do {
                if s.syncOff {
                    try modeBox.set("own")
                } else if modeBox.saved == "own" {
                    try modeBox.set("shared")
                }
            } catch {
                modeLog.error("cannot save the sync mode: \(String(reflecting: error), privacy: .public)")
            }
            modeLog.notice("\(s.hasBy ? s.by.name : "this phone", privacy: .public) turned sync \(s.syncOff ? "off" : "on", privacy: .public) here")
        }
        if before?.muted != s.muted {
            modeLog.notice("\(s.hasBy ? s.by.name : "an admin", privacy: .public) \(s.muted ? "muted" : "unmuted", privacy: .public) this phone")
        }
    }

    // MARK: The group

    /// The member's tiles (docs/apps.md, "What the member shows"), by
    /// device ID in hex, with the user's change op applied first.
    func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>? {
        guard inGroup, let e = engine else { return nil }
        let r = try op.map { try e.call(.devicesArrange($0.request)) } ?? e.call(.devicesView(.init()))
        guard case let .devicesView(v)? = r else { throw Engine.Mismatch("devices.view") }
        return Arrangement.View(v) { $0 }
    }

    var computers: [AppModel.Computer] { devices.filter { !$0.isSelf } }

    /// Every device of the group, this phone included, as the engine listed
    /// them last.
    var devices: [AppModel.Computer] {
        guard inGroup else { return [] }
        let root = isRoot
        return list.map { d in
            let id = d.id.hex
            let me = d.self_p
            var c = AppModel.Computer(id: id, name: d.displayName.isEmpty ? d.name : d.displayName, online: me || d.online)
            c.throughHub = !me && d.throughHub
            c.role = d.kind == .phone ? "phone" : d.kind == .watch ? "watch" : "member"
            c.os = d.os.isEmpty ? nil : d.os
            c.isSelf = me
            c.admin = d.admin
            c.isRoot = d.root
            c.offersAdmin = d.offersAdmin
            // A watch makes a new admin key when the root asks (D-144).
            c.canMakeAdmin = root && !me && !d.admin && (d.offersAdmin || d.kind == .watch)
            c.may = Set(d.actions)
            c.hub = d.relay
            c.keysInFile = d.key == .keyFiles
            c.keys = switch d.key {
            case .keyFiles: "file"
            case .keyHardware: "hardware"
            case .keyProven: "proven"
            default: nil
            }
            c.rootless = d.rootless
            c.frozen = d.frozen
            c.device = me ? Self.ownDevice : Member.DeviceInfo(osVersion: d.osVersion.isEmpty ? nil : d.osVersion,
                                                               version: d.version.isEmpty ? nil : d.version).cleaned
            c.mode = me ? syncMode : d.standing.syncOff ? "own" : nil
            c.muted = me ? AppModel.Hold(ms: mutedUntilMS) : d.standing.muted ? AppModel.Hold(ms: Int64(clamping: d.standing.mutedUntilMs)) : nil
            c.syncOff = me ? syncOffUntilMS.flatMap { AppModel.Hold(ms: $0) } : nil
            return c
        }
    }

    /// The devices directly connected now, by hex ID.
    private var connectedIDs: Set<String> {
        Set(list.filter { !$0.self_p && $0.online && !$0.throughHub }.map(\.id.hex))
    }

    /// Reads the app's state from the engine now (state.get), for a moment
    /// that cannot wait for the next revision: the app's start, the end
    /// of an action. The revisions themselves come as events.
    func refresh() async {
        guard inGroup, let e = engine else { return }
        let s = await Task.detached(priority: .userInitiated) {
            try? e.ask(.stateGet(.init()), "state.get") { if case let .state(s) = $0 { s } else { nil } }
        }.value
        if let s { _ = apply(s) }
    }

    /// Takes a revision of the app's state: the group, its devices, this
    /// phone's ID and standing, the notices, what waits. False for one
    /// older than the state held.
    private func apply(_ s: Cbb_Api_V1_AppState) -> Bool {
        if let old = state, old.epoch == s.epoch, old.revision >= s.revision { return false }
        let before = connectedIDs
        let role = snapshot?.role
        state = s
        snapshot = s.hasGroup ? s.group : nil
        list = s.devices
        if let id = s.devices.first(where: \.self_p)?.id, !id.isEmpty { me = id.hex }
        if s.hasStanding { standingChanged(s.standing) }
        notices = s.notices
        relay?.computers(Set(s.devices.filter { !$0.self_p && $0.kind != .phone && $0.kind != .watch }.map(\.id.hex)))
        if snapshot?.role != role { Task { await handGroupKey() } }
        if !connectedIDs.subtracting(before).isEmpty { syncedSoon() }
        return true
    }

    /// The devices with an action that waits for them (docs/api.md,
    /// "Actions that wait"), by hex ID.
    var pendingIDs: Set<String> { Set(state?.pending.map(\.device.hex) ?? []) }

    var pendingActions: [String: AppModel.Waiting] {
        Dictionary((state?.pending ?? []).map {
            ($0.device.hex, AppModel.Waiting(id: $0.id, canCancel: $0.canCancel, cancelling: $0.stage == .cancelling))
        }, uniquingKeysWith: { a, _ in a })
    }

    func cancelIntent(_ id: String) async throws {
        var c = Cbb_Api_V1_IntentCancel()
        c.id = id
        try await call(.intentCancel(c))
    }

    /// The group's records count as synced with a member once one has
    /// stayed connected for 30 s (the member takes its records at the
    /// connection's start): that spends the push hints-only marks from
    /// before which the records contradict.
    private func syncedSoon() {
        let before = connectedIDs
        guard !before.isEmpty else { return }
        let since = Date()
        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .seconds(30))
            guard let self else { return }
            await self.refresh()
            let stayed = self.connectedIDs.intersection(before)
            if !stayed.isEmpty { PushSetup.shared.synced(at: since, peers: stayed, recordsAt: nil) }
        }
    }

    /// The group's face toward the push service and each `push-renew`
    /// members sent: the group registers with the face, and again for each
    /// renewal.
    private func takePush() async {
        guard inGroup else { return }
        if let face = try? await ask(.hostPushFace(.init()), "host.push.face", { if case let .hostPushFace(f) = $0 { f.face } else { nil } }),
           !face.isEmpty {
            PushSetup.shared.face(face)
        }
        let renewals: [Cbb_Api_V1_HostPushRenewalsResult.Renewal] = (try? await ask(.hostPushRenewals(.init()), "host.push.renewals") {
            if case let .hostPushRenewals(r) = $0 { r.renewals } else { nil }
        }) ?? []
        for r in renewals { PushSetup.shared.renew(slot: r.slot, ahead: r.ahead) }
        await takeOpening()
    }

    /// What the push vault last got from `takeOpening`, by its hash: the
    /// vault is written only when it changes.
    private var openingSaved: Int?

    /// What opens a copy in a push while the app is closed (the sealing
    /// secrets, the devices as origins, the window and the group's
    /// standing), into the push vault whenever it changed: a rotation of
    /// the sealing key or a change of the group's devices shows here at the
    /// next poll.
    private func takeOpening() async {
        guard let o = try? await ask(.hostPushOpening(.init()), "host.push.opening", {
            if case let .hostPushOpening(o) = $0 { o } else { nil }
        }) else { return }
        let hash = o.hashValue
        guard hash != openingSaved else { return }
        PushSetup.shared.opening(sealing: o.sealing.map { Push.Sealing(epoch: $0.epoch, secret: $0.secret) },
                                 origins: o.origins.map { Push.Origin(key: $0.key, rights: $0.rights, frozen: $0.frozen) },
                                 windowMS: o.windowMs, halted: o.halted, tooOld: o.tooOld)
        openingSaved = hash
    }

    /// The group's key level (Records.keyLevels) on the root phone; nil
    /// elsewhere.
    var keyLevel: String? {
        guard isRoot else { return nil }
        switch snapshot?.keyLevel {
        case .keyProven: return Records.proven
        default: return Records.hardware
        }
    }

    /// How long a copy and a secret live, in milliseconds, as the group's
    /// records set them (D-129).
    var ttlMS: (copy: Int64, secret: Int64) {
        let g = snapshot
        return (g.flatMap { $0.copyTtlMs > 0 ? Int64(clamping: $0.copyTtlMs) : nil } ?? Records.defaultTtlMS,
                g.flatMap { $0.secretTtlMs > 0 ? Int64(clamping: $0.secretTtlMs) : nil } ?? Records.defaultSecretTtlMS)
    }

    /// Whether the group removed this phone: its devices no longer list it.
    /// The app then offers to leave.
    var removed: Bool { inGroup && !list.isEmpty && !list.contains(where: \.self_p) }

    /// The member's notices about the group, as the last refresh read them.
    private(set) var notices: [Notice] = []

    /// The change of root the member told of last, until the person saw it.
    private(set) var rootChanged: AppModel.RootChange?

    func dismissNotice(_ id: String) async throws {
        var d = Cbb_Api_V1_GroupDismiss()
        d.id = id
        try await call(.groupDismiss(d))
        notices = notices.filter { $0.id != id }
    }

    func rootChangeSeen() {
        rootChanged = nil
        Task {
            do { try await call(.groupRootChangeSeen(.init())) } catch {
                syncLog.error("cannot note that the change of root was seen: \(String(reflecting: error), privacy: .public)")
            }
        }
    }

    /// A device's name as the event names it, else as the group's devices
    /// show it, else its ID.
    private func name(of d: Cbb_Api_V1_DeviceRef) -> String {
        if !d.name.isEmpty { return d.name }
        let id = d.id.hex
        return devices.first { $0.id == id }?.name ?? id
    }

    // MARK: Keys

    private func key(label: String, secureEnclave: Bool) throws -> SecKey {
        if let k = try KeychainIdentity.loadKey(label: label) { return k }
        return try KeychainIdentity.makeKey(label: label, secureEnclave: secureEnclave)
    }

    /// The signer of this phone's root or admin key for an action the user
    /// asked for. In the Secure Enclave the key signs only after Face ID,
    /// Touch ID or the passcode: asked once, and good for the signatures of
    /// the next few minutes. A phone that is no admin has no such key.
    private func caSigner(reason: String) async throws -> SecKeySigner {
        guard isAdmin, let label = groupKeyLabel else { throw Failure.notAdmin }
        return try await signer(label: label, reason: reason)
    }

    /// The signer of the key under label, after Face ID as caSigner asks.
    private func signer(label: String, reason: String) async throws -> SecKeySigner {
        guard Self.secureEnclave else { return try SecKeySigner(key(label: label, secureEnclave: false)) }
        if let password = Self.watchPassword {
            // For the watch the phone may be locked in a pocket: the
            // password the watch sent opens the key, and nothing is asked
            // here (D-145). A key without that password refuses it.
            let context = try KeychainIdentity.context(password: password)
            // Kept until the next action of the watch, as the key signs
            // through it for the whole action.
            watchContext = context
            guard let k = try KeychainIdentity.loadKey(label: label, context: context) else {
                throw KeychainIdentity.Failure.noIdentity
            }
            return try SecKeySigner(k)
        }
        let context = try await authorized(reason: reason)
        if try KeychainIdentity.loadKey(label: label) == nil {
            try Self.makeGroupKey(label: label)
        }
        // A key made with a password opens by it, which Face ID opened; a
        // key made before opens by Face ID itself.
        if let password = try KeyPassword.load(label: label, context: context) {
            guard context.setCredential(password, type: .applicationPassword) else { throw KeychainIdentity.Failure.noIdentity }
        }
        guard let k = try KeychainIdentity.loadKey(label: label, context: context) else { throw KeychainIdentity.Failure.noIdentity }
        return try SecKeySigner(k)
    }

    /// A context the person passed by Face ID, Touch ID or the passcode,
    /// asked once and good for the next few seconds. While one check is on
    /// screen, every other step that needs one waits for it: a second check
    /// would cancel the first ("Canceled by another authentication").
    private func authorized(reason: String) async throws -> LAContext {
        if let c = authorization.context() { return c }
        if let pending = checking {
            keysLog.info("waiting for the Face ID check on screen, for: \(reason, privacy: .public)")
            return try await pending.value
        }
        keysLog.info("asking Face ID, for: \(reason, privacy: .public)")
        let check = Task { @MainActor () throws -> LAContext in
            let context = LAContext()
            try await context.evaluatePolicy(.deviceOwnerAuthentication, localizedReason: reason)
            return context
        }
        checking = check
        defer { checking = nil }
        do {
            let context = try await check.value
            authorization.keep(context)
            return context
        } catch {
            keysLog.error("Face ID check failed: \(String(reflecting: error), privacy: .public)")
            throw error
        }
    }

    /// The Face ID check on screen, which the other steps wait for.
    private var checking: Task<LAContext, Error>?

    /// Runs body while the group's key, unlocked by Face ID for the action
    /// the user asked for (reason), signs for the engine.
    @discardableResult
    private func asking<T>(_ reason: String, _ body: () async throws -> T) async throws -> T {
        guard inGroup else { throw Failure.noGroup }
        let s = try await caSigner(reason: reason)
        let token = host.unlock(s)
        defer { host.lock(token) }
        return try await body()
    }

    /// A new root key in the Secure Enclave, behind Face ID, for a new group
    /// or a change of root; a root key left from an earlier group goes.
    private func newRootKey(reason: String) async throws -> SecKeySigner {
        KeychainIdentity.removeKey(label: Self.caLabel)
        try Self.makeGroupKey(label: Self.caLabel)
        return try await signer(label: Self.caLabel, reason: reason)
    }

    func prepare() throws {
        _ = try memberSigner()
    }

    /// This phone's member key: in the Secure Enclave where there is one,
    /// signing without Face ID so that the phone syncs in the background.
    /// A keychain key from an earlier version is made again in the enclave
    /// while the phone is in no group; in a group it stays, since the
    /// group knows the phone by it, until the phone leaves.
    private func memberSigner() throws -> SecKeySigner {
        if Self.secureEnclave, !Shared.hasGroup, try KeychainIdentity.loadKey(label: Self.memberLabel) != nil,
           !KeychainIdentity.inSecureEnclave(label: Self.memberLabel).yes {
            KeychainIdentity.removeKey(label: Self.memberLabel)
        }
        return try SecKeySigner(key(label: Self.memberLabel, secureEnclave: Self.secureEnclave))
    }

    // MARK: Making and joining

    /// The creation of the group still waiting for the recovery sheet to be
    /// kept; nil when none waits.
    private var creating: String?

    /// Makes a group of 0.6 on this phone (docs/apps.md, "Making a group"):
    /// a new root key in the Secure Enclave behind Face ID, the engine writes
    /// this phone's record under it and keeps the set, and the group runs at
    /// once. Returns the recovery sheet, which the app shows once and keeps
    /// nowhere; `sheetKept` or `sealOnCard` ends the creation.
    func newGroup() async throws -> RecoverySheet {
        guard !inGroup, engine != nil else { throw Failure.noGroup }
        let root = try await newRootKey(reason: String(localized: "Add a computer to your group", bundle: .app))
        let token = host.unlock(root)
        defer { host.lock(token) }
        var k = Cbb_Api_V1_HostGroupKey()
        k.key = Self.point(root.publicKeyDER)
        try await call(.hostGroupKey(k))
        var open = Cbb_Api_V1_ProcessOpen()
        open.createGroup.name = Self.validName(UIDevice.current.name)
        let opened = try await ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        if case let .failed(f)? = opened.state.state { throw Engine.Failure(f.error) }
        guard case let .showRecovery(sheet)? = opened.state.state else { throw Engine.Mismatch("process.open create_group") }
        creating = opened.process
        try modeBox.newDevice()
        joined()
        return RecoverySheet(qr: sheet.qr, text: sheet.text.flatMap { $0.split(separator: " ").map(String.init) }.joined(separator: "-"))
    }

    /// The person kept the new group's recovery sheet, or chose to have no
    /// copy: the creation ends.
    func sheetKept() {
        guard let p = creating else { return }
        creating = nil
        Task {
            var a = Cbb_Api_V1_ProcessAnswer()
            (a.process, a.saved) = (p, true)
            do { try await call(.processAnswer(a)) } catch {
                pairLog.error("ending the group's creation: \(String(reflecting: error), privacy: .public)")
            }
            // Let go of the process, and of the recovery key with it.
            closeProcess(p)
        }
    }

    /// Runs body with the YubiKey plugged in or held to the phone as the
    /// engine's card; the core's refusal becomes a RecoveryCard.Failure.
    private func onCard<T: Sendable>(prompt: String, done: String, plugged: @escaping @MainActor () -> Void,
                                     _ body: @escaping @Sendable (Engine) throws -> T) async throws -> T {
        guard let e = engine else { throw Failure.unreachable }
        let host = host
        return try await YubiKeys.withCard(prompt: prompt, done: done, plugged: plugged) { (card: SmartCard) throws -> T in
            do {
                return try host.with(card: card) { try body(e) }
            } catch let f as Engine.Failure {
                throw RecoveryCard.Failure.of(message: f.message, details: f.error.details)
            }
        }
    }

    /// Seals the new group's recovery key onto a YubiKey plugged in or held
    /// to the phone (docs/protocol.md, "The recovery key on a YubiKey
    /// (0.6)"): the core speaks PIV, behind the card's PIN, and puts it in
    /// the card's first empty retired slot, named for this group. The
    /// creation of the group ends with it.
    func sealOnCard(pin: String, plugged: @escaping @MainActor () -> Void) async throws {
        guard let p = creating else { throw Failure.noGroup }
        try await onCard(prompt: String(localized: "Hold the YubiKey to the top of the phone.", bundle: .app),
                         done: String(localized: "The recovery key is on the YubiKey.", bundle: .app), plugged: plugged) { e in
            var a = Cbb_Api_V1_ProcessAnswer()
            a.process = p
            (a.card.pin, a.card.transport) = (pin, "apdu")
            _ = try e.call(.processAnswer(a))
        }
        creating = nil
    }

    /// Opens this phone's home window on a group of 0.6 (docs/protocol.md,
    /// "Pairing in 0.6"): the member port listens, the window is announced
    /// by Bonjour, and shown gets the QR code and the six digits. A device
    /// that dials proves the digits; nobody is asked. Returns the name of
    /// the device that joined; the window closes when it does, when its
    /// time is up, after three wrong codes, or when the task is cancelled.
    ///
    /// With joiner, the code of a joining device this phone scanned
    /// (cbb://joiner?…, D-154), the window takes that device's key alone and
    /// shows nothing: shown gets empty texts once it is announced.
    func openWindow(joiner: String = "", shown: @escaping @MainActor (_ qr: String, _ digits: String) -> Void) async throws -> String {
        guard inGroup, isAdmin else { throw Failure.noGroup }
        // The device that joins gets its record signed with the group's
        // key, while the window is open.
        return try await asking(String(localized: "Add a computer to your group", bundle: .app)) {
            let port = try await listen()
            let hosts = LocalAddresses.current()
            guard !hosts.isEmpty else { throw Failure.noNetwork }
            var open = Cbb_Api_V1_ProcessOpen()
            open.addDevice.addrs = hosts
            open.addDevice.joiner = joiner
            let opened = try await ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
            let p = opened.process
            var announced: BonjourPublisher?
            defer {
                announced?.stop()
                closeProcess(p)
            }
            var st = opened.state
            while true {
                try Task.checkCancellation()
                switch st.state {
                case let .showCode(c)?:
                    if announced == nil {
                        let a = c.announce
                        let txt = Discovery.windowTXT(group: groupTag ?? "", fingerprint: a.fingerprint, id: a.window)
                        announced = try? BonjourPublisher(name: me ?? "", port: UInt16(clamping: a.port > 0 ? a.port : port), txt: txt)
                        pairLog.notice("the window is open on port \(port, privacy: .public)")
                        shown(c.qr, c.digits)
                    }
                case let .done(d)?:
                    await refresh()
                    return d.device.name
                case let .failed(f)?:
                    guard f.retry else { throw Engine.Failure(f.error) }
                    pairLog.error("a device did not join through the window: \(f.error.code, privacy: .public)")
                case .closed?:
                    throw Failure.timedOut
                default:
                    break
                }
                st = try await next(p, st.version)
            }
        }
    }

    /// Opens the member port for the home window: the computers' port when
    /// it is free, else any.
    private func listen() async throws -> UInt32 {
        var l = Cbb_Api_V1_HostListen()
        l.port = Self.memberPort
        let pick: @Sendable (ApiResponse.OneOf_Result) -> UInt32? = { if case let .hostListen(r) = $0 { r.port } else { nil } }
        if let p = try? await ask(.hostListen(l), "host.listen", pick) { return p }
        l.port = 0
        return try await ask(.hostListen(l), "host.listen", pick)
    }

    /// The process p's next state after version, or the same after a second.
    private func next(_ p: String, _ version: UInt64, timeoutMS: UInt32 = 1000) async throws -> Cbb_Api_V1_ProcessState {
        var n = Cbb_Api_V1_ProcessNext()
        (n.process, n.version, n.timeoutMs) = (p, version, timeoutMS)
        return try await ask(.processNext(n), "process.next") { if case let .processState(s) = $0 { s } else { nil } }
    }

    private func closeProcess(_ p: String) {
        guard let e = engine else { return }
        var c = Cbb_Api_V1_ProcessClose()
        c.process = p
        Task.detached { _ = try? e.call(.processClose(c)) }
    }

    /// Joins a group of 0.6 by a home window's QR code, or by the six
    /// digits the person typed (qr empty: the one window Bonjour finds):
    /// this phone dials, proves the digits, and the group runs once it is in.
    func joinByWindow(_ qr: String, digits: String = "") async throws {
        guard !inGroup else { return }
        let code = qr.isEmpty ? try await findHomeWindow(digits: digits) : qr
        var open = Cbb_Api_V1_ProcessOpen()
        (open.join.qr, open.join.name) = (code, Self.validName(UIDevice.current.name))
        try await offeringAdminKey {
            let opened = try await ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
            try await follow(opened.process, opened.state, invite: false) { _ in }
        }
    }

    /// Joins a group of 0.6 by this phone's own code (D-154): shown gets
    /// the code's text while the screen shows it, for a device of the group
    /// with a camera to scan; that device opens a window for this phone
    /// alone, which the app finds by Bonjour (the core's own mDNS would need
    /// the multicast entitlement) and hands to the engine, and this phone
    /// dials it. The screen runs it, so leaving it cancels it.
    func joinByOwnCode(shown: @escaping @MainActor (String) -> Void) async throws {
        guard !inGroup else { return }
        var open = Cbb_Api_V1_ProcessOpen()
        open.join.ownCode = Cbb_Api_V1_ProcessOpen.Join.OwnCode()
        open.join.name = Self.validName(UIDevice.current.name)
        try await offeringAdminKey {
            let opened = try await ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
            let p = opened.process
            defer { closeProcess(p) }
            var st = opened.state
            var browsing: Task<Void, Never>?
            defer { browsing?.cancel() }
            while true {
                try Task.checkCancellation()
                switch st.state {
                case let .showCode(c)?:
                    if browsing == nil, !c.qr.isEmpty {
                        shown(c.qr)
                        let window = c.announce.window
                        let version = st.version
                        browsing = Task { [weak self] in await self?.handOver(window: window, to: p, at: version) }
                    }
                case .done?:
                    try modeBox.newDevice()
                    joined()
                    return
                case let .failed(f)?:
                    if !f.retry { throw Engine.Failure(f.error) }
                case .closed?:
                    throw Failure.timedOut
                default:
                    break
                }
                st = try await next(p, st.version)
            }
        }
    }

    /// Browses for the window whose ID is window (TXT i) and hands it to
    /// the joining process p; gives up when cancelled.
    private func handOver(window: String, to p: String, at version: UInt64) async {
        let found = OSAllocatedUnfairLock<FoundMember?>(initialState: nil)
        let b = BonjourBrowser { all in
            found.withLock { $0 = all.first { $0.pairing && $0.windowID?.lowercased() == window.lowercased() && $0.fingerprint != nil } }
        }
        b.start()
        defer { b.stop() }
        while !Task.isCancelled {
            if let w = found.withLock({ $0 }), let fp = w.fingerprint {
                let addrs = await b.addresses(of: w.device)
                if !addrs.isEmpty {
                    var a = Cbb_Api_V1_ProcessAnswer()
                    a.process = p
                    a.version = version
                    a.found.addrs = addrs
                    a.found.fingerprint = fp
                    do {
                        try await call(.processAnswer(a))
                        pairLog.notice("handed over the window found for this phone's own code")
                        return
                    } catch {
                        pairLog.error("the window found was not taken: \(String(reflecting: error), privacy: .public)")
                    }
                }
            }
            try? await Task.sleep(for: .milliseconds(200))
        }
    }

    /// Runs a join with this phone's admin key handed to the engine and
    /// unlocked by Face ID, so that the phone offers it to the group as it
    /// joins and the root can make it an admin (D-141). A person who
    /// declines joins all the same, offering none.
    private func offeringAdminKey(_ join: () async throws -> Void) async throws {
        var token: UUID?
        do {
            let s = try await signer(label: Self.adminLabel, reason: String(localized: "Allow this phone to be made an admin", bundle: .app))
            var k = Cbb_Api_V1_HostGroupKey()
            k.key = Self.point(s.publicKeyDER)
            try await call(.hostGroupKey(k))
            token = host.unlock(s)
        } catch {
            keysLog.notice("joining without an admin key: \(String(reflecting: error), privacy: .public)")
        }
        defer { if let token { host.lock(token) } }
        do {
            try await join()
        } catch {
            if token != nil { _ = try? await call(.hostGroupKey(.init())) }
            throw error
        }
    }

    /// Joins a group of 0.6 from afar by a remote invitation's text
    /// (docs/protocol.md, section 12): this phone dials the hub through the
    /// invitation's guest tunnel and shows its fingerprint (shown) for the
    /// inviting admin to compare; once admitted, the group runs. A hub that
    /// never answered is hubUnreachable.
    func joinByInvite(_ text: String, shown: @escaping @MainActor (String) -> Void) async throws {
        guard !inGroup else { return }
        var open = Cbb_Api_V1_ProcessOpen()
        (open.join.invite, open.join.name, open.join.consent) = (text, Self.validName(UIDevice.current.name), true)
        try await offeringAdminKey {
            let opened = try await ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
            try await follow(opened.process, opened.state, invite: true, shown)
        }
    }

    /// Follows a joining process to its end: on done the group runs here.
    private func follow(_ p: String, _ first: Cbb_Api_V1_ProcessState, invite: Bool, _ shown: @MainActor (String) -> Void) async throws {
        defer { closeProcess(p) }
        var st = first
        var answered = false
        var fingerprint = ""
        while true {
            try Task.checkCancellation()
            switch st.state {
            case let .showFingerprint(f)?:
                if f.fingerprint != fingerprint {
                    fingerprint = f.fingerprint
                    shown(fingerprint)
                }
            case .connecting?, .confirm?, .sentToRoot?:
                answered = true
            case .done?:
                try modeBox.newDevice()
                joined()
                return
            case let .failed(f)?:
                if !f.retry { throw invite && !answered ? Failure.hubUnreachable : Engine.Failure(f.error) }
            case .closed?:
                throw Failure.timedOut
            default:
                break
            }
            st = try await next(p, st.version)
        }
    }

    /// Checks a remote invitation's text before the person joins by it:
    /// text that is no invitation throws Engine.Failure with the code
    /// join/not_invite.
    func readInvite(_ text: String) throws {
        guard let e = engine else { throw Failure.unreachable }
        var r = Cbb_Api_V1_ProcessReadInvite()
        r.invite = text
        _ = try e.ask(.processReadInvite(r), "process.read_invite") { if case .processReadInvite = $0 { true } else { nil } }
    }

    /// The QR code text of the one home window Bonjour finds (p=1 with its
    /// ID and key hash), with the six digits the person typed from its
    /// screen. The app browses itself: the core's own mDNS would need the
    /// multicast entitlement.
    private func findHomeWindow(digits: String) async throws -> String {
        let windows = OSAllocatedUnfairLock<Set<FoundMember>>(initialState: [])
        let b = BonjourBrowser { found in
            windows.withLock { $0 = found.filter { $0.pairing && $0.windowID != nil && $0.fingerprint != nil } }
        }
        b.start()
        defer { b.stop() }
        let deadline = Date().addingTimeInterval(Self.browseFor)
        while windows.withLock({ $0.isEmpty }) {
            guard Date() < deadline else { throw Failure.noWindow }
            try await Task.sleep(for: .milliseconds(100))
        }
        try await Task.sleep(for: .seconds(Self.pairingSettle))
        let found = windows.withLock { $0 }
        guard found.count == 1, let w = found.first, let id = w.windowID, let fp = w.fingerprint else {
            throw found.isEmpty ? Failure.noWindow : Failure.twoWindows
        }
        guard let address = await b.addresses(of: w.device).first else { throw Failure.noWindow }
        return Discovery.windowLink(address: address, fingerprint: fp, id: id, digits: digits.filter { $0.isASCII && $0.isNumber })
    }

    // MARK: Inviting from afar

    /// Opens a remote invitation through a hub of the group
    /// (docs/protocol.md, section 12, "Through the hub"), for one device,
    /// for lifetime seconds. ask asks the user whether to admit a device
    /// that proved it knows the secret; on yes Face ID unlocks the group's
    /// key. ended gets the admitted device's name, or why the invitation
    /// ended without one.
    func invite(lifetime: Int, ask: @escaping @MainActor (Asking) async -> Bool,
                ended: @escaping @MainActor (Result<String, Error>) -> Void) async throws -> AppModel.Invitation {
        guard inGroup, isAdmin else { throw Failure.notAdmin }
        var open = Cbb_Api_V1_ProcessOpen()
        open.invite.expiresS = UInt32(clamping: lifetime)
        let opened = try await self.ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        let p = opened.process
        var st = opened.state
        while true {
            if case let .showCode(c)? = st.state {
                let reason = String(localized: "Add a computer to your group", bundle: .app)
                Task { @MainActor [weak self] in await self?.answerInvited(p, after: st, ask: ask, reason: reason, ended: ended) }
                let expires = c.expiresMs > 0 ? Date(timeIntervalSince1970: TimeInterval(c.expiresMs) / 1000)
                    : Date().addingTimeInterval(TimeInterval(lifetime))
                return AppModel.Invitation(text: c.invite, expires: expires, cancel: { [weak self] in self?.closeProcess(p) })
            }
            if case let .failed(f)? = st.state, !f.retry {
                closeProcess(p)
                throw Engine.Failure(f.error)
            }
            st = try await next(p, st.version)
        }
    }

    /// Follows an open invitation: asks the user about each device that
    /// used it and, on yes, unlocks the group's key with Face ID for its
    /// record, until the invitation ends.
    private func answerInvited(_ p: String, after first: Cbb_Api_V1_ProcessState, ask: @MainActor (Asking) async -> Bool, reason: String,
                               ended: @MainActor (Result<String, Error>) -> Void) async {
        var token: UUID?
        defer {
            if let token { host.lock(token) }
            closeProcess(p)
        }
        var st = first
        do {
            while true {
                switch st.state {
                case let .confirm(c)?:
                    // The window waits for the user, up to the 5 minutes the
                    // device waits.
                    var yes = await ask(Asking(name: c.name, os: c.os, fingerprint: c.fingerprint))
                    if yes, token == nil {
                        if let s = try? await caSigner(reason: reason) { token = host.unlock(s) } else { yes = false }
                    }
                    var a = Cbb_Api_V1_ProcessAnswer()
                    // The version of the question asked, so that a late
                    // answer never answers the next device's.
                    (a.process, a.confirm, a.version) = (p, yes, st.version)
                    try await call(.processAnswer(a))
                case let .done(d)?:
                    ended(.success(d.device.name))
                    return
                case let .failed(f)?:
                    if !f.retry {
                        ended(.failure(Engine.Failure(f.error)))
                        return
                    }
                case .closed?:
                    ended(.failure(Failure.timedOut))
                    return
                default:
                    break
                }
                st = try await next(p, st.version)
            }
        } catch {
            ended(.failure(error))
        }
    }

    // MARK: Admin actions

    /// Sends a command to device, signed with this phone's root or admin key
    /// after Face ID; one it refused or that did not reach it throws.
    private func command(_ reason: String, _ device: String, _ c: Cbb_Api_V1_CommandSend) async throws {
        var c = c
        c.device = Data(hex: device) ?? Data()
        let r = try await asking(reason) {
            try await ask(.commandSend(c), "command.send") { if case let .commandSend(r) = $0 { r } else { nil } }
        }
        switch r.status {
        case .done: break
        case .failedToReach: throw Failure.notConnected
        default:
            let name = r.hasDevice ? name(of: r.device) : (devices.first { $0.id == device }?.name ?? "")
            throw CommandRefused(reason: r.reason.isEmpty ? "refused" : r.reason, why: r.why, device: name)
        }
    }

    /// An admin action of this phone: the engine writes the record, signed
    /// with this phone's root or admin key after Face ID with reason.
    private func admin(_ reason: String, _ op: ApiRequest.OneOf_Op) async throws {
        guard inGroup else { throw Failure.unreachable }
        guard isAdmin else { throw Failure.notAdmin }
        try await asking(reason) { try await call(op) }
        await refresh()
    }

    /// Removes a device from the group: a removal signed with this phone's
    /// root or admin key after Face ID, which the member sends to every
    /// member; they refuse the device from then on. The root changes only
    /// by the recovery key (changeRoot).
    func remove(_ id: String) async throws {
        var r = Cbb_Api_V1_MembersRemove()
        r.device = Data(hex: id) ?? Data()
        try await admin(String(localized: "Remove a device from your group", bundle: .app), .membersRemove(r))
    }

    /// Takes this phone out of its group (D-83, docs/design.md, "Leaving
    /// the group"): the engine stops and deletes the group's files, and the
    /// phone deletes its keys; the sync mode stays. The phone can then make
    /// a group or join one again, as a new device. The main device leaves
    /// alone, or with removingAll by removing every other device first, a
    /// watch too, signed with its root key after Face ID; the engine refuses
    /// it otherwise, naming the others (rootLeaves). Gives the devices it
    /// removed that were not connected: they keep the group until each one
    /// leaves it. The group keeps listing a phone that was no main device
    /// until an admin removes it.
    @discardableResult
    func leave(removingAll: Bool) async throws -> [String] {
        guard hasGroup else { throw Failure.noGroup }
        var missed: [String] = []
        do {
            var l = Cbb_Api_V1_GroupLeave()
            l.removeAll = removingAll
            if removingAll {
                let r = try await asking(String(localized: "Remove every device and leave the group", bundle: .app)) {
                    try await call(.groupLeave(l))
                }
                if case let .groupLeave(left)? = r {
                    missed = left.removed.filter { !left.reached.contains($0) }
                }
            } else {
                try await call(.groupLeave(l))
            }
        } catch let f as Engine.Failure where f.code == "group/root_leaves" {
            throw Failure.rootLeaves(f.error.details.split(separator: "\n").map(String.init))
        }
        browser?.stop()
        relay = nil
        browser = nil
        poll?.cancel()
        poll = nil
        _ = try? await call(.hostGroupKey(.init()))
        engine?.close()
        engine = nil
        deleteKeys()
        deleteBesideEngine()
        try? FileManager.default.removeItem(at: memberDir)
        authorization.end()
        (inGroup, snapshot, list, me, standing, notices, creating) = (false, nil, [], nil, nil, [], nil)
        keysLog.notice("this phone left its group: its keys and the group's files are deleted")
        // A new device key for the next group: the engine opens again on it.
        open()
        return missed
    }

    /// Unfreezes an admin computer that another admin froze
    /// (docs/protocol.md, section 10, "Removals and freezes keep what the
    /// author saw").
    func unfreeze(_ id: String) async throws {
        var t = Cbb_Api_V1_AdminsThaw()
        t.device = Data(hex: id) ?? Data()
        try await admin(String(localized: "Unfreeze an admin computer", bundle: .app), .adminsThaw(t))
    }

    /// Freezes an admin computer, as one does with a stolen one.
    func freeze(_ id: String) async throws {
        var f = Cbb_Api_V1_AdminsFreeze()
        f.device = Data(hex: id) ?? Data()
        try await admin(String(localized: "Freeze an admin computer", bundle: .app), .adminsFreeze(f))
    }

    /// A hub command the computer refused or did not take, with the
    /// catalogue's word when the engine gave one (code command/<word>).
    private func refused(_ f: Engine.Failure, _ id: String) -> CommandRefused {
        let word = f.code.hasPrefix("command/") ? String(f.code.dropFirst("command/".count)) : ""
        return CommandRefused(
            reason: f.error.details.isEmpty ? f.message : f.error.details,
            why: word == "refused" ? "" : word,
            device: devices.first { $0.id == id }?.name ?? "")
    }

    /// Makes an admin computer a hub through the project's forwarder; the
    /// computer answers whether it is one.
    func makeHub(_ id: String) async throws {
        var s = Cbb_Api_V1_AwayServe()
        (s.device, s.on) = (Data(hex: id) ?? Data(), true)
        do {
            try await admin(String(localized: "Make a computer a hub", bundle: .app), .awayServe(s))
        } catch let f as Engine.Failure where f.code == "commands/not_done" || f.code.hasPrefix("command/") {
            throw refused(f, id)
        }
    }

    /// The hub whose offer this phone keeps and how its tunnel hides, as
    /// the member's away status says; nil while sync over the internet is off
    /// or no hub is known.
    func hubTunnel() async -> (hub: String, obfuscated: Bool, vless: Bool)? {
        guard let a = await awayState(), a.on else { return nil }
        let id = a.hub.id.hex
        return id.isEmpty ? nil : (id, a.obfuscated, a.vless)
    }

    /// Sets how the hub id hides its tunnel on strict networks: the hub
    /// command on again, keeping its addresses and forwarder, with AmneziaWG
    /// and VLESS each on or off; the hub answers.
    func setHubTunnel(_ id: String, obfuscate: Bool, vless: Bool) async throws {
        var s = Cbb_Api_V1_AwayServe()
        (s.device, s.on, s.keep) = (Data(hex: id) ?? Data(), true, true)
        (s.obfuscateOn, s.obfuscateOff) = (obfuscate, !obfuscate)
        (s.vlessOn, s.vlessOff) = (vless, !vless)
        do {
            try await admin(String(localized: "Make a computer a hub", bundle: .app), .awayServe(s))
        } catch let f as Engine.Failure where f.code == "commands/not_done" || f.code.hasPrefix("command/") {
            throw refused(f, id)
        }
    }

    /// Stops a computer being a hub: the hub command off, which the
    /// computer answers.
    func stopHub(_ id: String) async throws {
        var s = Cbb_Api_V1_AwayServe()
        // The person saw whether the group keeps another hub.
        (s.device, s.on, s.force) = (Data(hex: id) ?? Data(), false, true)
        do {
            try await admin(String(localized: "Stop a computer being a hub", bundle: .app), .awayServe(s))
        } catch let f as Engine.Failure where f.code == "commands/not_done" || f.code.hasPrefix("command/") {
            throw refused(f, id)
        }
    }

    /// Takes an admin's rights back on the root phone, after Face ID: the
    /// device stays in the group as a member (cbb admin -revoke).
    func takeAdmin(_ id: String) async throws {
        guard isRoot else { throw Failure.notRoot }
        var t = Cbb_Api_V1_AdminsTake()
        t.device = Data(hex: id) ?? Data()
        try await asking(String(localized: "Remove a device's admin rights", bundle: .app)) {
            try await call(.adminsTake(t))
        }
        await refresh()
    }

    /// Gives a device another name (docs/protocol.md, section 10): its record
    /// again with that name, signed with this phone's root or admin key
    /// after Face ID.
    func rename(_ id: String, to name: String) async throws {
        var r = Cbb_Api_V1_DevicesDisplayName()
        (r.device, r.name) = (Data(hex: id) ?? Data(), name)
        try await admin(String(localized: "Rename a device", bundle: .app), .devicesDisplayName(r))
    }

    /// Sets the sync mode of a device (docs/protocol.md, section 15): this
    /// phone's own at once; another's by a command signed with this phone's
    /// root or admin key after Face ID, sync off for own, on for any other.
    func setMode(_ id: String, to mode: String) async throws {
        if id == me {
            try modeBox.set(mode)
            try await tellSync(on: mode != "own", forMS: 0)
            return
        }
        var c = Cbb_Api_V1_CommandSend()
        if mode == "own" { c.syncOff = .init() } else { c.syncOn = .init() }
        try await command(String(localized: "Change a computer's sync mode", bundle: .app), id, c)
    }

    /// Turns sync on this phone on, or off for forMS milliseconds, 0 for
    /// until turned on again (design.md, "Sync on and off"): off, the
    /// clipboard is this phone's own, both ways. Needs no rights.
    func setSync(_ on: Bool, forMS: Int64) throws {
        try modeBox.set(on ? "shared" : "own")
        Task {
            do { try await tellSync(on: on, forMS: on ? 0 : forMS) } catch {
                modeLog.error("turning sync \(on ? "on" : "off", privacy: .public): \(String(reflecting: error), privacy: .public)")
            }
        }
    }

    /// Tells the member whether this phone syncs, and keeps the standing it
    /// answers.
    private func tellSync(on: Bool, forMS: Int64) async throws {
        guard inGroup else { return }
        var s = Cbb_Api_V1_ClipSync()
        (s.on, s.forMs) = (on, UInt64(max(0, forMS)))
        if case let .standing(st)? = try await call(.clipSync(s)) { standing = st }
    }

    /// Mutes a device for the whole group for forMS milliseconds, 0 for
    /// until an admin unmutes it, or with on false ends its mute: a command
    /// signed with this phone's root or admin key after Face ID, passed on
    /// by a hub when this phone is not connected to it.
    func setMuted(_ id: String, _ on: Bool, forMS: Int64 = 0) async throws {
        guard isAdmin else { throw Failure.notAdmin }
        var c = Cbb_Api_V1_CommandSend()
        if on { c.mute.forMs = UInt64(max(0, forMS)) } else { c.unmute = .init() }
        try await command(on ? String(localized: "Mute a device", bundle: .app) : String(localized: "Unmute a device", bundle: .app), id, c)
        if id == me { await refresh() }
    }

    /// Puts text where the focus of a computer is (design.md, "Remote
    /// paste"): a paste command signed with this phone's root or admin key
    /// after Face ID; the computer answers once the text is in, or why not.
    func paste(_ id: String, text: String, method: String, enter: Bool, secret: Bool) async throws {
        var c = Cbb_Api_V1_CommandSend()
        c.paste.text = text
        (c.paste.secret, c.paste.type, c.paste.enter) = (secret, method == "type", enter)
        try await command(String(localized: "Paste on a device", bundle: .app), id, c)
    }

    /// Pastes a picture or files where a computer's focus is
    /// (docs/protocol.md, section 15): they go to the group as a copy, then
    /// a paste command names that copy; the computer fetches it, puts it in
    /// its clipboard and presses the paste keys.
    func pasteMedia(_ id: String, parts: [Cbb_Api_V1_MediaPart], enter: Bool) async throws {
        guard inGroup else { throw Failure.notConnected }
        try notMuted()
        let sent = try await sendMedia(parts)
        var c = Cbb_Api_V1_CommandSend()
        c.paste.copy = sent.id
        c.paste.enter = enter
        try await command(String(localized: "Paste on a device", bundle: .app), id, c)
    }

    /// Runs a quick action on a device (docs/protocol.md, section 15): an
    /// action command names it; the device defines what it does and runs it
    /// only when its user turned it on there.
    func runAction(_ id: String, name: String) async throws {
        var c = Cbb_Api_V1_CommandSend()
        c.action.id = name
        try await command(String(localized: "Run a quick action", bundle: .app), id, c)
    }

    /// Turns every quick action off on a device; only its user turns them
    /// on again.
    func actionsOff(_ id: String) async throws {
        var c = Cbb_Api_V1_CommandSend()
        c.actionsOff = .init()
        try await command(String(localized: "Run a quick action", bundle: .app), id, c)
    }

    /// Makes a phone or a computer an admin (docs/protocol.md, section 10,
    /// "Admins"): the root key, after Face ID, certifies the admin key the
    /// device offers. A key in a file is never an admin's (Failure.fileKey;
    /// D-151), nor a rootless install's (Failure.rootless).
    func makeAdmin(_ id: String) async throws {
        guard isRoot else { throw Failure.notAdmin }
        let d = list.first { $0.id.hex == id }
        if d?.kind != .phone, d?.rootless == true { throw Failure.rootless }
        if d?.key == .keyFiles { throw Failure.fileKey }
        try await asking(String(localized: "Make a device an admin", bundle: .app)) {
            var m = Cbb_Api_V1_AdminsMake()
            m.device = Data(hex: id) ?? Data()
            try await call(.adminsMake(m))
        }
        await refresh()
    }

    /// Sets how long a copy (ms) or a secret (secretMS) lives, the other
    /// nil to keep it: a copies record, signed after Face ID by the root or
    /// an admin (docs/protocol.md, section 10, "The copies setting").
    func setTtl(ms: Int64?, secretMS: Int64?) async throws {
        var l = Cbb_Api_V1_GroupLifetimes()
        if let ms { l.copyMs = UInt64(max(0, ms)) }
        if let secretMS { l.secretMs = UInt64(max(0, secretMS)) }
        try await admin(String(localized: "Change how long copies and secrets last", bundle: .app), .groupLifetimes(l))
    }

    /// Requires attestation of the root's and admins' keys, or not
    /// (docs/guide/keys.md; D-151): a settings record, signed with the root
    /// key after Face ID.
    func setKeyLevel(_ level: String) async throws {
        guard isRoot else { throw Failure.notRoot }
        // The engine refuses it too; asked here first, the screen says why
        // before Face ID. A phone's keys are in its hardware.
        guard Records.levelAllows(level, store: Records.hardware) else { throw Failure.belowKeyLevel }
        var l = Cbb_Api_V1_GroupKeyLevel()
        l.level = level == Records.proven ? .keyProven : .keyHardware
        try await admin(String(localized: "Change whether the group requires attestation", bundle: .app), .groupKeyLevel(l))
    }

    /// Adds the group's watch with its key (docs/protocol.md, section 10,
    /// "Watches"; D-140, D-148): the root's or an admin's key, after Face
    /// ID, signs its device record with the role watch, a member until the
    /// root makes it an admin as any device.
    func addWatch(_ request: WatchState.KeyRequest) async throws -> WatchState.Admission {
        guard inGroup, isAdmin else { throw Failure.notAdmin }
        var w = Cbb_Api_V1_DevicesAddWatch()
        (w.key, w.name, w.os) = (request.key, request.name, "watchos")
        // The watch's own member key, for its own network (D-146): the
        // group knows the watch by it.
        if let member = request.member { w.member = member }
        let r = try await asking(String(localized: "Add the watch to your group", bundle: .app)) {
            try await ask(.devicesAddWatch(w), "devices.add_watch") { if case let .devicesAddWatch(r) = $0 { r } else { nil } }
        }
        await refresh()
        return WatchState.Admission(device: r.device.id.isEmpty ? request.device : r.device.id.hex, group: groupID ?? "",
                                    request: request.device)
    }

    /// Takes a watch's new key, after the root took its admin key back, as
    /// its offer (D-144): nothing is signed, so no Face ID.
    func renewWatch(_ request: WatchState.KeyRequest) async throws {
        guard isRoot else { throw Failure.notRoot }
        guard let watch = Data(hex: request.device) else { throw Engine.Mismatch("watch device ID") }
        var w = Cbb_Api_V1_DevicesAddWatch()
        (w.key, w.name, w.os, w.watch) = (request.key, request.name, "watchos", watch)
        _ = try await ask(.devicesAddWatch(w), "devices.add_watch") { if case let .devicesAddWatch(r) = $0 { r } else { nil } }
        await refresh()
    }

    /// The group's ID, hex; nil without a group.
    var groupID: String? {
        guard let g = snapshot?.group, let id = Data(base64Encoded: g), !id.isEmpty else { return nil }
        return id.hex
    }

    /// What the engine's process watch_sign asks next: the watch's
    /// signature over a message, or nothing more.
    enum WatchStep: Equatable {
        case sign(Data)
        case done
    }

    /// The last state of each process watch_sign that the phone read.
    private var watchVersions: [String: UInt64] = [:]

    /// Opens the engine's process watch_sign for what the watch asked
    /// (D-140): the engine writes it with the watch's key, and each
    /// message to sign goes to the watch. No Face ID here: the watch asks
    /// for its person on the wrist.
    func watchSign(_ ask: WatchState.Sign) async throws -> String {
        guard let device = Data(hex: ask.device), let watch = Data(hex: ask.watch) else { throw Failure.unreachable }
        var w = Cbb_Api_V1_ProcessOpen.WatchSign()
        (w.watch, w.key) = (watch, ask.key)
        switch ask.action {
        case "make_hub":
            var s = Cbb_Api_V1_AwayServe()
            (s.device, s.on) = (device, true)
            w.awayServe = s
        case "mute", "unmute":
            var c = Cbb_Api_V1_CommandSend()
            c.device = device
            if ask.action == "mute" { c.mute = .init() } else { c.unmute = .init() }
            w.commandSend = c
        case "freeze":
            var f = Cbb_Api_V1_AdminsFreeze()
            f.device = device
            w.adminsFreeze = f
        case "remove":
            var r = Cbb_Api_V1_MembersRemove()
            r.device = device
            w.membersRemove = r
        default:
            throw Failure.unreachable
        }
        var open = Cbb_Api_V1_ProcessOpen()
        open.watchSign = w
        let o = try await self.ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        watchVersions[o.process] = 0
        return o.process
    }

    /// Hands the watch's signature, DER, to process p.
    func watchSigned(_ p: String, signature: Data) async throws {
        var a = Cbb_Api_V1_ProcessAnswer()
        (a.process, a.signature) = (p, signature)
        try await call(.processAnswer(a))
    }

    /// Waits for process p's next message to sign, or its end.
    func watchNext(_ p: String) async throws -> WatchStep {
        let until = Date().addingTimeInterval(120)
        while Date() < until {
            let st = try await next(p, watchVersions[p] ?? 0)
            watchVersions[p] = st.version
            switch st.state {
            case let .needSignature(n)?: return .sign(n.message)
            case .done?: return .done
            case let .failed(f)?: throw Engine.Failure(f.error)
            case .closed?: throw Failure.unreachable
            default: continue
            }
        }
        throw Failure.unreachable
    }

    func watchClose(_ p: String) {
        watchVersions[p] = nil
        closeProcess(p)
    }

    // MARK: Changing the root

    /// The change of root under way: its process, the recovery key it read
    /// and the devices left out last; nil when none is.
    private var changing: (process: String, recovery: RecoveryInput, leftOut: [String])?

    /// Who stays after moving the group's root to this phone with the
    /// recovery key (docs/design.md, "Changing the root"): the list the
    /// engine writes, with leaveOut unticked. A new key opens a new change;
    /// the same key only changes who is left out.
    func changePreview(_ recovery: RecoveryInput, leaveOut: [String]) async throws -> ChangePreview {
        if changing?.recovery != recovery {
            cancelChangeRoot()
            var open = Cbb_Api_V1_ProcessOpen()
            open.changeRoot = .init()
            let p = try await ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o.process } else { nil } }
            changing = (p, recovery, [])
            do {
                var a = Cbb_Api_V1_ProcessAnswer()
                a.process = p
                switch recovery {
                case let .qr(t):
                    a.sheet.qr = t
                    try await call(.processAnswer(a))
                case let .text(t):
                    a.sheet.text = t
                    try await call(.processAnswer(a))
                case let .card(pin):
                    (a.card.pin, a.card.transport) = (pin, "apdu")
                    let answer = a
                    try await onCard(prompt: String(localized: "Hold the YubiKey with the recovery key to the top of the phone.", bundle: .app),
                                     done: String(localized: "The YubiKey opened the recovery key.", bundle: .app), plugged: {}) { e in
                        _ = try e.call(.processAnswer(answer))
                    }
                }
            } catch {
                cancelChangeRoot()
                throw error
            }
        }
        guard let c = changing else { throw Failure.unreachable }
        if c.leftOut != leaveOut {
            var a = Cbb_Api_V1_ProcessAnswer()
            a.process = c.process
            a.leaveOut.devices = leaveOut.compactMap { Data(hex: $0) }
            try await call(.processAnswer(a))
            changing?.leftOut = leaveOut
        }
        let st = try await next(c.process, 0, timeoutMS: 0)
        if case let .failed(f)? = st.state { throw Engine.Failure(f.error) }
        guard case let .preview(p)? = st.state else { throw Engine.Mismatch("process.next change_root") }
        return p
    }

    /// Moves the group's root to this phone as the preview of recovery and
    /// leaveOut showed it: a new root key in the Secure Enclave behind Face
    /// ID, and the engine signs the change with the recovery key and the
    /// new root's first records with that key. The screen lets the person
    /// confirm only with overWaiting when a change already waits for its
    /// records; the engine then writes over it.
    func changeRoot(_ recovery: RecoveryInput, leaveOut: [String], overWaiting _: Bool) async throws {
        _ = try await changePreview(recovery, leaveOut: leaveOut)
        guard let p = changing?.process else { throw Failure.unreachable }
        let before = handedKey()
        do {
            let root = try await newRootKey(reason: String(localized: "Make this phone the group's main device", bundle: .app))
            let token = host.unlock(root)
            defer { host.lock(token) }
            var k = Cbb_Api_V1_HostGroupKey()
            k.key = Self.point(root.publicKeyDER)
            try await call(.hostGroupKey(k))
            var a = Cbb_Api_V1_ProcessAnswer()
            (a.process, a.confirm) = (p, true)
            try await call(.processAnswer(a))
            let st = try await next(p, 0, timeoutMS: 0)
            if case let .failed(f)? = st.state { throw Engine.Failure(f.error) }
        } catch {
            var k = Cbb_Api_V1_HostGroupKey()
            k.key = before
            _ = try? await call(.hostGroupKey(k))
            throw error
        }
        cancelChangeRoot()
        await refresh()
        await handGroupKey()
    }

    /// Ends a change of root the person left.
    func cancelChangeRoot() {
        guard let c = changing else { return }
        changing = nil
        closeProcess(c.process)
    }

    // MARK: Restoring the group

    /// Restores the group with its recovery key on this phone in no group
    /// (docs/protocol.md, "Restoring with the recovery key"): a new root key
    /// in the Secure Enclave behind Face ID, then the engine reads the key,
    /// and the app browses the local network by Bonjour for the devices of
    /// the group the sheet names and hands them over; the engine takes the
    /// group from the first that answers and makes this phone its main
    /// device. Every device stays; the group runs at once.
    func restoreGroup(_ recovery: RecoveryInput) async throws {
        guard !inGroup, engine != nil else { return }
        let root = try await newRootKey(reason: String(localized: "Make this phone the group's main device", bundle: .app))
        let token = host.unlock(root)
        defer { host.lock(token) }
        var k = Cbb_Api_V1_HostGroupKey()
        k.key = Self.point(root.publicKeyDER)
        try await call(.hostGroupKey(k))
        do {
            var open = Cbb_Api_V1_ProcessOpen()
            open.changeRoot = .init()
            let opened = try await ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
            let p = opened.process
            defer { closeProcess(p) }
            var a = Cbb_Api_V1_ProcessAnswer()
            a.process = p
            switch recovery {
            case let .qr(t): a.sheet.qr = t
            case let .text(t): a.sheet.text = t
            case .card: throw Failure.unreachable
            }
            try await call(.processAnswer(a))
            var st = try await next(p, 0, timeoutMS: 0)
            var browsing: Task<Void, Never>?
            defer { browsing?.cancel() }
            while true {
                try Task.checkCancellation()
                switch st.state {
                case let .connecting(c)?:
                    if browsing == nil, c.hasBrowse {
                        let group = c.browse.group.lowercased()
                        browsing = Task { [weak self] in await self?.handMembers(of: group, to: p) }
                    }
                case .done?:
                    try modeBox.newDevice()
                    joined()
                    return
                case let .failed(f)?:
                    throw Engine.Failure(f.error)
                case .closed?:
                    throw Failure.timedOut
                default:
                    break
                }
                st = try await next(p, st.version)
            }
        } catch {
            KeychainIdentity.removeKey(label: Self.caLabel)
            _ = try? await call(.hostGroupKey(.init()))
            throw error
        }
    }

    /// Browses for the devices of the group whose tag is group (TXT g; any
    /// group's when empty), without an open pairing window, and hands each
    /// new one's addresses to the restoring process p until cancelled.
    private func handMembers(of group: String, to p: String) async {
        let found = OSAllocatedUnfairLock<Set<FoundMember>>(initialState: [])
        let b = BonjourBrowser { all in
            found.withLock { $0 = all.filter { !$0.pairing && $0.group != nil && (group.isEmpty || $0.group?.lowercased() == group) } }
        }
        b.start()
        defer { b.stop() }
        var handed = Set<String>()
        while !Task.isCancelled {
            for m in found.withLock({ $0 }) where !handed.contains(m.device) {
                let addrs = await b.addresses(of: m.device)
                guard !addrs.isEmpty else { continue }
                var a = Cbb_Api_V1_ProcessAnswer()
                a.process = p
                a.found.addrs = addrs
                do {
                    try await call(.processAnswer(a))
                    handed.insert(m.device)
                    pairLog.notice("handed over a device of the group to restore from")
                } catch {
                    pairLog.error("the device found was not taken: \(String(reflecting: error), privacy: .public)")
                }
            }
            try? await Task.sleep(for: .milliseconds(300))
        }
    }

    // MARK: Internet and the relay

    /// Sync over the internet as the member runs it; nil outside a group.
    private func awayState() async -> Cbb_Api_V1_Away? {
        guard inGroup, let s = state, s.hasInternet else { return nil }
        return s.internet
    }

    /// Why sync over the internet of 0.6 does not get through, as the member says.
    struct Away06Failure: Error, CustomStringConvertible {
        let message: String
        var description: String { message }
    }

    /// Why the phone does not sync (docs/apps.md, "Why it does not sync"),
    /// as the member says.
    func why() async -> [WhyReason] {
        guard inGroup else { return [WhyReason(code: "not_in_group", level: "stop")] }
        return (state?.why ?? []).map(WhyReason.init)
    }

    /// The blind relay as Settings shows it; nil without a group.
    func relayStatus() async -> AppModel.BlindRelay? {
        guard inGroup else { return nil }
        let a = await awayState()
        let (status, error) = AwayOn06.relayStatus(a)
        let relay = a.flatMap { $0.hasRelay && !$0.relay.endpoint.isEmpty ? HubState.Forwarder(endpoint: $0.relay.endpoint, pin: "") : nil }
        var r = AppModel.BlindRelay(status: status, error: error, relay: relay, online: Int(a?.relay.online ?? 0))
        r.project = a?.relay.project == true
        r.editable = isRoot
        r.periodOverdue = isRoot && a?.periodOverdue == true
        return r
    }

    /// Sets the group's relay (docs/design.md, "Blind relay") at address,
    /// whose key is pin, after the user read what a relay learns; both
    /// empty meet at no relay. Only the root writes it, into the group's
    /// settings, signed with the root key after Face ID.
    func setRelay(address: String, pin: String) async throws {
        guard isRoot else { throw Failure.needsRoot }
        let a = address.trimmingCharacters(in: .whitespaces), p = pin.trimmingCharacters(in: .whitespaces)
        var r = Cbb_Api_V1_AwayRelays()
        if a == "default", p == "default" {
            // The project's relay, by name: the engine knows its address and key.
            r.relays = ["default default"]
        } else if !a.isEmpty || !p.isEmpty {
            guard let ep = HubState.endpoint(a), !p.isEmpty else { throw RelayOnPhone.Failure.badRelay }
            r.relays = ["\(ep) \(p)"]
        }
        r.consent = true
        try await admin(String(localized: "Set the group's relay", bundle: .app), .awayRelays(r))
    }

    /// Sync over the internet as Settings shows it; nil without a group.
    func awayStatus() async -> (on: Bool, status: AwayFromHome.Status, error: Error?, hub: String?, hubs: [String])? {
        guard inGroup else { return nil }
        let a = await awayState()
        let connected = connectedIDs
        let status = AwayOn06.awayStatus(a) { connected.contains($0) }
        let error = a.flatMap { $0.error.isEmpty ? nil : Away06Failure(message: AwayOn06.reason($0.error, $0.detail)) }
        let id = a?.hub.id.hex ?? ""
        let hub = id.isEmpty || status == .connecting ? nil : id
        return (a?.on == true, status, error, hub, id.isEmpty ? [] : [id])
    }

    /// Turns sync over the internet on or off; on means the person agreed to
    /// reach a server on the internet.
    func setAwayFromHome(_ on: Bool) async throws {
        guard inGroup else { throw Failure.noGroup }
        var s = Cbb_Api_V1_AwaySet()
        (s.on, s.consent) = (on, on)
        try await call(.awaySet(s))
    }

    /// The app's entry: one Face ID, Touch ID or passcode check, which the
    /// keys then sign with for authorizedFor seconds (the engine hears it by
    /// host.entered), and with which the root phone renews the group's
    /// server credentials when the state names that duty (HM21), without
    /// asking again.
    func enter() async -> Bool {
        do {
            _ = try await authorized(reason: String(localized: "Unlock CBB", bundle: .app))
        } catch {
            return false
        }
        guard inGroup else { return true }
        var e = Cbb_Api_V1_HostEntered()
        e.untilMs = UInt64((Date().timeIntervalSince1970 + Self.authorizedFor) * 1000)
        do { try await call(.hostEntered(e)) } catch {
            keysLog.error("telling the engine of the entry: \(String(reflecting: error), privacy: .public)")
        }
        await renewPeriod()
        return true
    }

    /// On the root phone, renews the group's server credentials with the
    /// root key when the state names that duty, with the entry's check:
    /// only at the entry, never at another moment. A failure tries again at
    /// the next entry.
    private func renewPeriod() async {
        guard isRoot, state?.duties.contains("renew_server_keys") == true else { return }
        do {
            try await asking(String(localized: "Unlock CBB", bundle: .app)) {
                try await call(.hostPeriod(.init()))
            }
        } catch {
            relayLog.warning("renewing the group's server credentials; the next entry tries again: \(String(describing: error), privacy: .public)")
        }
    }

    // MARK: Syncing

    /// Starts finding the computers by Bonjour, once there is a group.
    private func startBrowsing() {
        guard inGroup, browser == nil, let e = engine else { return }
        let relay = Relay(group: groupTag, device: me ?? "", engine: e)
        relay.computers(Set(list.filter { !$0.self_p && $0.kind != .phone && $0.kind != .watch }.map(\.id.hex)))
        let browser = BonjourBrowser(log: { browseLog.notice("\($0, privacy: .public)") }) { found in relay.update(found) }
        relay.attach(browser: browser)
        browser.start()
        (self.browser, self.relay) = (browser, relay)
    }

    /// Sends what Share handed the app (ShareQueue), oldest first, once a
    /// device of the group is connected; what does not go stays for the
    /// next time.
    private func sendShared() async {
        let waiting = ShareQueue.items()
        guard !waiting.isEmpty, inGroup, await connected() else { return }
        for (folder, item) in waiting {
            do {
                if let text = item.text {
                    var s = Cbb_Api_V1_ClipSend()
                    s.text = text
                    s.secret = item.secret ?? false
                    try await call(.clipSend(s))
                } else {
                    let parts: [Cbb_Api_V1_MediaPart] = try item.parts.map { p in
                        var m = Cbb_Api_V1_MediaPart()
                        m.data = try Data(contentsOf: folder.appendingPathComponent(p.file))
                        if let path = p.path { m.path = path } else { m.type = p.type ?? "application/octet-stream" }
                        return m
                    }
                    if !parts.isEmpty { _ = try await sendMedia(parts) }
                }
                ShareQueue.remove(folder)
            } catch {
                syncLog.error("sending what was shared: \(String(reflecting: error), privacy: .public)")
                return
            }
        }
    }

    /// Tells the group the app came to the front or went to the background.
    func setForeground(_ on: Bool) {
        foreground = on
        // Back at the front the member connects at once, and without a
        // computer browsing starts again too, as iOS may have ended it.
        guard on, inGroup else { return }
        background = false
        Task {
            _ = try? await call(.hostResume(.init()))
            await tellAbilities()
            await refresh()
            if connectedIDs.isEmpty { browser?.restart() }
            await sendShared()
            await offerAdminKey()
        }
    }

    /// The app went to the background, or came back from it: there the
    /// member closes its connections with a goodbye and makes none, as iOS
    /// would end them anyway.
    func setBackground(_ on: Bool) {
        background = on
        // In the background the keys sign without asking no more: the
        // next signing action asks for Face ID again.
        if on { authorization.end() }
        guard inGroup else { return }
        Task { _ = try? await call(on ? .hostPause(.init()) : .hostResume(.init())) }
    }

    /// One pass of the background refresh (BackgroundRefresh): the member
    /// connects while it runs, and in the background lets go again after.
    func backgroundPass(_ running: Bool) {
        guard inGroup, background else { return }
        Task { _ = try? await call(running ? .hostResume(.init()) : .hostPause(.init())) }
    }

    /// The context of the user's last Face ID check and when it passed. It
    /// lets the keys sign for `lasts` seconds after the check, while the app
    /// stays at the front; after that, or on `end`, the context is
    /// invalidated, so no copy of it signs any more, and the next signing
    /// action asks again.
    final class Authorization: @unchecked Sendable {
        let lasts: TimeInterval
        private let now: () -> Date
        private let lock = NSLock()
        private var kept: (context: LAContext, at: Date)?

        init(lasts: TimeInterval, now: @escaping () -> Date = Date.init) { (self.lasts, self.now) = (lasts, now) }

        /// Keeps the context of a check that just passed.
        func keep(_ context: LAContext) {
            let old = lock.withLock { () -> LAContext? in
                defer { kept = (context, now()) }
                return kept?.context
            }
            if let old, old !== context { old.invalidate() }
        }

        /// The kept context while it lasts, or nil.
        func context() -> LAContext? {
            let (live, stale) = lock.withLock { () -> (LAContext?, LAContext?) in
                guard let k = kept else { return (nil, nil) }
                let age = now().timeIntervalSince(k.at)
                if age >= 0 && age < lasts { return (k.context, nil) }
                kept = nil
                return (nil, k.context)
            }
            stale?.invalidate()
            return live
        }

        /// Ends the window at once.
        func end() {
            let old = lock.withLock { () -> LAContext? in
                defer { kept = nil }
                return kept?.context
            }
            old?.invalidate()
        }
    }

    /// This phone's sync mode (docs/design.md, "Sync modes"), in the file
    /// mode beside the group's, as the computers keep it; shared when there
    /// is none. Until when sync is off, and an admin's mute, the engine
    /// keeps (its standing).
    final class ModeBox: @unchecked Sendable {
        private let lock = NSLock()
        private let url: URL

        /// A sync mode other than own, shared, receive and send.
        struct UnknownMode: Error { let mode: String }

        init(url: URL) { self.url = url }

        /// The mode saved, shared when none is.
        var saved: String {
            lock.withLock {
                let m = (try? String(contentsOf: url, encoding: .utf8))?.trimmingCharacters(in: .whitespacesAndNewlines)
                return m.flatMap { Member.modes.contains($0) ? $0 : nil } ?? "shared"
            }
        }

        /// Sets the sync mode and keeps it.
        func set(_ mode: String) throws {
            guard Member.modes.contains(mode) else { throw UnknownMode(mode: mode) }
            try lock.withLock { try Data((mode + "\n").utf8).write(to: url, options: .atomic) }
        }

        /// Gives a phone that just made or joined a group sync on, as a new
        /// device has it, unless it has its own choice from an earlier group.
        func newDevice() throws {
            if !FileManager.default.fileExists(atPath: url.path) { try set("shared") }
        }
    }

    /// The sync mode: own, shared, receive or send. Sync turned off for a
    /// while reads as shared once that time passes.
    var syncMode: String {
        let m = modeBox.saved
        guard m == "own", let s = standing else { return m }
        let until = s.syncOffUntilMs
        return !s.syncOff || (until > 0 && until <= UInt64(Self.nowMS)) ? "shared" : m
    }

    /// Until when an admin muted this phone, 0 for until an admin unmutes
    /// it; nil while it is not muted.
    var mutedUntilMS: Int64? {
        guard let s = standing, s.muted else { return nil }
        let until = Int64(clamping: s.mutedUntilMs)
        return until == 0 || until > Self.nowMS ? until : nil
    }

    /// Until when this phone's sync is off, 0 for until its user turns it
    /// on; nil while it syncs.
    var syncOffUntilMS: Int64? {
        guard syncMode == "own" else { return nil }
        guard let s = standing, s.syncOff else { return 0 }
        return Int64(clamping: s.syncOffUntilMs)
    }

    nonisolated static var nowMS: Int64 { Int64(Date().timeIntervalSince1970 * 1000) }

    /// Throws `Failure.muted` while an admin mutes this phone: its copies
    /// stay on it.
    private func notMuted() throws {
        if mutedUntilMS != nil { throw Failure.muted }
    }

    /// Hands the engine the members of the group that the browser finds,
    /// which it dials by the addresses Bonjour resolves, never this phone
    /// itself; the member checks each against the group's records when it
    /// connects.
    final class Relay: @unchecked Sendable {
        private let lock = NSLock()
        private let engine: Engine
        private var browser: BonjourBrowser?
        private var last: Set<FoundMember> = []
        /// The devices handed to the engine now, with their addresses.
        private var handed: [String: [String]] = [:]
        /// The group's computers as the records name them, in hex: one
        /// that announces an open pairing window is still dialed, since its
        /// member port takes members beside the device that pairs; a
        /// phone's window takes only the device that pairs.
        private var groupComputers: Set<String> = []
        /// The group tag the members publish; nil before the engine said it.
        let group: String?
        /// This phone's device ID, never dialed: its browser may find its
        /// own home window's announcement.
        let device: String

        init(group: String?, device: String, engine: Engine) {
            (self.group, self.device, self.engine) = (group, device, engine)
        }

        /// The browser that resolves the addresses.
        func attach(browser: BonjourBrowser) {
            lock.withLock { self.browser = browser }
            update(lock.withLock { last })
        }

        /// Whether addr is host:port with an IP address, as the member dials.
        static func numeric(_ addr: String) -> Bool {
            guard let (host, _) = LocalAddresses.split(addr) else { return false }
            return IPv4Address(host) != nil || IPv6Address(host) != nil
        }

        /// Takes the group's computers from the records, and hands the
        /// engine any that an open window kept back.
        func computers(_ ids: Set<String>) {
            let changed = lock.withLock { () -> Bool in
                defer { groupComputers = ids }
                return groupComputers != ids
            }
            if changed { update(lock.withLock { last }) }
        }

        /// The most members resolved and handed to the engine: as many as a
        /// group has devices (records::MAX_DEVICES). Anyone on the network
        /// may announce the group's tag, so the group's computers go first.
        static let maxKept = 256

        func update(_ found: Set<FoundMember>) {
            let (b, members): (BonjourBrowser?, [FoundMember]) = lock.withLock {
                last = found
                let wanted = found.filter {
                    (group == nil || $0.group == nil || $0.group == group) && $0.device != device
                        && (!$0.pairing || groupComputers.contains($0.device))
                }
                let ordered = wanted.sorted { a, b in
                    let (ka, kb) = (groupComputers.contains(a.device), groupComputers.contains(b.device))
                    return ka != kb ? ka : a.device < b.device
                }
                return (browser, Array(ordered.prefix(Self.maxKept)))
            }
            guard let b else { return }
            let engine = engine
            Task.detached {
                var want: [String: [String]] = [:]
                for m in members {
                    let addrs = (await b.addresses(of: m.device)).filter(Self.numeric)
                    if !addrs.isEmpty { want[m.device] = addrs }
                }
                let (gone, changed): ([String], [String: [String]]) = self.lock.withLock {
                    let gone = self.handed.keys.filter { want[$0] == nil }
                    let changed = want.filter { self.handed[$0.key] != $0.value }
                    self.handed = want
                    return (gone, changed)
                }
                for d in gone {
                    var l = Cbb_Api_V1_HostLost()
                    l.key = d
                    _ = try? engine.call(.hostLost(l))
                }
                for (d, addrs) in changed {
                    var f = Cbb_Api_V1_HostFound()
                    (f.key, f.addrs, f.device) = (d, addrs, Data(hex: d) ?? Data())
                    do { _ = try engine.call(.hostFound(f)) } catch {
                        relayLog.error("dialing \(d, privacy: .public): \(String(reflecting: error), privacy: .public)")
                    }
                }
            }
        }
    }

    // MARK: Copies

    /// A copy from another device (docs/design.md, "Sync model", D-128):
    /// Home shows it as the last received, and while the app is on the
    /// screen the phone listens like a computer and writes it, whatever its
    /// age; in the background it writes nothing. Only in a sync mode that
    /// takes the group's copies.
    private func copyArrived(_ c: Cbb_Api_V1_Copy) {
        let origin = c.origin.id.hex
        guard origin != me, !c.unread, c.kind != .files else { return }
        let image = Images.part(of: c) != nil
        guard image || (!c.text.isEmpty && c.kind != .media) else { return }
        let secret = Self.isSecret(c)
        let ttl = c.ttlMs > 0 ? Int64(clamping: c.ttlMs) : secret ? Records.defaultSecretTtlMS : Records.defaultTtlMS
        let until = Date().addingTimeInterval(Double(max(ttl - Int64(clamping: c.ageMs), 0)) / 1000)
        lastReceived = AppModel.Received(id: c.id.hex, from: name(of: c.origin), text: secret ? "" : c.text, until: until)
        onReceived?(lastReceived)
        guard foreground, !background, Member.receives(syncMode) else { return }
        Task {
            do {
                try await take(c)
            } catch {
                imageLog.error("taking a copy: \(String(reflecting: error), privacy: .public)")
            }
        }
    }

    /// Whether a copy is a secret, which stays on this phone only and for
    /// its lifetime.
    nonisolated private static func isSecret(_ c: Cbb_Api_V1_Copy) -> Bool { c.kind == .secret || c.kind == .secretHidden }

    /// Puts a copy from another device in this phone's clipboard: a text,
    /// an image fetched whole, or files saved in Files, or one image or
    /// video in Photos (true); then it waits no more.
    @discardableResult
    private func take(_ c: Cbb_Api_V1_Copy) async throws -> Bool {
        var photos = false
        var wrote: String?
        guard inGroup else { throw PendingGroup.Failure.noComputers }
        if c.kind == .files {
            guard await connected() else { throw PendingGroup.Failure.noComputers }
            photos = try await save(c)
        } else if let part = Images.part(of: c) {
            wrote = try await receive(c, image: part)
        } else if !c.text.isEmpty {
            write(c.text, secret: Self.isSecret(c), ttlMS: c.ttlMs > 0 ? Int64(clamping: c.ttlMs) : nil)
            wrote = c.text
        }
        var t = Cbb_Api_V1_ClipTook()
        t.copy = c.id
        _ = try? await call(.clipTook(t))
        // The app's own write is no copy: neither the next opening nor the
        // button reads it back while the change count stays.
        if let wrote { seen(UIPasteboard.general.changeCount, key: wrote) }
        return photos
    }

    /// What the button says it fetched.
    private func fetched(_ c: Cbb_Api_V1_Copy, photos: Bool = false) -> AppModel.SyncResult {
        if c.kind == .files { return .savedFiles(photos: photos) }
        let preview = Images.part(of: c) == nil && c.kind == .text ? Self.preview(c.text) : nil
        let origin = c.origin.id.hex
        return .fetched(from: devices.first { $0.id == origin && !$0.isSelf }?.name, preview: preview)
    }

    /// The last copy that came from another device, for Home's line (D-128).
    private(set) var lastReceived: AppModel.Received?
    /// Tells the app the last received copy changed.
    var onReceived: ((AppModel.Received?) -> Void)?

    /// The group's current copy, as the member holds it; nil before any.
    private func current() async throws -> Cbb_Api_V1_Copy? {
        try await ask(.clipCurrent(.init()), "clip.current") { if case let .clipCurrent(c) = $0 { c.hasCopy ? c.copy : nil } else { nil } }
    }

    /// Copy on Home's last received line: the copy goes into the clipboard
    /// and the line goes. nil when the group holds a newer copy now.
    func copyReceived(_ id: String) async throws -> AppModel.SyncResult? {
        guard inGroup else { throw PendingGroup.Failure.noComputers }
        lastReceived = nil
        onReceived?(nil)
        guard let c = try await current(), c.id.hex == id else { return nil }
        let photos = try await take(c)
        return fetched(c, photos: photos)
    }

    /// The clipboard's change count as the app last saw it (D-128): opening
    /// compares it to tell a copy made since. It keeps across starts.
    private var seenCount: Int {
        get { UserDefaults.standard.object(forKey: Self.seenCountKey) as? Int ?? -1 }
        set { UserDefaults.standard.set(newValue, forKey: Self.seenCountKey) }
    }
    nonisolated static let seenCountKey = "BoardSeen"
    /// The clipboard's key as the app last saw it, while it runs; nil when
    /// it does not know.
    private var seenKey: String?

    private func seen(_ count: Int, key: String?) {
        seenCount = count
        seenKey = key
    }

    /// The button's or the opening's answer from the member: whether the
    /// phone sends what it holds, and the copy it takes.
    private func decide(_ op: ApiRequest.OneOf_Op, _ what: String) async throws -> Cbb_Api_V1_ClipButtonResult {
        try await ask(op, what) { if case let .clipButton(r) = $0 { r } else { nil } }
    }

    /// The app's opening (docs/design.md, "The one button", D-128): it swaps
    /// nothing. A clipboard changed since the app last saw it (the change
    /// count) goes out, when the user lets the app read it (mayRead);
    /// otherwise the phone takes the group's copy, each only in a sync mode
    /// that sends or takes by itself. A changed clipboard the app may not
    /// read stays as it is. nil when nothing went either way.
    func opened(mayRead: Bool) async throws -> AppModel.SyncResult? {
        guard inGroup else { return nil }
        _ = await connected()
        let count = UIPasteboard.general.changeCount
        let changed = count != seenCount
        if changed && !mayRead { return nil }
        let board: AppModel.Board? = changed ? try await Self.readBoard() : nil
        let key = changed ? (board?.key ?? "") : (seenKey ?? "")
        seen(count, key: key.isEmpty ? nil : key)
        var o = Cbb_Api_V1_ClipOpened()
        (o.board, o.changed) = (key, changed)
        let s = try await decide(.clipOpened(o), "clip.opened")
        // Opening is the phone syncing by itself, so it follows the sync mode:
        // in the mode receive it sends nothing, in the mode send it takes nothing.
        if s.sends, let board, Member.sends(syncMode) { return try await send(board) }
        guard s.hasCopy, Member.receives(syncMode) else { return nil }
        let photos = try await take(s.copy)
        return fetched(s.copy, photos: photos)
    }

    /// The one button, and Back Tap through Shortcuts (docs/design.md, "The
    /// one button", D-128): a strict swap. What the clipboard holds goes to
    /// the group and the group's copy comes into the clipboard; an empty
    /// clipboard, or one holding the group's copy, only takes. board is
    /// what the paste button or Shortcuts handed over; without it the
    /// button reads the clipboard. secret sends a text as a secret (Send as
    /// a secret, from the long press on the icon).
    func sync(board given: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult {
        guard inGroup else { throw PendingGroup.Failure.noComputers }
        var board: AppModel.Board
        let count = UIPasteboard.general.changeCount
        if count == seenCount, let own = seenKey {
            // What the app itself wrote is still there: not read back.
            board = AppModel.Board(own: own)
        } else if let given { board = given } else { board = try await Self.readBoard() }
        if secret { board.secret = true }
        var b = Cbb_Api_V1_ClipButton()
        b.board = board.key ?? ""
        let s = try await decide(.clipButton(b), "clip.button")
        var sent: AppModel.SyncResult?
        if s.sends, board.own == nil { sent = try await send(board) }
        guard s.hasCopy else {
            if let sent { return sent }
            if !(await connected()) { throw PendingGroup.Failure.noComputers }
            return .nothingNew
        }
        let photos = try await take(s.copy)
        let got = fetched(s.copy, photos: photos)
        if sent != nil, case let .fetched(from, preview) = got { return .swapped(from: from, preview: preview) }
        return got
    }

    /// Sends what the clipboard held to the group.
    /// Text goes without a connection: the member keeps it as the group's
    /// copy and hands it to each peer as its connection opens. An image
    /// waits for a computer, which fetches it from the phone.
    private func send(_ board: AppModel.Board) async throws -> AppModel.SyncResult {
        try notMuted()
        if let image = board.image {
            guard await connected() else { throw PendingGroup.Failure.noComputers }
            var p = Cbb_Api_V1_MediaPart()
            (p.type, p.data) = (image.type, image.data)
            _ = try await sendMedia([p])
        } else if let t = board.text {
            var s = Cbb_Api_V1_ClipSend()
            (s.text, s.secret) = (t, board.secret)
            try await call(.clipSend(s))
        }
        return .sent(to: devices.filter { $0.online && !$0.isSelf }.map(\.name).sorted())
    }

    /// Sends images or files: the computers fetch them from this phone.
    /// Answers the copy as sent.
    private func sendMedia(_ parts: [Cbb_Api_V1_MediaPart]) async throws -> Cbb_Api_V1_Copy {
        var m = Cbb_Api_V1_ClipSendMedia()
        m.parts = parts
        return try await ask(.clipSendMedia(m), "clip.send_media") { if case let .clipSendMedia(r) = $0 { r.copy } else { nil } }
    }

    /// What the clipboard holds, read by the app itself, which iOS may ask
    /// the user to allow: a text first, as most copies with an image carry
    /// its text too. Read off the main thread: the read waits while iOS
    /// asks, and on the main thread the app froze until the user answered.
    nonisolated private static func readBoard() async throws -> AppModel.Board {
        try await Task.detached(priority: .userInitiated) {
            let pb = UIPasteboard.general
            let text = pb.hasStrings ? pb.string : nil
            let image = text == nil ? Images.read(pb) : nil
            if text == nil, image == nil, pb.numberOfItems > 0 {
                throw ClipboardUnreadable(items: pb.numberOfItems, hasStrings: pb.hasStrings, types: pb.types, changeCount: pb.changeCount)
            }
            return AppModel.Board(text: text, image: image, secret: text != nil && Self.concealed(pb.types))
        }.value
    }

    /// The type an app adds to a copy it marks concealed, as password
    /// managers do (nspasteboard.org): such a copy goes out as a secret.
    nonisolated static let concealedType = "org.nspasteboard.ConcealedType"

    /// Whether a clipboard with these types holds a concealed copy.
    nonisolated static func concealed(_ types: [String]) -> Bool { types.contains(concealedType) }

    /// The start of a text the button fetched, on one line, for the line
    /// that says it is ready to paste.
    nonisolated static func preview(_ text: String, max: Int = 30) -> String {
        let line = text.split(whereSeparator: \.isNewline).first.map(String.init) ?? ""
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        return trimmed.count > max ? String(trimmed.prefix(max)) + "…" : trimmed
    }

    /// Whether a computer is connected, waiting up to connectWaitMS for
    /// one: back from the background, the connections iOS dropped take a
    /// moment to come back. Keeps the devices, and so the dots, in step.
    private func connected() async -> Bool {
        await waitConnected(timeoutMS: Self.connectWaitMS)
    }

    /// Waits until a computer connects, up to timeoutMS, as the engine
    /// tells (host.wait), and keeps the devices in step.
    func waitConnected(timeoutMS: UInt32) async -> Bool {
        guard inGroup else { return false }
        var w = Cbb_Api_V1_HostWait()
        w.timeoutMs = timeoutMS
        let on: Bool = (try? await ask(.hostWait(w), "host.wait") { if case let .hostWait(r) = $0 { r.connected } else { nil } }) ?? false
        await refresh()
        return on
    }

    /// Fetches the images or files of the copy c into a new folder of its
    /// own, which the caller removes; each part with the file it is in.
    private func fetch(_ c: Cbb_Api_V1_Copy, limit: Int64) async throws -> (dir: URL, parts: [Cbb_Api_V1_MediaPart]) {
        let size = c.media.reduce(Int64(0)) { $0 + Int64(clamping: $1.size) }
        if size > limit { throw Content.Failure.tooLarge(size: size, limit: limit) }
        if c.unread { throw Content.Failure.unread }
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-fetch-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        do {
            var m = Cbb_Api_V1_ClipMedia()
            (m.copy, m.into, m.max) = (c.id, dir.appendingPathComponent("copy", isDirectory: true).path, UInt64(limit))
            let parts = try await ask(.clipMedia(m), "clip.media") { if case let .clipMedia(r) = $0 { r.parts } else { nil } }
            return (dir, parts)
        } catch {
            try? FileManager.default.removeItem(at: dir)
            throw error
        }
    }

    /// Fetches the files a computer copied into the app's folder in Files,
    /// Received, with their folders; a name taken there gets a number. One
    /// image or video goes to Photos instead (true) when the user allows it.
    private func save(_ c: Cbb_Api_V1_Copy) async throws -> Bool {
        let fm = FileManager.default
        let root = try fm.url(for: .documentDirectory, in: .userDomainMask, appropriateFor: nil, create: true).appendingPathComponent("Received", isDirectory: true)
        // Each top-level name of the copy, made free in Received.
        var renamed: [String: String] = [:]
        func target(_ path: String) -> URL {
            let parts = path.split(separator: "/").map(String.init)
            if renamed[parts[0]] == nil {
                var name = parts[0], n = 2
                let ext = (parts[0] as NSString).pathExtension, base = (parts[0] as NSString).deletingPathExtension
                while fm.fileExists(atPath: root.appendingPathComponent(name).path) {
                    name = ext.isEmpty ? "\(base) (\(n))" : "\(base) (\(n)).\(ext)"
                    n += 1
                }
                renamed[parts[0]] = name
            }
            return parts.dropFirst().reduce(root.appendingPathComponent(renamed[parts[0]]!)) { $0.appendingPathComponent($1) }
        }
        // The engine fetches the copy's files, opens and checks them before
        // any is placed.
        let (dir, parts) = try await fetch(c, limit: Images.maxCopy)
        defer { try? fm.removeItem(at: dir) }
        if await Gallery.add(parts, of: c.media) { return true }
        for p in parts where !p.path.isEmpty {
            let url = target(p.path)
            if p.dir {
                try fm.createDirectory(at: url, withIntermediateDirectories: true)
                continue
            }
            try fm.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try fm.moveItem(at: URL(fileURLWithPath: p.file), to: url)
        }
        return false
    }

    /// Fetches a computer's image whole and puts it on this phone's
    /// clipboard, with its text.
    /// Answers the key the core compares the image by.
    private func receive(_ c: Cbb_Api_V1_Copy, image part: Cbb_Api_V1_MediaPart) async throws -> String {
        let (dir, parts) = try await fetch(c, limit: Images.maxCopy)
        defer { try? FileManager.default.removeItem(at: dir) }
        guard let got = parts.first(where: { !$0.dir && $0.type == part.type }) else { throw Content.Failure.noParts }
        let data = try Data(contentsOf: URL(fileURLWithPath: got.file))
        let type = part.type.isEmpty ? "image/png" : part.type
        Images.write(data, type: type, alt: c.text)
        await Gallery.keep(data, type: type)
        return Images.Copied(type: type, data: data).key
    }

    /// How long a secret stays in the clipboard when it carries no lifetime
    /// of its own (docs/design.md, "Secrets"; D-129).
    nonisolated static let secretTTL: TimeInterval = 60

    /// Puts a text into the phone's clipboard; a secret stays on this phone
    /// only and for its lifetime, as its sender stamped it.
    private func write(_ text: String, secret: Bool, ttlMS: Int64? = nil) {
        // Local only: the group carries its copies itself, and Universal
        // Clipboard would hand them to Apple devices outside it. A secret
        // is marked concealed, as password managers mark theirs, and leaves
        // when its lifetime ends.
        if secret {
            let ttl = ttlMS.map { TimeInterval($0) / 1000 } ?? Self.secretTTL
            UIPasteboard.general.setItems([[UTType.plainText.identifier: text, Self.concealedType: Data()]],
                                          options: [.localOnly: true, .expirationDate: Date().addingTimeInterval(ttl)])
        } else {
            UIPasteboard.general.setItems([[UTType.plainText.identifier: text]], options: [.localOnly: true])
        }
    }

    // MARK: Names and keys

    /// The public point of a P-256 key, the last 65 bytes of its
    /// SubjectPublicKeyInfo, as the engine names keys.
    nonisolated static func point(_ spki: Data) -> Data { spki.suffix(65) }

    /// A name that the records accept: 1 to 64 bytes without control
    /// characters, or "iPhone".
    nonisolated static func validName(_ s: String) -> String {
        var out = ""
        for ch in s where !ch.unicodeScalars.contains(where: { $0.properties.generalCategory == .control }) {
            if (out + String(ch)).utf8.count > 64 { break }
            out.append(ch)
        }
        return out.isEmpty ? "iPhone" : out
    }
}
