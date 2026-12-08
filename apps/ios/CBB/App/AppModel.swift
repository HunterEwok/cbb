// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import LocalAuthentication
import os
import SwiftUI
import UIKit

private let log = Logger(subsystem: "tools.cbb", category: "app")

/// The group as the app sees it: whether there is one, its computers,
/// admitting a device and joining another phone's group. LiveGroup is the
/// real one; PendingGroup stands in for previews.
@MainActor
protocol GroupController: AnyObject {
    var hasGroup: Bool { get }
    /// The group's tag; nil without a group.
    var groupTag: String? { get }
    /// The device tiles as the member keeps them, with the user's change op
    /// applied first (docs/apps.md, "What the member shows"); nil while no
    /// member runs. A change that does not fit throws and changes nothing.
    func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>?
    /// Whether this phone may add and remove devices.
    var isAdmin: Bool { get }
    var computers: [AppModel.Computer] { get }
    /// Every device of the group, this phone included.
    var devices: [AppModel.Computer] { get }
    /// Makes this phone's own key, which proves it to the other devices,
    /// unless it has one.
    func prepare() throws
    /// Removes a device from the group.
    func remove(_ id: String) async throws
    /// Whether the group removed this phone.
    var removed: Bool { get }
    /// Takes this phone out of its group: deletes its keys and the
    /// group's files and keeps the settings. The main device leaves with
    /// others in the group only removingAll; it gives the devices removed
    /// that were not connected.
    func leave(removingAll: Bool) async throws -> [String]
    /// Makes a computer an admin; only the root phone does.
    func makeAdmin(_ id: String) async throws
    /// The group's key level (Records.keyLevels) on the root phone; nil elsewhere.
    var keyLevel: String? { get }
    /// Sets the group's key level; only the root phone does.
    func setKeyLevel(_ level: String) async throws
    /// How long a copy and a secret live, in milliseconds (D-129).
    var ttlMS: (copy: Int64, secret: Int64) { get }
    /// Sets either, nil keeping it; the root and the admin phones do.
    func setTtl(ms: Int64?, secretMS: Int64?) async throws
    /// Unfreezes an admin computer that another admin froze.
    func unfreeze(_ id: String) async throws
    /// Freezes an admin computer, as one does with a stolen one.
    func freeze(_ id: String) async throws
    /// Makes an admin computer a hub through the project's forwarder (D-134).
    func makeHub(_ id: String) async throws
    /// Stops a computer being a hub.
    func stopHub(_ id: String) async throws
    /// The hub this phone keeps an offer of while sync over the internet is
    /// on, and how its tunnel hides on strict networks; nil without one.
    func hubTunnel() async -> (hub: String, obfuscated: Bool, vless: Bool)?
    /// Sets how the hub's tunnel hides on strict networks, with a hub
    /// command the hub answers; the root or an admin.
    func setHubTunnel(_ id: String, obfuscate: Bool, vless: Bool) async throws
    /// Takes an admin's rights back; only the root phone does.
    func takeAdmin(_ id: String) async throws
    /// Whether this phone holds the group's root.
    var isRoot: Bool { get }
    /// Whether the saved group was made before 0.6, which this version no
    /// longer runs (D-126): the app offers only Leave.
    var before06: Bool { get }
    /// Adds the paired watch to the group with the key it made, with the
    /// role watch; only the root phone does. Returns what the watch keeps.
    func addWatch(_ request: WatchState.KeyRequest) async throws -> WatchState.Admission
    /// Takes the new key of a watch whose admin key the root took back as
    /// its offer, so that "Make admin" works again (D-144); only the root.
    func renewWatch(_ request: WatchState.KeyRequest) async throws
    /// The group's ID, hex; nil without a group.
    var groupID: String? { get }
    /// Whether the watch near this phone may act with the phone's rights:
    /// it keeps the password of the phone's root or admin key (D-145).
    var watchActsNear: Bool { get }
    /// Whether the phone's root or admin key has a password its watch can
    /// keep; a key made before D-145 has none.
    var keyHasPassword: Bool { get }
    /// The password of the phone's root or admin key, after Face ID, for
    /// its watch to keep (D-145).
    func passwordForWatch() async throws -> Data
    /// Notes whether the watch keeps that password.
    func watchKept(_ keeps: Bool)
    /// The devices of the group this phone reaches now over a link of its
    /// own, such as its watch over WatchConnectivity, by their IDs, hex:
    /// the engine shows them online (host.near, docs/api.md).
    func near(_ devices: [String])
    /// Opens the engine's process watch_sign for what an admin watch asked
    /// (D-140) and returns its name.
    func watchSign(_ ask: WatchState.Sign) async throws -> String
    /// Hands the watch's signature to the process.
    func watchSigned(_ p: String, signature: Data) async throws
    /// The process's next message for the watch to sign, or its end.
    func watchNext(_ p: String) async throws -> LiveGroup.WatchStep
    func watchClose(_ p: String)
    /// Gives a device another name; only an admin phone does.
    func rename(_ id: String, to name: String) async throws
    /// Sets the sync mode of a connected computer; only an admin phone does.
    func setMode(_ id: String, to mode: String) async throws
    /// Turns sync on this phone on, or off for forMS milliseconds, 0 for
    /// until turned on again; needs no rights.
    func setSync(_ on: Bool, forMS: Int64) throws
    /// Mutes a device for the group for forMS milliseconds, 0 for until it
    /// is unmuted, or unmutes it; only an admin phone does.
    func setMuted(_ id: String, _ on: Bool, forMS: Int64) async throws
    /// Puts text where a computer's focus is; only an admin phone does.
    func paste(_ id: String, text: String, method: String, enter: Bool, secret: Bool) async throws
    /// Pastes a picture or files where a computer's focus is; only an admin phone does.
    func pasteMedia(_ id: String, parts: [Cbb_Api_V1_MediaPart], enter: Bool) async throws
    /// Runs a quick action on a device; only an admin phone does.
    func runAction(_ id: String, name: String) async throws
    /// Turns every quick action off on a device; only an admin phone does.
    func actionsOff(_ id: String) async throws
    /// Joins a group from afar by a remote invitation the user accepted;
    /// shown gets the fingerprint the inviting admin compares.
    func joinByInvite(_ text: String, shown: @escaping @MainActor (String) -> Void) async throws
    /// The one button (D-128): swaps what the phone holds, board or the
    /// clipboard read, with the group's copy; secret sends a text as a
    /// secret (Send as a secret).
    func sync(board: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult
    /// The app's opening (D-128): sends a clipboard changed since the app
    /// last saw it, when it may read it, or takes the group's copy; nil
    /// when nothing went either way.
    func opened(mayRead: Bool) async throws -> AppModel.SyncResult?
    /// Copy on Home's last received line; nil when a newer copy came.
    func copyReceived(_ id: String) async throws -> AppModel.SyncResult?
    /// Reads the app's state now; its revisions come by themselves.
    func refresh() async
    /// The devices an action waits for, by hex ID (docs/api.md, "Actions
    /// that wait").
    var pendingIDs: Set<String> { get }
    /// The action that waits for each device, by hex ID: whether it may be
    /// cancelled and whether its cancel runs (DC15, DC20).
    var pendingActions: [String: AppModel.Waiting] { get }
    /// Cancels the waiting action id: the engine sends its reverse once the
    /// device's outcome is known (DC20).
    func cancelIntent(_ id: String) async throws
    /// What runs after each new revision of the app's state.
    func observe(_ changed: @escaping @MainActor () -> Void)
    /// The app's entry (docs/scenario.md, "Entering the app"): asks for a
    /// face, a finger or the passcode; the check then counts as human
    /// confirmation for 30 seconds and does the state's duties. True once
    /// the person passed.
    func enter() async -> Bool
    /// Waits until a computer connects, up to timeoutMS milliseconds, as the
    /// engine tells (host.wait); true when one is connected.
    func waitConnected(timeoutMS: UInt32) async -> Bool
    /// Sync over the internet: whether it is on, where it stands and its last
    /// failure; nil without a group.
    func awayStatus() async -> (on: Bool, status: AwayFromHome.Status, error: Error?, hub: String?, hubs: [String])?
    /// Turns sync over the internet on or off.
    func setAwayFromHome(_ on: Bool) async throws
    /// Tells the group whether the app is in front.
    func setForeground(_ on: Bool)
    /// The app went to the background (true) or came back from it.
    func setBackground(_ on: Bool)
    /// One pass of the background refresh begins (true) or ends: the
    /// member connects for it, and lets go again after.
    func backgroundPass(_ running: Bool)
    /// Opens a remote invitation through a hub of the group, for a device
    /// far away; ask asks the user about the device that uses it, ended gets
    /// its name or why it ended without one.
    func invite(lifetime: Int, ask: @escaping @MainActor (Asking) async -> Bool,
                ended: @escaping @MainActor (Result<String, Error>) -> Void) async throws -> AppModel.Invitation
    /// The phone at a blind relay; nil without a group.
    func relayStatus() async -> AppModel.BlindRelay?
    /// Meets the group at a blind relay; both empty leave it.
    func setRelay(address: String, pin: String) async throws
    /// Why the phone does not sync, the reason that stops the most first.
    func why() async -> [WhyReason]
    /// The member's notices about the group (docs/apps.md, "Notices"),
    /// newest first.
    var notices: [Notice] { get }
    /// Hides a notice until something about it changes.
    func dismissNotice(_ id: String) async throws
    /// The last change of the group's root the member told of, until the
    /// person has seen it.
    var rootChanged: AppModel.RootChange? { get }
    /// The person saw the change of root.
    func rootChangeSeen()
    /// Who stays after moving the group's root to this phone with the
    /// recovery key, before anything is signed; leaveOut are the devices
    /// the person unticked.
    func changePreview(_ recovery: RecoveryInput, leaveOut: [String]) async throws -> ChangePreview
    /// Moves the group's root to this phone with the recovery key: a new
    /// root key in the Secure Enclave, Face ID, and leaveOut removed in the
    /// same act; overWaiting writes over a change whose records never came.
    func changeRoot(_ recovery: RecoveryInput, leaveOut: [String], overWaiting: Bool) async throws
    /// Makes a group on this phone and returns its recovery sheet, which
    /// the app shows once.
    func newGroup() async throws -> RecoverySheet
    /// The person kept the recovery sheet the group was made with.
    func sheetKept()
    /// Seals the new group's recovery key on a YubiKey instead of the
    /// sheet; plugged tells when the key was found.
    func sealOnCard(pin: String, plugged: @escaping @MainActor () -> Void) async throws
    /// Checks that text is a remote invitation of CBB; throws when it is
    /// none.
    func readInvite(_ text: String) throws
    /// Drops a change of root the person did not confirm.
    func cancelChangeRoot()
    /// Opens the group's home window: shown gets its QR code and
    /// six digits; returns the name of the device that joined. With
    /// joiner, a joining device's scanned code (D-154), the window takes
    /// that device alone and shows nothing.
    func openWindow(joiner: String, shown: @escaping @MainActor (_ qr: String, _ digits: String) -> Void) async throws -> String
    /// Joins a group by a window's QR code, or by the six digits
    /// typed from its screen (qr empty).
    func joinByWindow(_ qr: String, digits: String) async throws
    /// Joins a group by this phone's own code (D-154): shown gets its text
    /// for a device of the group to scan.
    func joinByOwnCode(shown: @escaping @MainActor (String) -> Void) async throws
    /// Restores the group with its recovery key on this phone in no group:
    /// it becomes the group's main device and every device stays.
    func restoreGroup(_ recovery: RecoveryInput) async throws
}

extension GroupController {
    var pendingIDs: Set<String> { [] }
    var pendingActions: [String: AppModel.Waiting] { [:] }
    func cancelIntent(_ id: String) async throws {}
    func observe(_ changed: @escaping @MainActor () -> Void) {}
    func enter() async -> Bool { true }
    var watchActsNear: Bool { false }
    var keyHasPassword: Bool { false }
    func passwordForWatch() async throws -> Data { throw PendingGroup.Failure.notReady }
    func watchKept(_ keeps: Bool) {}
    func near(_ devices: [String]) {}
    func newGroup() async throws -> RecoverySheet { throw PendingGroup.Failure.notReady }
    func sheetKept() {}
    func sealOnCard(pin: String, plugged: @escaping @MainActor () -> Void) async throws { throw PendingGroup.Failure.notReady }
    func readInvite(_ text: String) throws { throw PendingGroup.Failure.notReady }
    func cancelChangeRoot() {}
    func openWindow(joiner _: String, shown _: @escaping @MainActor (_ qr: String, _ digits: String) -> Void) async throws -> String {
        throw PendingGroup.Failure.notReady
    }
    func joinByWindow(_ qr: String, digits: String) async throws { throw PendingGroup.Failure.notReady }
    func joinByOwnCode(shown _: @escaping @MainActor (String) -> Void) async throws { throw PendingGroup.Failure.notReady }
    func restoreGroup(_ recovery: RecoveryInput) async throws { throw PendingGroup.Failure.notReady }
    var notices: [Notice] { [] }
    func dismissNotice(_ id: String) async throws {}
    var rootChanged: AppModel.RootChange? { nil }
    func rootChangeSeen() {}
    func changePreview(_ recovery: RecoveryInput, leaveOut: [String]) async throws -> ChangePreview { throw LiveGroup.Failure.noGroup }
    func changeRoot(_ recovery: RecoveryInput, leaveOut: [String], overWaiting: Bool) async throws { throw LiveGroup.Failure.noGroup }
    /// A stand-in tag for the tests' and previews' groups.
    var groupTag: String? { hasGroup ? "group" : nil }
    func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>? { nil }
    func unfreeze(_ id: String) async throws {}
    func freeze(_ id: String) async throws { throw LiveGroup.Failure.notAdmin }
    func makeHub(_ id: String) async throws { throw LiveGroup.Failure.notAdmin }
    func stopHub(_ id: String) async throws { throw LiveGroup.Failure.notAdmin }
    func hubTunnel() async -> (hub: String, obfuscated: Bool, vless: Bool)? { nil }
    func setHubTunnel(_ id: String, obfuscate: Bool, vless: Bool) async throws { throw LiveGroup.Failure.notAdmin }
    func takeAdmin(_ id: String) async throws { throw LiveGroup.Failure.notRoot }
    var removed: Bool { false }
    func leave(removingAll: Bool) async throws -> [String] { throw LiveGroup.Failure.noGroup }
    var isRoot: Bool { false }
    var before06: Bool { false }
    var keyLevel: String? { nil }
    func setKeyLevel(_ level: String) async throws { throw LiveGroup.Failure.notRoot }
    var ttlMS: (copy: Int64, secret: Int64) { (Records.defaultTtlMS, Records.defaultSecretTtlMS) }
    func setTtl(ms: Int64?, secretMS: Int64?) async throws { throw LiveGroup.Failure.notAdmin }
    func opened(mayRead: Bool) async throws -> AppModel.SyncResult? { nil }
    func copyReceived(_ id: String) async throws -> AppModel.SyncResult? { nil }
    func addWatch(_ request: WatchState.KeyRequest) async throws -> WatchState.Admission { throw LiveGroup.Failure.notAdmin }
    func renewWatch(_ request: WatchState.KeyRequest) async throws { throw LiveGroup.Failure.notRoot }
    var groupID: String? { hasGroup ? "67726f7570" : nil }
    func watchSign(_ ask: WatchState.Sign) async throws -> String { throw LiveGroup.Failure.notAdmin }
    func watchSigned(_ p: String, signature: Data) async throws { throw LiveGroup.Failure.notAdmin }
    func watchNext(_ p: String) async throws -> LiveGroup.WatchStep { throw LiveGroup.Failure.notAdmin }
    func watchClose(_ p: String) {}
    func joinByInvite(_ text: String, shown: @escaping @MainActor (String) -> Void) async throws { throw PendingGroup.Failure.notReady }
    func rename(_ id: String, to name: String) async throws {}
    func setMode(_ id: String, to mode: String) async throws {}
    func setSync(_ on: Bool, forMS: Int64) throws {}
    func setMuted(_ id: String, _ on: Bool, forMS: Int64) async throws {}
    func paste(_ id: String, text: String, method: String, enter: Bool, secret: Bool) async throws {}
    func pasteMedia(_ id: String, parts: [Cbb_Api_V1_MediaPart], enter: Bool) async throws {}
    func runAction(_ id: String, name: String) async throws {}
    func actionsOff(_ id: String) async throws {}
    func awayStatus() async -> (on: Bool, status: AwayFromHome.Status, error: Error?, hub: String?, hubs: [String])? { nil }
    func setAwayFromHome(_ on: Bool) async throws {}
    func setForeground(_ on: Bool) {}
    func setBackground(_ on: Bool) {}
    func backgroundPass(_ running: Bool) {}
    func waitConnected(timeoutMS: UInt32) async -> Bool { computers.contains { $0.online } }
    func invite(lifetime: Int, ask: @escaping @MainActor (Asking) async -> Bool,
                ended: @escaping @MainActor (Result<String, Error>) -> Void) async throws -> AppModel.Invitation {
        throw LiveGroup.Failure.notConnected
    }
    func relayStatus() async -> AppModel.BlindRelay? { nil }
    func setRelay(address: String, pin: String) async throws {}
    func why() async -> [WhyReason] { hasGroup ? [] : [WhyReason(code: "not_in_group", level: "stop")] }
}

/// What the app shows and does; the views only read it and call it.
/// Time iOS gives the app in the background, ended once, by the work or
/// by iOS when the time is up.
@MainActor
final class BackgroundTime {
    private var id = UIBackgroundTaskIdentifier.invalid

    init(name: String) {
        id = UIApplication.shared.beginBackgroundTask(withName: name) { [weak self] in
            Task { @MainActor in self?.end() }
        }
    }

    func end() {
        guard id != .invalid else { return }
        UIApplication.shared.endBackgroundTask(id)
        id = .invalid
    }
}

@MainActor
final class AppModel: ObservableObject {
    /// The one model of the running app, which the Shortcuts action uses
    /// too.
    static let shared: AppModel = {
        #if DEBUG
        // The made-up group of the screenshots and Home's UI tests.
        if let showcase = ShowcaseGroup.requested() { return AppModel(group: showcase) }
        #endif
        return AppModel(group: LiveGroup(), notifies: true)
    }()

    enum Phase: Equatable { case start, joining, home }

    /// A device of the group: a computer, or this phone.
    struct Computer: Identifiable, Equatable {
        let id: String
        var name: String
        /// Connected to this phone, or to a computer that is (throughHub).
        var online: Bool
        /// Online only through a connected computer, the hub over the
        /// internet, which passes commands on to it (docs/protocol.md, section
        /// 4, "Reach"); a hub command still needs it connected here.
        var throughHub = false
        /// "member", "phone" or "watch".
        var role = "member"
        /// What a member can do: "admin", "dials" and "hub".
        var caps: [String] = []
        /// Its operating system; nil when its record does not tell.
        var os: String?
        var isSelf = false
        /// An admin phone: it may add and remove devices.
        var admin = false
        /// The phone that holds the group's root.
        var isRoot = false
        /// A computer this phone, the root, can make an admin: it offers an
        /// admin key, or it is a watch that makes a new one when asked.
        var canMakeAdmin = false
        /// It offers the root an admin key now.
        var offersAdmin = false
        /// Its keys sit in a file, as its hello or else its record says: a
        /// thief with it can copy them.
        var keysInFile = false
        /// Where its keys are, as the group's records say: "file",
        /// "hardware" or "proven"; nil when unknown.
        var keys: String?
        /// It is a rootless install, as its hello or else its record says:
        /// never an admin or a hub (D-79).
        var rootless = false
        /// An admin computer another admin froze: the root or an admin phone
        /// unfreezes or removes it.
        var frozen = false
        /// What its hello says about its device, while it is connected.
        var device: Member.DeviceInfo?
        /// Its sync mode, as its hello says, while it is connected.
        var mode: String?
        /// The quick actions its hello says are on, while it is connected.
        var actions: [String] = []
        /// The records let it be a hub: the root's own device, an admin
        /// with the hub power, or a hub that only passes copies on.
        var mayHub = false
        /// A hub that only passes the copies on: none is sealed to it.
        var forwardOnly = false
        /// An admin muted it: its copies stay its own (design.md, "Muting a
        /// device"). This phone's own, or what a connected device's hello says.
        var muted: Hold?
        /// Sync is off on this phone, until when or until turned on; only on
        /// its own entry.
        var syncOff: Hold?
        /// One of the group's hubs, as the engine lists it.
        var hub = false
        /// What this phone may do to it now, as the engine says (the app
        /// API's Device.actions: "rename", "remove", "mute", "unmute",
        /// "make_hub", "stop_hub", "make_admin", "take_admin", "freeze",
        /// "thaw"): the card shows these buttons and no others.
        var may: Set<String> = []

        /// Whether it is a member with the capability c.
        func can(_ c: String) -> Bool { role == "member" && caps.contains(c) }
    }

    /// A mute or sync turned off that holds: until when, nil for until it is
    /// lifted.
    struct Hold: Equatable {
        var until: Date?

        /// From Unix milliseconds, 0 for until it is lifted; nil for none or
        /// one that ended.
        init?(ms: Int64?, now: Date = Date()) {
            guard let ms else { return nil }
            if ms == 0 { until = nil; return }
            let end = Date(timeIntervalSince1970: TimeInterval(ms) / 1000)
            guard end > now else { return nil }
            until = end
        }

        init(until: Date?) { self.until = until }
    }

    /// Whether a device's tile shows it muted, as the app's state shows it
    /// at once; for this phone, sync turned off.
    func shownMuted(_ d: Computer) -> Bool {
        if d.isSelf { return d.syncOff != nil }
        return d.muted != nil
    }

    /// Whether this phone may mute the device from its tile: another
    /// device, as an admin; its own tile has no corner (HM12 is gone).
    func mayMute(_ d: Computer) -> Bool { !d.isSelf && isAdmin }

    /// Sync turned off on this phone; nil while it is on.
    var syncOff: Hold? { devices.first(where: \.isSelf)?.syncOff }

    /// What the phone's clipboard holds, as the paste button or Shortcuts
    /// hands it to the app: a text, or an image.
    struct Board {
        var text: String?
        var image: Images.Copied?
        /// The text is a secret: the app that copied it marked it concealed
        /// (`org.nspasteboard.ConcealedType`, as password managers do), so
        /// it goes to the group as a secret.
        var secret = false
        /// What the app itself wrote into the clipboard, by the key the core
        /// compares it by, while the clipboard still holds it (docs/design.md,
        /// "The one button"): it is not read back and never goes out again.
        var own: String?
        /// What the button compares with the group's text: an image by its
        /// hash, which no text equals.
        var key: String? { own ?? image?.key ?? text }

        /// The board an item provider of the paste button holds: a text
        /// first, as most copies with an image carry its text too.
        static func load(_ providers: [NSItemProvider]) async -> Board {
            for p in providers where p.canLoadObject(ofClass: NSString.self) {
                let text: String? = await withCheckedContinuation { c in
                    _ = p.loadObject(ofClass: NSString.self) { s, _ in c.resume(returning: s as? String) }
                }
                if let text, !text.isEmpty { return Board(text: text) }
            }
            for p in providers {
                if let image = await Images.load(p) { return Board(image: image) }
            }
            return Board()
        }
    }

    enum SyncResult: Equatable {
        /// Sent to the computers connected, by name (none known: empty).
        case sent(to: [String])
        /// Fetched into the clipboard: from the computer that copied it, and
        /// the start of a text.
        case fetched(from: String?, preview: String?)
        /// The button sent what the phone held and took the group's copy
        /// (D-128): from the device that copied it, and the start of a text.
        case swapped(from: String?, preview: String?)
        case nothingNew
        /// Files a computer copied, saved in the app's folder in Files, or
        /// one image or video in Photos.
        case savedFiles(photos: Bool)

        /// The same result without the start of the text, for an answer
        /// that may show on a locked phone.
        var withoutPreview: SyncResult {
            if case .fetched(let from, _) = self { return .fetched(from: from, preview: nil) }
            if case .swapped(let from, _) = self { return .swapped(from: from, preview: nil) }
            return self
        }
    }

    @Published private(set) var phase: Phase
    @Published private(set) var computers: [Computer] = []
    @Published private(set) var devices: [Computer] = [] {
        didSet {
            // A change the card shows now waits no more.
            loadTiles()
            SyncSwitch.publish(group.hasGroup ? syncOff == nil : nil)
            PushSetup.shared.group(tag: group.groupTag, me: devices.first(where: \.isSelf)?.id, devices: devices.map(\.id),
                                   root: devices.first(where: \.isRoot)?.id)
        }
    }
    /// The devices and collections, this phone among them, in the user's
    /// order as the member keeps it (docs/apps.md, "What the member
    /// shows"), and whether the user changed it.
    @Published private(set) var arranged: [Arranged] = []
    @Published private(set) var customOrder = false
    /// Why this phone does not sync, as the member's view says, the reason
    /// that stops the most first; Home shows its diagnostics button while
    /// one stops or warns (docs/apps.md, "Why it does not sync").
    @Published private(set) var warnings: [WhyReason] = []
    /// One line about the last action, in plain words.
    @Published var message: String? {
        didSet { messageIn = nil }
    }

    /// How things stood at the first refresh after the message came, which
    /// already shows what its action changed (a new hub stays a hub): once
    /// they stand otherwise, as when the hub that refused is a hub no more,
    /// refresh takes the message off the screen.
    private var messageIn: String?

    /// What a message may depend on: sync over the internet here and which
    /// devices are hubs.
    private var situation: String {
        let a = away.map { "\($0.on)|\($0.status)|\($0.hub ?? "")|\($0.hubs)" } ?? ""
        return a + "|" + devices.filter(\.hub).map(\.id).joined(separator: ",")
    }
    /// The devices an action waits for, as the app's state says: their card
    /// says "Waiting for … to confirm" and sends nothing again meanwhile
    /// (docs/apps.md, "Waiting for a device"); the engine refuses a second
    /// action too.
    @Published private(set) var waiting: Set<String> = []

    /// Whether a device's card waits.
    func isWaiting(_ d: Computer) -> Bool { waiting.contains(d.id) }

    /// An action that waits for a device, as the app's state says it.
    struct Waiting: Equatable {
        let id: String
        /// It has a reverse this phone may send (DC15).
        let canCancel: Bool
        /// The person cancelled it; the engine sends the reverse (DC20).
        let cancelling: Bool
    }
    @Published private(set) var waitingFor: [String: Waiting] = [:]

    /// Cancels the action that waits for d (DC20): the waiting ends at
    /// once and the card says Cancelling… until the earlier state holds.
    func cancelWaiting(_ d: Computer) async {
        guard let w = waitingFor[d.id], w.canCancel, !w.cancelling else { return }
        do { try await group.cancelIntent(w.id) } catch { message = Self.describe(error) }
        await refresh()
    }
    /// The bug report to ask about in release mode ("Oops, something
    /// broke"); in debug mode a break shows whole in `message` instead.
    @Published private(set) var bug: BugReports.Offer?
    @Published private(set) var busy = false
    /// A remote invitation the user scanned, opened or pasted, which waits
    /// to be accepted or declined (docs/apps.md, Start).
    struct PendingInvite: Equatable, Identifiable {
        let text: String
        var id: String { text }
    }
    @Published var pendingInvite: PendingInvite?
    /// The invitation the join screen joins by, once accepted.
    @Published private(set) var joiningInvite: PendingInvite?
    /// The fingerprint this phone shows while it joins by an invitation.
    @Published private(set) var inviteFingerprint: String?
    @Published private(set) var isAdmin = true
    /// Whether this phone holds the group's root, which ends conflicts.
    @Published private(set) var isRoot = false
    /// The group's key level on the root phone; nil elsewhere.
    @Published private(set) var keyLevel: String?
    /// The member's notices about the group, newest first.
    @Published private(set) var notices: [Notice] = []
    /// A change of the group's root the person has not seen yet.
    @Published private(set) var rootChanged: RootChange?

    /// A change of the group's root, as the notice on every device shows
    /// it: the old and the new root's names, and the change's step.
    struct RootChange: Equatable, Sendable {
        var from: String
        var to: String
        var seq: UInt64
    }
    /// The saved group was made before 0.6 (D-126): the app shows that a
    /// new group is needed and offers Leave.
    @Published private(set) var before06 = false
    /// The group removed this phone. The app then leaves the group by
    /// itself (D-141): it deletes the group's keys and files and goes back
    /// to Start, ready to join again. The card on Home offers Leave only
    /// when that failed.
    @Published private(set) var removed = false
    /// How many refreshes in a row saw this phone removed: one is not enough
    /// to delete its keys, as a list read in the middle of a change could
    /// lack it for a moment.
    private var removedSeen = 0
    /// A leave of a removed phone is under way.
    private var leavingRemoved = false

    /// Sync over the internet as Settings shows it: nil without a group.
    struct Away: Equatable {
        var on: Bool
        var status: AwayFromHome.Status
        /// The last failure while it is still trying, in words.
        var error: String?
        /// The hub the phone reaches now, by device ID; nil while it reaches none.
        var hub: String?
        /// The group's hubs whose offers the phone keeps, highest first.
        var hubs: [String] = []
    }

    /// Where a device stands among the group's hubs, as the device list and
    /// its page show it.
    enum HubMark: Equatable {
        /// One of the group's hubs.
        case hub
        /// The hub this phone reaches now.
        case inUse
    }

    /// Whether d is one of the group's hubs, as this phone knows: a hub
    /// whose offer it keeps; nil otherwise.
    func hubMark(_ d: Computer) -> HubMark? {
        guard let a = away, a.on else { return nil }
        if a.hub == d.id, a.status == .connected || a.status == .atHome { return .inUse }
        return a.hubs.contains(d.id) ? .hub : nil
    }

    @Published private(set) var away: Away?
    /// What turning it on or off said, when it failed.
    @Published private(set) var awayNote: String?

    /// The phone at a blind relay as Settings shows it (docs/design.md,
    /// "Blind relay"): where it stands, why the relay does not take it, the
    /// relay, and the group's devices there and the connections through it.
    struct BlindRelay: Equatable {
        var status: RelayOnPhone.Status
        var error: String?
        var relay: HubState.Forwarder?
        var online = 0
        var through = 0
        /// The project's own relay at cbb.tools, which Settings names.
        var project = false
        /// Whether this phone sets the relay: on a group of 0.6 only the
        /// root does, for the whole group.
        var editable = true
        /// On the root phone of a group of 0.6: the group's server
        /// credentials expired, so the relay and the hubs' forwarders take
        /// nobody until the root key renews them.
        var periodOverdue = false
    }

    @Published private(set) var blindRelay: BlindRelay?
    /// What the last change to the relay said, when it failed.
    @Published private(set) var relayNote: String?
    /// The relay's last error, logged once.
    private var relayError: String?

    /// An open remote invitation: its text, when it expires, and how to
    /// cancel it.
    struct Invitation {
        var text: String
        var expires: Date
        var cancel: () -> Void
    }

    /// A remote invitation as Settings shows it: when it expires, the file
    /// to share, and the device waiting for the user's answer.
    struct Invite {
        /// The invitation's text, for its QR code.
        var text: String
        var expires: Date
        var file: URL
        var request: Asking?
    }

    @Published private(set) var invite: Invite?
    /// How the last invitation ended, or why it did not open.
    @Published private(set) var inviteNote: String?
    private var invitation: Invitation?
    private var answer: CheckedContinuation<Bool, Never>?
    /// How long an invitation from the phone is valid: an hour, as cbb
    /// invite's default.
    static let inviteLifetime = 3600

    let group: GroupController
    private let defaults: UserDefaults
    /// The running app's model notifies of the group's events and tells the
    /// watch; the tests' and previews' do neither.
    private let notifies: Bool
    static let preparedKey = "prepared"

    /// nil means PendingGroup, made here because a default argument is
    /// evaluated outside the main actor.
    init(group: GroupController? = nil, defaults: UserDefaults = .standard, notifies: Bool = false) {
        let group = group ?? PendingGroup()
        self.group = group
        self.defaults = defaults
        self.notifies = notifies
        phase = group.hasGroup ? .home : .start
        computers = group.computers
        devices = group.devices
        isAdmin = group.isAdmin
        loadTiles()
        // Each revision of the app's state reaches the screens; nothing asks
        // on a timer (docs/api.md, "The app's state").
        group.observe { [weak self] in Task { await self?.pull() } }
        if let live = group as? LiveGroup {
            live.onPanic = { [weak self] details in self?.broke(kind: "panic", name: "panic", details: details) }
            live.onReceived = { [weak self] r in self?.received = r }
            // Reports that waited for the network go now, and one that
            // waits for the person's answer is asked about.
            let bugs = self.bugs
            Task.detached {
                _ = try? bugs.send()
                let waiting = try? bugs.waiting()
                await MainActor.run { if waiting?.action == "ask", !Self.showsErrorDetails { self.bug = waiting } }
            }
        }
    }

    // MARK: Bug reports

    /// The bug reports, kept by the engine and posted with URLSession.
    nonisolated let bugs = BugReports(post: AppModel.postBug)

    /// Something broke: in debug mode `message` shows it whole; in release
    /// mode the core's report is offered (asked, sent by itself when the
    /// user allowed always, or not made again).
    /// `model` and `build` name another device's break, the watch's.
    func broke(kind: String, name: String, details: String, model: String? = nil, build: String? = nil) {
        log.error("\(kind, privacy: .public): \(details, privacy: .public)")
        let summary = String(localized: "Something in CBB broke. It started again.", bundle: .app)
        var i = BugReports.Input(kind: kind, name: name, message: "Something in CBB broke, and it started again.", details: details)
        i.build = build ?? Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        i.model = model ?? Self.machine
        #if arch(arm64)
        i.arch = "arm64"
        #else
        i.arch = "x86_64"
        #endif
        i.names = devices.map(\.name)
        let bugs = self.bugs
        Task.detached {
            let offer = try? bugs.file(i)
            await MainActor.run {
                if Self.showsErrorDetails {
                    self.message = summary + "\n\n" + details
                    return
                }
                switch offer?.action {
                case "ask": self.bug = offer
                // Allowed always: the engine queued it.
                case "send": Task.detached { _ = try? bugs.send() }
                default: self.message = summary
                }
            }
        }
    }

    /// The user allowed the report on screen, and maybe always; it goes in
    /// the background.
    func allowBug(always: Bool) {
        guard bug != nil else { return }
        bug = nil
        let bugs = self.bugs
        Task.detached {
            try? bugs.answer(allow: true, always: always)
            _ = try? bugs.send()
        }
    }

    /// The user cancelled the report: nothing goes.
    func cancelBug() {
        guard bug != nil else { return }
        bug = nil
        let bugs = self.bugs
        Task.detached { try? bugs.answer(allow: false) }
    }

    /// The device's model identifier, as iPhone17,1.
    nonisolated static var machine: String {
        var u = utsname()
        uname(&u)
        return withUnsafeBytes(of: &u.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
    }

    /// Posts a report's body and waits for the server's answer; throws when
    /// it did not go.
    nonisolated static func postBug(_ url: String, _ body: Data) throws -> Data {
        guard let u = URL(string: url) else { throw URLError(.badURL) }
        var r = URLRequest(url: u, timeoutInterval: 20)
        r.httpMethod = "POST"
        r.setValue("application/json", forHTTPHeaderField: "Content-Type")
        r.httpBody = body
        let done = DispatchSemaphore(value: 0)
        nonisolated(unsafe) var result: Result<Data, Error> = .failure(URLError(.timedOut))
        URLSession.shared.dataTask(with: r) { data, response, error in
            if let error {
                result = .failure(error)
            } else if (response as? HTTPURLResponse)?.statusCode != 200 {
                result = .failure(URLError(.badServerResponse))
            } else {
                result = .success(data ?? Data())
            }
            done.signal()
        }.resume()
        done.wait()
        return try result.get()
    }

    /// At the first launch: makes this phone's own key, once.
    func prepare() {
        guard phase == .start, !defaults.bool(forKey: Self.preparedKey) else { return }
        do {
            try group.prepare()
            defaults.set(true, forKey: Self.preparedKey)
        } catch {
            message = Self.describe(error)
        }
    }

    /// Opens the screen that joins a group, always as a member.
    func startJoining() {
        message = nil
        joiningInvite = nil
        phase = .joining
    }

    /// Reads a remote invitation the user scanned, opened or pasted, for
    /// the screen that accepts or declines it; false with a message when it
    /// is none or the phone is in a group already. Any device joins by an
    /// invitation. It carries no expiry: the hub refuses one whose time is over.
    func readInvitation(_ text: String) -> Bool {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard phase == .start else {
            message = String(localized: "This phone is in a group already. Leave it first to join another.", bundle: .app)
            return false
        }
        do {
            try group.readInvite(text)
            message = nil
            pendingInvite = PendingInvite(text: text)
            return true
        } catch let f as Engine.Failure where f.code == "join/not_invite" {
            let summary = String(localized: "This is not a CBB invitation.", bundle: .app)
            message = Self.showsErrorDetails ? summary + "\n\n" + f.message : summary
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// The user declined the invitation: nothing is sent.
    func declineInvitation() { pendingInvite = nil }

    /// The user accepted the invitation: the join screen joins by it.
    func acceptInvitation() {
        guard let p = pendingInvite else { return }
        pendingInvite = nil
        message = nil
        joiningInvite = p
        phase = .joining
    }

    /// Joins by the accepted invitation: shows the fingerprint for the
    /// inviting admin to compare, then goes Home once admitted. The join
    /// screen runs it as its task, so leaving the screen cancels it.
    func joinByInvite() async {
        guard let p = joiningInvite else { return }
        do {
            try await group.joinByInvite(p.text) { [weak self] fp in self?.inviteFingerprint = fp }
            computers = group.computers
            devices = group.devices
            isAdmin = group.isAdmin
            joiningInvite = nil
            phase = .home
            message = String(localized: "This phone is in the group. Over the internet it syncs through the group's hub.", bundle: .app)
        } catch is CancellationError {
        } catch {
            message = Self.describe(error)
        }
        inviteFingerprint = nil
    }

    /// Leaves the join screen without joining.
    // MARK: Pairing on 0.6: the window and the joiner

    /// The recovery sheet of the group of 0.6 this phone just made, shown
    /// once until the person says it is kept.
    @Published var newSheet: RecoverySheet?
    /// The group was just made here: "+" is highlighted until its first
    /// press or until the app closes, and never again (CR6).
    @Published var highlightAdd = false
    /// The open window's QR code and its six digits, while "Add a device"
    /// shows them.
    @Published private(set) var windowQr: String?
    @Published private(set) var windowDigits: String?

    private func endPairing() {
        windowQr = nil
        windowDigits = nil
    }

    /// "Add a device" on 0.6: makes the group first on a phone without one
    /// (its recovery sheet shows over the window), then opens the window
    /// until a device joins. The screen runs it as its task, so leaving it
    /// closes the window. Returns whether a device joined.
    ///
    /// A group made here takes the phone Home only once the window ends:
    /// Start shows this window, and leaving Start while it is open would
    /// close it the moment it opened.
    func addByWindow(joiner: String = "") async -> Bool {
        message = nil
        var made = false
        defer {
            endPairing()
            if made && phase == .start { phase = .home }
        }
        do {
            if !group.hasGroup {
                busy = true
                defer { busy = false }
                newSheet = try await group.newGroup()
                made = true
                await refresh()
                isAdmin = group.isAdmin
            }
            let name = try await group.openWindow(joiner: joiner) { [weak self] qr, digits in
                self?.windowQr = qr
                self?.windowDigits = digits
            }
            log.info("\(name, privacy: .public) joined through this phone's window")
            await refresh()
            message = String(localized: "The device joined the group.", bundle: .app)
            return true
        } catch is CancellationError {
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Joins a group of 0.6 by a window's scanned or pasted QR code, or by
    /// the six digits the person typed from the window's screen (the window
    /// is then found on the local network), then goes Home. The join screen
    /// runs it, so leaving it cancels it.
    func joinByWindow(_ text: String) async -> Bool {
        let qr = text.trimmingCharacters(in: .whitespacesAndNewlines)
        let digits = qr.filter { !$0.isWhitespace }
        let typed = digits.count == 6 && digits.allSatisfy { $0.isASCII && $0.isNumber }
        guard typed || qr.hasPrefix(Self.windowQR) else {
            message = String(localized: "This is neither a pairing window's QR code nor its six digits. On a phone of the group, tap + to show them.", bundle: .app)
            return false
        }
        message = nil
        busy = true
        defer {
            busy = false
            endPairing()
        }
        do {
            try await group.joinByWindow(typed ? "" : qr, digits: typed ? digits : "")
            await refresh()
            // A member: the root makes it an admin later.
            isAdmin = group.isAdmin
            phase = .home
            return true
        } catch is CancellationError {
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// This phone's own code while the join screen shows it (D-154).
    @Published private(set) var ownCode: String?

    /// Joins a group of 0.6 by this phone's own code, which a phone of the
    /// group scans on its Add a device screen; then goes Home. The join
    /// screen runs it, so leaving it, or a join by a window's code, cancels
    /// it.
    func joinByOwnCode() async -> Bool {
        // A message stays: the join by a window's code that failed before
        // the code shows again said it.
        defer { ownCode = nil }
        do {
            try await group.joinByOwnCode { [weak self] code in self?.ownCode = code }
            await refresh()
            isAdmin = group.isAdmin
            phase = .home
            return true
        } catch is CancellationError {
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Restores the group with its recovery key (D-158), in no group: this
    /// phone becomes the main device, every device stays, and the app goes
    /// Home; false, with the message set, when it did not.
    func restoreGroup(_ recovery: RecoveryInput) async -> Bool {
        guard phase == .start, !busy else { return false }
        message = nil
        busy = true
        defer { busy = false }
        do {
            try await group.restoreGroup(recovery)
            await refresh()
            isAdmin = group.isAdmin
            phase = .home
            message = String(localized: "The group is restored: this phone is its main device, and every device stays. Remove a lost one from Home.", bundle: .app)
            return true
        } catch is CancellationError {
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// A joining device's code a link opened (open), for Add a device to
    /// ask about, and a pairing window's link, for the join screen to dial.
    @Published var linkedJoiner: String?
    @Published var linkedWindow: String?

    /// A cbb:// link the system opened in the app (docs/apps.md, "Links"):
    /// an invitation goes to the screen that accepts it, a pairing window's
    /// link to the join screen, a joining device's code to Add a device.
    func open(_ url: URL) {
        let text = url.absoluteString.trimmingCharacters(in: .whitespacesAndNewlines)
        let lower = text.lowercased()
        if lower.hasPrefix("cbb://join#") {
            _ = readInvitation(text)
        } else if lower.hasPrefix(Self.windowQR) {
            guard phase == .start else {
                message = String(localized: "This phone is in a group already. Leave it first to join another.", bundle: .app)
                return
            }
            linkedWindow = text
        } else if Self.joinerName(text) != nil {
            guard !group.hasGroup || isAdmin else {
                message = String(localized: "Only an admin of the group adds devices.", bundle: .app)
                return
            }
            linkedJoiner = text
        }
    }

    /// The name in a joining device's code (cbb://joiner?…, D-154), for
    /// "Add <name>?"; nil when text is no such code.
    nonisolated static func joinerName(_ text: String) -> String? {
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard t.lowercased().hasPrefix(joinerCode), let items = URLComponents(string: t)?.queryItems else { return nil }
        guard items.contains(where: { $0.name == "s" }), items.contains(where: { $0.name == "fp" }) else { return nil }
        return items.first { $0.name == "n" }?.value ?? ""
    }

    /// How a joining device's own code starts (docs/protocol.md, section
    /// 7, "A joining device's code").
    nonisolated static let joinerCode = "cbb://joiner?"

    /// How the QR code of a pairing window of 0.6 starts (docs/protocol.md,
    /// section 7, "The window's QR code").
    static let windowQR = "cbb://pair?"

    func cancelJoin() {
        joiningInvite = nil
        inviteFingerprint = nil
        message = nil
        phase = .start
    }

    /// The one big button: the paste button hands over board; a button
    /// that is not one lets the app read the clipboard when it sends.
    /// secret sends a text as a secret (Send as a secret).
    @discardableResult
    func sync(board: Board? = nil, preview: Bool = true, secret: Bool = false) async -> Bool {
        busy = true
        defer { busy = false }
        var ok = false
        do {
            let result = try await group.sync(board: board, secret: secret)
            message = Self.said(preview ? result : result.withoutPreview)
            if let message { Island.flash(message) }
            feel(result == .nothingNew ? .warning : .success)
            ok = true
        } catch {
            message = Self.describe(error)
            feel(.error)
        }
        computers = group.computers
        return ok
    }

    /// What the button says it did: where a text went or came from, and
    /// that it is ready to paste.
    nonisolated static func said(_ result: SyncResult) -> String {
        switch result {
        case .sent(let to) where !to.isEmpty:
            let names = to.formatted(.list(type: .and))
            return String(localized: "Sent to \(names).", bundle: .app)
        case .sent:
            return String(localized: "Sent to the computers.", bundle: .app)
        case .fetched(let from?, let preview?):
            return String(localized: "Ready to paste: “\(preview)” from \(from).", bundle: .app)
        case .fetched(let from?, nil):
            return String(localized: "Ready to paste, from \(from).", bundle: .app)
        case .fetched:
            return String(localized: "Ready to paste.", bundle: .app)
        case .swapped:
            return String(localized: "Sent.", bundle: .app)
        case .nothingNew:
            return String(localized: "Nothing new to send or fetch.", bundle: .app)
        case .savedFiles(photos: true):
            return String(localized: "Saved in Photos.", bundle: .app)
        case .savedFiles:
            return String(localized: "Saved in Files, On My iPhone, CBB.", bundle: .app)
        }
    }

    /// A tap in the hand when the button is done, while the app is in front:
    /// iOS plays none for an app in the background, as for Back Tap.
    private func feel(_ kind: UINotificationFeedbackGenerator.FeedbackType) {
        guard UIApplication.shared.applicationState == .active else { return }
        UINotificationFeedbackGenerator().notificationOccurred(kind)
    }

    /// Whether the app reads the clipboard by itself as it comes to the
    /// front: the user chose so on the paste note (PasteNote), "allow", or
    /// not, "later"; nil before the note was shown.
    static let pasteChoiceKey = "PasteChoice"
    var readsClipboard: Bool { UserDefaults.standard.string(forKey: Self.pasteChoiceKey) == "allow" }

    /// iOS refused the app the clipboard, or the user chose not to let the
    /// app read it: Home offers the system's paste button instead.
    @Published private(set) var pasteRefused = false

    /// The app's opening (D-128), while sync is on: a copy made since the
    /// app last saw the clipboard goes out, when the user let the app read
    /// it; otherwise the group's copy comes in. It never swaps, and says
    /// only what it did.
    func opened() async {
        guard group.hasGroup else {
            secretPending = false
            return
        }
        // The long press on the icon chose Send as a secret: the button's
        // sync, its text as a secret, instead of the opening's.
        if secretPending {
            secretPending = false
            await sync(secret: true)
            return
        }
        guard syncOff == nil else { return }
        if !readsClipboard {
            pasteRefused = UserDefaults.standard.string(forKey: Self.pasteChoiceKey) != nil
        }
        do {
            if let result = try await group.opened(mayRead: readsClipboard) {
                if readsClipboard { pasteRefused = false }
                if result != .nothingNew {
                    message = Self.said(result)
                    if let message { Island.flash(message) }
                }
            }
        } catch is LiveGroup.ClipboardUnreadable {
            pasteRefused = true
        } catch {
            // No device connected yet, or the like: the next opening tries again.
        }
        computers = group.computers
    }

    /// Send as a secret, from the long press on the app's icon
    /// (QuickActions): the next opening syncs as the button does and sends
    /// the clipboard's text as a secret, which leaves no trace in the
    /// computers' clipboard history.
    var secretPending = false

    /// The last copy that came from another device (D-128): from which
    /// device, its text, empty for a secret, which Home does not show, and
    /// when its lifetime runs out (D-129), after which Home hides it.
    struct Received: Equatable, Sendable {
        var id: String
        var from: String
        var text: String
        var until: Date
    }

    /// The last received copy, which Home shows with Copy.
    @Published var received: Received?

    /// Takes the last received line away when its lifetime ran out.
    func receivedExpired(_ id: String) {
        if received?.id == id { received = nil }
    }

    /// Copy on Home's last received line.
    func copyReceived() async {
        guard let r = received else { return }
        received = nil
        do {
            if let result = try await group.copyReceived(r.id) {
                message = Self.said(result)
            }
        } catch {
            message = Self.describe(error)
        }
    }

    /// Asks iOS for the clipboard once, so that Settings, CBB lists "Paste
    /// from Other Apps", then opens Settings there.
    func askForClipboard() async {
        UserDefaults.standard.set("allow", forKey: Self.pasteChoiceKey)
        _ = await Task.detached { UIPasteboard.general.hasStrings ? UIPasteboard.general.string : nil }.value
        if let url = URL(string: UIApplication.openSettingsURLString) {
            await UIApplication.shared.open(url)
        }
    }

    /// The user chose not to let the app read the clipboard for now.
    func declineClipboard() {
        UserDefaults.standard.set("later", forKey: Self.pasteChoiceKey)
        pasteRefused = true
    }

    /// The gesture (Back Tap, the Action button, Siri, the Shortcuts app):
    /// the phone's clipboard and the group's copy change places at once,
    /// without waiting for the network, and the answer is only "Done.".
    /// What goes to the other devices goes behind the scenes: iOS gives the
    /// app about half a minute in the background (`deliverInBackground`),
    /// and what it does not get through by then goes at the next wake.
    func syncFromShortcut(text: String? = nil, progress: Progress? = nil) async -> String {
        defer { progress?.completedUnitCount = progress?.totalUnitCount ?? 0 }
        guard group.hasGroup else {
            await sync(board: text.map { Board(text: $0) }, preview: false)
            return message ?? ""
        }
        progress?.localizedDescription = String(localized: "Syncing…", bundle: .app)
        let ok = await sync(board: text.map { Board(text: $0) }, preview: false)
        deliverInBackground()
        // Siri and the Shortcuts app may speak or show the answer on the
        // lock screen: it names nothing of the copy.
        return ok ? String(localized: "Done.", bundle: .app) : (message ?? "")
    }

    /// Keeps the app running in the background for as long as iOS allows
    /// (about 30 seconds), so that the member reaches a computer and hands
    /// it the copy; it ends once a computer was connected for a moment, or
    /// when iOS calls time.
    func deliverInBackground(wait: Duration = .seconds(25), grace: Duration = .seconds(3)) {
        let clock = ContinuousClock()
        let start = clock.now
        let task = BackgroundTime(name: "deliver")
        Task { @MainActor in
            let connected = await group.waitConnected(timeoutMS: Self.milliseconds(wait))
            if connected { try? await Task.sleep(for: grace) }
            await refresh()
            log.info("gesture delivery: \(connected ? "connected" : "not connected", privacy: .public) after \(Self.milliseconds(clock.now - start)) ms")
            task.end()
        }
    }

    /// Hears of the group's events while iOS runs the app in the
    /// background for a moment (BackgroundRefresh): it waits up to wait for
    /// a computer to connect, then gives the records a moment to arrive.
    /// The clipboard stays as it is: iOS lets only the app in front read it.
    func refreshInBackground(wait: Duration = .seconds(20), records: Duration = .seconds(3)) async {
        group.backgroundPass(true)
        defer { group.backgroundPass(false) }
        guard group.hasGroup else { return }
        let connected = await group.waitConnected(timeoutMS: Self.milliseconds(wait))
        await refresh()
        guard connected else { return }
        try? await Task.sleep(for: records)
        await refresh()
    }

    /// A duration in whole milliseconds, as the engine takes a time limit.
    nonisolated static func milliseconds(_ d: Duration) -> UInt32 {
        let (s, atto) = d.components
        return UInt32(clamping: max(0, s) * 1000 + atto / 1_000_000_000_000_000)
    }

    /// Updates which computers are online.
    /// Why the phone does not sync (docs/apps.md, "Why it does not sync").
    func why() async -> [WhyReason] { await group.why() }

    func refresh() async {
        await group.refresh()
        await pull()
    }

    /// Takes what the group holds now into what the screens read. A value
    /// that did not change is not set again: setting it would draw again
    /// every view it feeds (the device list is built anew from the
    /// devices), and the screen would change under a person reading it,
    /// or a test reading its elements.
    private func pull() async {
        keep(\.waiting, group.pendingIDs)
        keep(\.waitingFor, group.pendingActions)
        keep(\.computers, group.computers)
        keep(\.devices, group.devices)
        // The role, as the group's last state says it: at the start the
        // engine may not have told it yet, and a role changes later too.
        keep(\.isAdmin, group.isAdmin)
        keep(\.isRoot, group.isRoot)
        keep(\.before06, group.before06)
        keep(\.removed, group.removed)
        leaveIfRemoved()
        keep(\.notices, group.notices)
        keep(\.rootChanged, group.rootChanged)
        keep(\.keyLevel, group.keyLevel)
        let ttl = group.ttlMS
        keep(\.ttlMS, ttl.0)
        keep(\.secretTtlMS, ttl.1)
        await refreshAway()
        await refreshRelay()
        if message != nil {
            if let then = messageIn {
                if then != situation { message = nil }
            } else {
                messageIn = situation
            }
        }
        if notifies {
            Notifier.shared.observe(devices)
            Notifier.shared.clearCopies(lifetimeMS: ttl.0)
            WatchLink.shared.update(self)
        }
    }

    /// Sets the model's value at key to value only when it differs, so
    /// that nothing that watches it is told of a change that is none.
    private func keep<T: Equatable>(_ key: ReferenceWritableKeyPath<AppModel, T>, _ value: T) {
        if self[keyPath: key] != value { self[keyPath: key] = value }
    }

    private func refreshAway() async {
        guard let a = await group.awayStatus() else {
            keep(\.away, nil)
            Island.end(.away)
            return
        }
        // Through the tunnel, the island says so for as long as it lasts.
        if a.on, a.status == .connected {
            Island.show(.away, String(localized: "Over the internet, through your hub", bundle: .app))
        } else {
            Island.end(.away)
        }
        // The last failure only while it is still trying; once connected or
        // on the local network it is old news. The member logs each failure itself.
        let failing = a.status == .connecting ? a.error : nil
        if notifies { Notifier.shared.away(trying: a.on && failing != nil) }
        keep(\.away, Away(on: a.on, status: a.status, error: failing.map {
            Self.describe($0, summary: String(localized: "The hub does not answer through the tunnel.", bundle: .app), log: false)
        }, hub: a.hub, hubs: a.hubs))
    }

    private func refreshRelay() async {
        let r = await group.relayStatus()
        if r?.error != relayError {
            relayError = r?.error
            if let e = relayError { log.error("the relay: \(e, privacy: .public)") }
        }
        keep(\.blindRelay, r)
    }

    /// Meets the group at the blind relay at address with the key pin, as
    /// cbb relay prints them, after the user read what it learns; both
    /// empty leave it.
    func setRelay(address: String, pin: String) async {
        do {
            try await group.setRelay(address: address, pin: pin)
            relayNote = nil
        } catch RelayOnPhone.Failure.badRelay {
            relayNote = Self.describe(RelayOnPhone.Failure.badRelay, summary: String(
                localized: "Give the relay's address with its port and its key, as cbb relay prints them, or leave both empty.",
                bundle: .app))
        } catch {
            relayNote = Self.describe(error)
        }
        await refreshRelay()
    }

    /// Opens a remote invitation for a device far away (docs/protocol.md,
    /// section 12), valid for an hour: Settings shares its file, and asks
    /// the user about the device that uses it.
    func openInvite() async {
        guard invite == nil else { return }
        do {
            let inv = try await group.invite(lifetime: Self.inviteLifetime, ask: { [weak self] req in
                await self?.ask(req) ?? false
            }, ended: { [weak self] r in self?.inviteEnded(r) })
            let file = try Self.inviteFile(inv.text)
            (invitation, invite, inviteNote) = (inv, Invite(text: inv.text, expires: inv.expires, file: file), nil)
        } catch {
            inviteNote = Self.describe(error)
        }
    }

    /// The invitation as a file of one line, cbb.cbbinvite, as
    /// cbb pair -invite reads it; it goes when the invitation ends.
    private static func inviteFile(_ text: String) throws -> URL {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("invites", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("cbb.cbbinvite")
        try Data((text + "\n").utf8).write(to: url, options: [.atomic, .completeFileProtection])
        return url
    }

    /// Asks the user about a device that used the invitation, for up to 5
    /// minutes (docs/protocol.md, section 12).
    private func ask(_ req: Asking) async -> Bool {
        answer?.resume(returning: false)
        invite?.request = req
        let timeout = Task { [weak self] in
            try? await Task.sleep(for: .seconds(300))
            if !Task.isCancelled { self?.answer(false) }
        }
        defer { timeout.cancel() }
        let yes = await withCheckedContinuation { answer = $0 }
        invite?.request = nil
        return yes
    }

    /// The user's answer about the device that used the invitation.
    func answer(_ yes: Bool) {
        answer?.resume(returning: yes)
        answer = nil
    }

    /// Cancels the open invitation.
    func cancelInvite() { invitation?.cancel() }

    private func inviteEnded(_ r: Result<String, Error>) {
        if let f = invite?.file { try? FileManager.default.removeItem(at: f) }
        answer(false)
        (invite, invitation) = (nil, nil)
        switch r {
        case .success:
            inviteNote = String(localized: "The device joined the group; it appears in the list once it connects.", bundle: .app)
            Task { await refresh() }
        case .failure(let e):
            inviteNote = Self.describe(e)
        }
    }

    /// Turns sync over the internet on or off; the hub's answer comes on the
    /// next connection on the local network.
    func setAway(_ on: Bool) async {
        do {
            try await group.setAwayFromHome(on)
            awayNote = nil
        } catch {
            awayNote = Self.describe(error)
        }
        await refreshAway()
    }

    /// Removes a device from the group.
    func remove(_ id: String) async {
        do {
            try await group.remove(id)
            message = String(localized: "Removed. The other devices refuse it from now on.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        computers = group.computers
        devices = group.devices
        isAdmin = group.isAdmin
    }

    /// Leaves the group once two refreshes in a row saw this phone removed
    /// (D-141): the group's devices refuse it, so its keys are of no more
    /// use, and the phone is ready to join a group again.
    private func leaveIfRemoved() {
        removedSeen = removed ? removedSeen + 1 : 0
        guard removedSeen >= 2, !leavingRemoved, !busy else { return }
        leavingRemoved = true
        Task {
            defer { leavingRemoved = false }
            log.notice("this phone was removed from its group: it leaves the group")
            if await leave() {
                message = String(localized: "This phone was removed from the group. It can join a group again.", bundle: .app)
            }
        }
    }

    /// What the main device says once it left by removing every other
    /// device: those that were not connected keep the group.
    static func leftRemoving(_ missed: [String]) -> String {
        if missed.isEmpty {
            return String(localized: "Left the group. Every other device was removed.", bundle: .app)
        }
        let names = missed.formatted(.list(type: .and))
        return String(localized: "Left the group. These devices were not connected and keep the group until each one leaves it: \(names).", bundle: .app)
    }

    /// The other devices that the main device's leave removes first, which
    /// the engine named when it refused a leave without removingAll; empty
    /// otherwise. LeaveButton asks about them.
    @Published var leaveRemoves: [String] = []

    /// What runs while a change of the whole screen runs, as "Leaving the
    /// group…": RootView shows it over everything instead of the old
    /// screen; nil otherwise.
    @Published private(set) var covering: String?

    /// Whether the person entered the app since it last came to the front;
    /// until then no screen shows (docs/scenario.md, "Entering the app").
    /// A phone with no passcode set has nothing to ask with, and enters
    /// at once.
    @Published private(set) var entered = false
    private var entering = false

    /// Whether the phone has anything to ask the entry with (a passcode,
    /// and with it a face or a finger): without, it enters at once and no
    /// cover shows meanwhile.
    var asksAtEntry: Bool {
        #if DEBUG
        // The UI tests have no one to pass the entry (docs/testing.md).
        if ProcessInfo.processInfo.arguments.contains("-noEntry") { return false }
        #endif
        return LAContext().canEvaluatePolicy(.deviceOwnerAuthentication, error: nil)
    }

    /// Asks for the entry; once passed, the opening's sync runs.
    func enter() async {
        guard !entered, !entering else { return }
        entering = true
        defer { entering = false }
        guard asksAtEntry else {
            entered = true
            await opened()
            return
        }
        if await group.enter() {
            entered = true
            await opened()
        }
    }

    /// The app went to the background: the next opening asks again.
    func leftForBackground() {
        entered = false
    }

    /// Takes this phone out of its group (D-83) and goes back to the Start
    /// screen, with a new key of its own for the next group. True when it
    /// left. The main device of a group with other devices leaves only
    /// removingAll, after the person saw them (leaveRemoves); it then says
    /// which of them were not connected.
    func leave(removingAll: Bool = false) async -> Bool {
        busy = true
        covering = String(localized: "Leaving the group…", bundle: .app)
        defer {
            busy = false
            covering = nil
        }
        leaveRemoves = []
        // Push off in this group while the phone still reaches its members.
        PushSetup.shared.leaving()
        let missed: [String]
        do {
            missed = try await group.leave(removingAll: removingAll)
        } catch let LiveGroup.Failure.rootLeaves(others) where !removingAll {
            leaveRemoves = others
            message = Self.describe(LiveGroup.Failure.rootLeaves(others))
            PushSetup.shared.stayed()
            return false
        } catch {
            message = Self.describe(error)
            PushSetup.shared.stayed()
            return false
        }
        PushSetup.shared.left()
        if notifies { Notifier.shared.forget() }
        do {
            try group.prepare()
        } catch {
            log.error("no new key after leaving: \(String(reflecting: error), privacy: .public)")
        }
        phase = .start
        message = removingAll ? Self.leftRemoving(missed) : nil
        await refresh()
        isAdmin = group.isAdmin
        removed = false
        removedSeen = 0
        if notifies { WatchLink.shared.update(self) }
        return true
    }

    /// Gives a device another name.
    func rename(_ id: String, to name: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.rename(id, to: name)
            message = String(localized: "Renamed. The other devices show the new name as soon as they hear of it.", bundle: .app)
        } catch let f as Engine.Failure where f.code == "api/args" {
            message = String(localized: "A name has 1 to 64 characters.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        computers = group.computers
        devices = group.devices
    }

    /// Hides a notice until something about it changes.
    func dismiss(notice: Notice) async {
        do {
            try await group.dismissNotice(notice.id)
        } catch {
            message = Self.describe(error)
        }
        notices = group.notices
    }

    /// The person saw the change of the group's root.
    func rootChangeSeen() {
        group.rootChangeSeen()
        rootChanged = nil
    }

    /// The person left the change of root without making it.
    func cancelChangeRoot() { group.cancelChangeRoot() }

    /// Who stays after moving the group's root to this phone; nil, with
    /// the message set, when the key does not fit or the member refuses.
    func changePreview(_ recovery: RecoveryInput, leaveOut: [String]) async -> ChangePreview? {
        do {
            return try await group.changePreview(recovery, leaveOut: leaveOut)
        } catch {
            message = Self.describe(error)
            return nil
        }
    }

    /// Moves the group's root to this phone; true once it is the root.
    func changeRoot(_ recovery: RecoveryInput, leaveOut: [String], overWaiting: Bool) async -> Bool {
        busy = true
        defer { busy = false }
        do {
            try await group.changeRoot(recovery, leaveOut: leaveOut, overWaiting: overWaiting)
            message = String(localized: "This phone is now the group's main device. The other devices hear of it as soon as they connect.", bundle: .app)
            await refresh()
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Unfreezes an admin computer that another admin froze.
    func unfreeze(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.unfreeze(id)
            message = String(localized: "It is an admin again.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// Freezes a stolen admin computer: nothing it signs counts until the
    /// root unfreezes it.
    func freeze(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.freeze(id)
            message = String(localized: "Frozen.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// Stops a computer being a hub with a hub command; the computer
    /// answers.
    func stopHub(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.stopHub(id)
            message = String(localized: "It is no hub any more.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// Takes an admin's rights back; the device stays in the group.
    func takeAdmin(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.takeAdmin(id)
            message = String(localized: "It is no admin any more: it stays in the group.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// Makes an admin computer a hub with a hub command; the computer
    /// answers (D-134: a hub is never a phone).
    func makeHub(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.makeHub(id)
            message = String(localized: "It is a hub now.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// The group's hub as Settings' strict networks show it: its ID and
    /// how its tunnel hides; nil while this phone keeps no hub's offer.
    struct HubTunnel: Equatable {
        var hub: String
        var obfuscated: Bool
        var vless: Bool
    }

    @Published private(set) var hubTunnel: HubTunnel?

    /// Reads the hub's strict-network settings for Settings.
    func refreshHubTunnel() async {
        let t = await group.hubTunnel()
        keep(\.hubTunnel, t.map { HubTunnel(hub: $0.hub, obfuscated: $0.obfuscated, vless: $0.vless) })
    }

    /// Sets how the group's hub hides its tunnel on strict networks:
    /// AmneziaWG for networks that block VPNs, VLESS too for networks that
    /// let only the web through; the hub answers.
    func setHubTunnel(obfuscate: Bool, vless: Bool) async {
        guard let t = hubTunnel, !waiting.contains(t.hub) else { return }
        do {
            try await group.setHubTunnel(t.hub, obfuscate: obfuscate, vless: obfuscate && vless)
            message = nil
            keep(\.hubTunnel, HubTunnel(hub: t.hub, obfuscated: obfuscate, vless: obfuscate && vless))
        } catch {
            message = Self.describe(error)
        }
    }

    /// Turns sync on or off on a connected computer, as an admin.
    func setSync(_ id: String, on: Bool) async {
        do {
            try await group.setMode(id, to: on ? "shared" : "own")
            message = String(localized: "Sync is set.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        await group.refresh()
        devices = group.devices
    }

    /// Turns sync on this phone on, or off for forMS milliseconds, 0 for
    /// until turned on again (design.md, "Sync on and off"). Off turns sync
    /// over the internet off too: the user turns it on again after On the local network.
    func turnSync(_ on: Bool, forMS: Int64 = 0) {
        if !on, away?.on == true { Task { await setAway(false) } }
        do {
            try group.setSync(on, forMS: forMS)
            message = on
                ? String(localized: "Sync is on: copies go to the group and come from it.", bundle: .app)
                : String(localized: "Sync is off: the clipboard is this phone's own.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// Mutes a device for the whole group, or unmutes it.
    func setMuted(_ id: String, _ on: Bool, forMS: Int64 = 0) async {
        do {
            try await group.setMuted(id, on, forMS: forMS)
            message = on ? String(localized: "The device is muted: its copies stay its own.", bundle: .app)
                : String(localized: "The device is unmuted.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        await group.refresh()
        devices = group.devices
    }

    /// Puts text where a computer's focus is; true when it did.
    @discardableResult
    func paste(_ id: String, text: String, method: String, enter: Bool, secret: Bool) async -> Bool {
        do {
            try await group.paste(id, text: text, method: method, enter: enter, secret: secret)
            message = String(localized: "Pasted.", bundle: .app)
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Pastes a picture or files where a computer's focus is; true when it did.
    @discardableResult
    func pasteMedia(_ id: String, parts: [Cbb_Api_V1_MediaPart], enter: Bool) async -> Bool {
        do {
            try await group.pasteMedia(id, parts: parts, enter: enter)
            message = String(localized: "Pasted.", bundle: .app)
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Runs a quick action on a device; true when it did.
    @discardableResult
    func runAction(_ id: String, name: String) async -> Bool {
        do {
            try await group.runAction(id, name: name)
            message = String(localized: "Done.", bundle: .app)
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Turns every quick action off on a device.
    func actionsOff(_ id: String) async {
        do {
            try await group.actionsOff(id)
            message = String(localized: "The quick actions are off there.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        await group.refresh()
        devices = group.devices
    }

    /// Adds the paired Apple Watch to the group with a key of its own
    /// (docs/protocol.md, section 10, "Watches"; D-140): the watch, whose app
    /// is open, makes the key in its Secure Enclave, and the root signs
    /// after Face ID. The watch is a member, which the root makes an admin
    /// as any device.
    /// With code, the nonce of the code the person scanned on a watch's
    /// Join a group screen (D-155): only the watch paired with this iPhone,
    /// showing that code, makes a key. True once the watch is in the group.
    @discardableResult
    func addWatch(code: String? = nil) async -> Bool {
        watchNote = nil
        defer { watchNote = message }
        do {
            let request = try await WatchLink.shared.keyRequest(code: code)
            let admission = try await group.addWatch(request)
            try await WatchLink.shared.admit(admission)
            devices = group.devices
            // One step for the person: the watch approves this iPhone's
            // actions from now on, as the switch below says.
            if isAdmin, group.keyHasPassword, !group.watchActsNear {
                do {
                    try await WatchLink.shared.handPassword(true, self)
                } catch {
                    message = String(localized: "The watch is in your group. Turn on Approve with Apple Watch in Settings when it is near.", bundle: .app)
                    log.error("watch: no password after adding it: \(String(reflecting: error), privacy: .public)")
                    devices = group.devices
                    return true
                }
                message = String(localized: "The watch is in your group and approves this iPhone's actions.", bundle: .app)
            } else {
                message = String(localized: "The watch is in your group.", bundle: .app)
            }
            return true
        } catch WatchLink.Failure.notThisWatch {
            message = Self.describe(WatchLink.Failure.notThisWatch,
                                    summary: String(localized: "Only the iPhone this watch is paired with can add it.", bundle: .app))
        } catch WatchLink.Failure.notReachable {
            message = Self.describe(WatchLink.Failure.notReachable,
                                    summary: String(localized: "Open CBB on the watch, then try again.", bundle: .app))
        } catch WatchLink.Failure.notProtected {
            message = String(localized: "The watch needs a passcode and wrist detection, and must be on your wrist. Turn them on in the Watch app on this iPhone.", bundle: .app)
        } catch WatchLink.Failure.noSecureEnclave {
            message = Self.describe(WatchLink.Failure.noSecureEnclave, summary: String(localized: "This watch cannot keep a key in its Secure Enclave.", bundle: .app))
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
        return false
    }

    /// True while the phone waits for the watch to take or forget the
    /// password: Settings says so under the switch.
    @Published private(set) var watchWaiting = false
    /// What adding the watch or its switch said last: Settings shows it
    /// under them, where the person looks, as well as at the top.
    @Published var watchNote: String?

    /// Lets the paired watch approve this phone's actions, or stops it
    /// (Settings, Apple Watch, "Approve with Apple Watch"; D-145): the watch
    /// keeps the password of this phone's root or admin key, handed after
    /// Face ID, or forgets it.
    func watchApproves(_ on: Bool) async {
        watchWaiting = true
        defer { watchWaiting = false }
        do {
            try await WatchLink.shared.handPassword(on, self)
            message = on ? String(localized: "Your Apple Watch approves this iPhone's actions now.", bundle: .app) : nil
        } catch WatchLink.Failure.notReachable {
            message = Self.describe(WatchLink.Failure.notReachable, summary: on
                ? String(localized: "Open CBB on the watch, then try again.", bundle: .app)
                : String(localized: "This iPhone no longer takes the watch's approvals. Open CBB on the watch so that it forgets the password.", bundle: .app))
        } catch {
            message = Self.describe(error)
        }
        watchNote = message
        devices = group.devices
    }

    /// Whether a YubiKey is plugged into the USB-C port now (CryptoTokenKit).
    func yubiKeyPlugged() async -> Bool { await YubiKeyUsb.pluggedSlot() != nil }

    /// Seals the recovery key of the group just made onto a YubiKey
    /// plugged in or held to the phone (CryptoTokenKit or Core NFC;
    /// docs/protocol.md, "The recovery key on a YubiKey (0.6)"), after its
    /// PIN, into the first empty retired slot named for the group. Sealing
    /// needs no touch. True once the card holds it.
    func sealOnCard(pin: String) async -> Bool {
        do {
            try await group.sealOnCard(pin: pin) {
                self.message = String(localized: "Writing to the YubiKey. Keep it plugged in until it is done.", bundle: .app)
            }
            message = String(localized: "The recovery key is on the YubiKey. The YubiKey and the sheet hold the same key: keep both, in different places.", bundle: .app)
            log.info("yubikey: the recovery key is sealed")
            return true
        } catch is CancellationError {
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Start's Create a group: makes the group and shows its recovery
    /// sheet; the phone goes Home once the sheet is kept, and Add a device
    /// is a button there (docs/apps.md, Start).
    func createGroup() async {
        guard !group.hasGroup, !busy else { return }
        message = nil
        busy = true
        defer { busy = false }
        do {
            newSheet = try await group.newGroup()
            madeOnStart = true
            await refresh()
            isAdmin = group.isAdmin
        } catch is CancellationError {
        } catch {
            message = Self.describe(error)
        }
    }

    /// The group was made by Create a group, not by Add a device's window,
    /// which goes Home only once it ends.
    private var madeOnStart = false

    /// The person kept the recovery sheet of the group just made: the
    /// sheet goes, the group's making ends, and a group made on Start
    /// goes Home.
    func sheetKept() {
        newSheet = nil
        group.sheetKept()
        if madeOnStart && phase == .start && group.hasGroup {
            phase = .home
            highlightAdd = true
        }
        madeOnStart = false
    }

    /// How long a copy and a secret live, in milliseconds (D-129).
    @Published private(set) var ttlMS = Records.defaultTtlMS
    @Published private(set) var secretTtlMS = Records.defaultSecretTtlMS

    /// Sets how long a copy (ms) or a secret (secretMS) lives, the other
    /// nil to keep it.
    func setTtl(ms: Int64?, secretMS: Int64?) async {
        do {
            try await group.setTtl(ms: ms, secretMS: secretMS)
            message = String(localized: "Saved. Every device of the group follows it.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        (ttlMS, secretTtlMS) = group.ttlMS
    }

    /// Requires attestation of the root's and admins' keys, or not.
    func setKeyLevel(_ level: String) async {
        do {
            try await group.setKeyLevel(level)
            message = String(localized: "Saved. Every device of the group follows it.", bundle: .app)
        } catch LiveGroup.Failure.belowKeyLevel {
            message = String(localized: "This phone's own key is not proven, so the group cannot ask for proven keys yet.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        keyLevel = group.keyLevel
    }

    /// Makes a computer an admin.
    func makeAdmin(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            // A watch whose admin key the root took back makes a new one
            // first, which the root keeps as its offer (D-144).
            if let d = group.devices.first(where: { $0.id == id }), d.role == "watch", !d.offersAdmin {
                let request = try await WatchLink.shared.keyRequest(renew: id)
                try await group.renewWatch(request)
                try await WatchLink.shared.admit(WatchState.Admission(device: id, group: group.groupID ?? ""))
            }
            try await group.makeAdmin(id)
            message = String(localized: "It is an admin now: it adds and removes devices with cbb pair and cbb remove.", bundle: .app)
        } catch WatchLink.Failure.notReachable {
            message = String(localized: "Open CBB on the watch, then try again.", bundle: .app)
        } catch WatchLink.Failure.notProtected {
            message = String(localized: "The watch needs a passcode and wrist detection, and must be on your wrist. Turn them on in the Watch app on this iPhone.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
        keyLevel = group.keyLevel
    }

    /// A tile below this phone's: a device, or a collection with its
    /// devices as the group lists them.
    enum Arranged: Identifiable, Equatable {
        case device(Computer)
        case collection(Arrangement.Collection, [Computer])

        var id: String {
            switch self {
            case .device(let d): "d:" + d.id
            case .collection(let c, _): "c:" + c.id
            }
        }

        var ref: Arrangement.Ref {
            switch self {
            case .device(let d): .device(d.id)
            case .collection(let c, _): .collection(c.id)
            }
        }
    }

    /// The collection with the ID, as Home shows it.
    func collection(_ id: String) -> (Arrangement.Collection, [Computer])? {
        for case let .collection(c, ds) in arranged where c.id == id { return (c, ds) }
        return nil
    }

    /// The collections that a device can go into: every one but its own.
    func collections(apartFrom device: String) -> [Arrangement.Collection] {
        arranged.compactMap {
            guard case let .collection(c, _) = $0, !c.devices.contains(device) else { return nil }
            return c
        }
    }

    /// The collection a device is in, if any.
    func collection(holding device: String) -> Arrangement.Collection? {
        for case let .collection(c, _) in arranged where c.devices.contains(device) { return c }
        return nil
    }

    /// Draws the member's tiles for the devices the group lists: the
    /// group's order, this phone first, while no member answers.
    private func loadTiles() {
        guard group.hasGroup, let v = try? group.view(nil) else {
            arranged = (devices.filter(\.isSelf) + devices.filter { !$0.isSelf }).map { .device($0) }
            customOrder = false
            warnings = []
            return
        }
        show(v)
    }

    /// Shows the member's view: its tiles, each device as the group lists it.
    private func show(_ v: Arrangement.View<String>) {
        let byID = Dictionary(devices.map { ($0.id, $0) }, uniquingKeysWith: { a, _ in a })
        arranged = v.tiles.compactMap { t in
            switch t {
            case .device(let id): byID[id].map { .device($0) }
            case let .collection(id, name, ds):
                .collection(Arrangement.Collection(id: id, name: name, devices: ds), ds.compactMap { byID[$0] })
            }
        }
        customOrder = v.custom
        warnings = v.warnings.filter { $0.level != "info" }
    }

    /// Makes a change to the tiles, which the member keeps; one that does
    /// not fit leaves them as they were and says so.
    @discardableResult
    func arrange(_ op: Arrangement.Op) -> Bool {
        do {
            guard let v = try group.view(op) else { return false }
            show(v)
            return true
        } catch {
            message = Self.describe(error, summary: String(localized: "The tiles stay as they were: that change does not fit.", bundle: .app))
            return false
        }
    }

    /// Makes a collection of the devices and returns its ID; nil when it
    /// does not fit (a name too long, too many collections).
    func newCollection(_ name: String, devices ids: [String]) -> String? {
        let before = Set(collectionIDs)
        guard arrange(.new(name: name, devices: ids)) else { return nil }
        return collectionIDs.first { !before.contains($0) }
    }

    private var collectionIDs: [String] {
        arranged.compactMap { item -> String? in
            guard case let .collection(c, _) = item else { return nil }
            return c.id
        }
    }

    /// Whether a message names the error underneath, to find out what
    /// failed: on in debug builds, off in release ones, and either way the
    /// ShowErrorDetails default when it is set (in Xcode, the launch
    /// argument -ShowErrorDetails YES or NO).
    nonisolated static var showsErrorDetails: Bool {
        // bool(forKey:) reads YES and NO given as text too, as the launch
        // argument gives them.
        if UserDefaults.standard.object(forKey: "ShowErrorDetails") != nil { return UserDefaults.standard.bool(forKey: "ShowErrorDetails") }
        #if DEBUG
        return true
        #else
        return false
        #endif
    }

    /// The message for an error, with the error itself below it when
    /// details is set. The error is logged either way.
    static func describe(_ error: Error, details: Bool = showsErrorDetails, summary given: String? = nil, log logs: Bool = true) -> String {
        let text = given ?? summary(error), detail = String(reflecting: error)
        if logs { log.error("\(text, privacy: .public) \(detail, privacy: .public)") }
        return details ? text + "\n\n" + detail : text
    }

    /// What to do about a command a device refused, by the catalogue's
    /// word (docs/reference/errors.md, "Refused commands"); the device's own
    /// text goes to the log and the error details.
    static func refusal(_ why: String, on device: String) -> String {
        let d = device.isEmpty ? String(localized: "The device", bundle: .app) : device
        switch why {
        case "paste_off": return String(localized: "Remote paste is off on \(d). Turn it on there: Settings, Advanced, Paste from other devices.", bundle: .app)
        case "enter_off": return String(localized: "\(d) does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices.", bundle: .app)
        case "console_off": return String(localized: "Only a text console is open on \(d), and pasting into consoles is off there.", bundle: .app)
        case "app_closed": return String(localized: "Open the CBB app on \(d). On a Mac, also allow it in System Settings, Privacy & Security, Accessibility.", bundle: .app)
        case "no_target": return String(localized: "Nothing on \(d) can paste now: no one is signed in, or CBB does not run there.", bundle: .app)
        case "locked": return String(localized: "\(d) is locked, or no one is at it. Unlock it and try again.", bundle: .app)
        case "busy": return String(localized: "\(d) did not answer in time. Try again.", bundle: .app)
        case "too_many": return String(localized: "Too many at once for \(d). Wait a moment and try again.", bundle: .app)
        case "secrets_stopped": return String(localized: "Secrets are paused in the group until the main device decides.", bundle: .app)
        case "copy_missing": return String(localized: "The images or files did not reach \(d). Try again.", bundle: .app)
        case "action_off": return String(localized: "This quick action is off on \(d). Its user turns it on there with sudo cbb action enable.", bundle: .app)
        case "action_missing": return String(localized: "\(d) has no such quick action.", bundle: .app)
        case "action_not_for_you": return String(localized: "\(d) runs this quick action only for other devices.", bundle: .app)
        case "action_key_in_file": return String(localized: "\(d) runs this quick action only for devices whose keys are in hardware.", bundle: .app)
        case "hub_off": return String(localized: "\(d) becomes a hub once Internet is turned on there.", bundle: .app)
        case "not_a_hub": return String(localized: "\(d) cannot be a hub.", bundle: .app)
        case "no_command": return String(localized: "\(d) does not have this command.", bundle: .app)
        default: return String(localized: "\(d) refused it.", bundle: .app)
        }
    }

    private static func summary(_ error: Error) -> String {
        if let f = error as? PendingGroup.Failure {
            return f == .notReady ? String(localized: "Adding a computer is not ready yet.", bundle: .app) : String(localized: "No computers connected.", bundle: .app)
        }
        if let f = error as? LiveGroup.Failure {
            switch f {
            case .noNetwork: return String(localized: "Connect this phone to the same local network as your computers, then try again.", bundle: .app)
            case .timedOut: return String(localized: "No phone scanned the code in five minutes. Try again.", bundle: .app)
            case .notAdmin: return String(localized: "Only an admin phone can do this.", bundle: .app)
            case .notRoot: return String(localized: "Only the group's main device can do this.", bundle: .app)
            case .noWindow:
                return String(localized: "No device of your group shows six digits on this network. On a phone of the group, tap +, or on a computer choose Add a device, then try again.", bundle: .app)
            case .twoWindows:
                return String(localized: "Two devices of your group show six digits at once. Close Add a device on one of them, then try again.", bundle: .app)
            case .needsRoot:
                return String(localized: "Only the group's main device sets the group's relay.", bundle: .app)
            case .noGroup:
                return String(localized: "This phone is in no group, so there is nothing to leave.", bundle: .app)
            case .hubUnreachable:
                return String(localized: "The group's hub did not answer. Check that the invitation is still valid and that the hub is on, then try again.", bundle: .app)
            case .notConnected: return String(localized: "The computer is not connected to this phone. Try again when it shows online.", bundle: .app)
            case .muted: return String(localized: "An admin muted this phone, so its copies stay on it.", bundle: .app)
            case .rootless:
                return String(localized: "This computer is installed without root, so any of its programs can read its keys. It can never be an admin.", bundle: .app)
            case .belowKeyLevel:
                return String(localized: "This phone's own key is not proven, so the group cannot ask for proven keys yet.", bundle: .app)
            case .fileKey:
                return String(localized: "This device keeps its keys in a file, so it cannot be an admin. It can still be a hub.", bundle: .app)
            case let .rootLeaves(others):
                let names = others.formatted(.list(type: .and))
                return String(localized: "This device is the group's main device, so leaving removes every other device first: \(names).", bundle: .app)
            default: break
            }
        }
        if let f = error as? RecoveryCard.Failure {
            let shown: String
            switch f.kind {
            case .wrongPIN: shown = String(localized: "Wrong PIN. Tries left before the YubiKey blocks it: \(f.left).", bundle: .app)
            case .blocked: shown = String(localized: "The YubiKey's PIN is blocked. Unblock it with its PUK in Yubico Authenticator, then try again.", bundle: .app)
            case .oldFirmware: shown = String(localized: "This YubiKey is older than firmware 5.3, which the recovery key needs. Use the printed sheet instead.", bundle: .app)
            case .noKey: shown = String(localized: "This YubiKey holds no recovery key.", bundle: .app)
            case .holdsOne: shown = String(localized: "This YubiKey holds this group's recovery key already.", bundle: .app)
            case .noFreeSlot: shown = String(localized: "Every place for keys on this YubiKey is in use. Use another YubiKey or the sheet.", bundle: .app)
            case .twoSlots: shown = String(localized: "This YubiKey holds two recovery keys for this group. Use the sheet instead.", bundle: .app)
            case .managementKey: shown = String(localized: "The app cannot use this YubiKey's management key. Use the printed sheet instead.", bundle: .app)
            case .card: shown = String(localized: "The YubiKey did not answer as expected. Hold it still to the phone and try again.", bundle: .app)
            }
            return Self.showsErrorDetails ? shown + "\n\n" + f.description : shown
        }
        if let f = error as? YubiKeyNfc.Failure {
            switch f {
            case .unavailable: return String(localized: "This iPhone cannot read a YubiKey over NFC. Plug the YubiKey into the USB-C port, or use the printed sheet.", bundle: .app)
            case .noCard: return String(localized: "No YubiKey was held to the phone or plugged in. Try again.", bundle: .app)
            }
        }
        if let r = error as? LiveGroup.CommandRefused {
            return refusal(r.why, on: r.device)
        }
        if let f = error as? Engine.Failure {
            // The core 0.6 tells a pairing's failures in words only.
            let words = f.error.message + " " + f.error.details
            if words.contains("wrong code") {
                return String(localized: "The code did not match. Scan the device's code again.", bundle: .app)
            }
            if words.contains("add it as an admin") {
                return String(localized: "This phone asks to join as an admin, which only the group's main device can grant. Scan it with the main device, or join on it without asking to be an admin.", bundle: .app)
            }
            if words.contains("the device is not connected") {
                return String(localized: "The device is not connected. Try again when it shows as connected.", bundle: .app)
            }
            if words.contains("no admin key yet") {
                return String(localized: "The device has not offered an admin key yet. Open CBB on it, then try again.", bundle: .app)
            }
            if f.code == "join/not_invite" { return String(localized: "This is not a CBB invitation.", bundle: .app) }
            if f.code.hasPrefix("rights/") { return String(localized: "Only an admin phone can do this.", bundle: .app) }
            if f.code == "group/refused" {
                // An admin action the group's rules do not allow now: said
                // as such, the rule's own words in the details.
                let shown = String(localized: "The group does not allow this now.", bundle: .app)
                return Self.showsErrorDetails ? shown + "\n\n" + f.error.message : shown
            }
            switch f.error.kind {
            case .unavailable:
                // The engine cannot do it on this phone (engine/unavailable):
                // said as such, never as a network fault.
                let shown = String(localized: "This phone cannot do this yet.", bundle: .app)
                return Self.showsErrorDetails ? shown + "\n\n" + f.error.details : shown
            case .refused: return String(localized: "The computer refused. Run cbb pair on it again.", bundle: .app)
            default: break
            }
        }
        if let f = error as? Content.Failure, case .tooLarge = f {
            return String(localized: "This image is larger than 100 MB, so it stays on the computer.", bundle: .app)
        }
        if let f = error as? Content.Failure, f == .unread {
            return String(localized: "This copy was not sealed to this phone, so it cannot be read here. Copy it again on that device.", bundle: .app)
        }
        if error is Content.Failure {
            return String(localized: "Could not get the image from the computers. Copy it there again, then try again.", bundle: .app)
        }
        if error is LiveGroup.ClipboardUnreadable {
            return String(localized: "The clipboard holds something CBB does not send from the clipboard, so it was left as it is. Copy a text or an image, or share files with CBB.", bundle: .app)
        }
        if error is LiveGroup.Failure {
            return String(localized: "Could not reach the computer. Is it on the same network as this phone, and does its firewall let CBB in?", bundle: .app)
        }
        return String(localized: "Something went wrong. Try again.", bundle: .app)
    }
}

/// Stands in for the group in previews and tests: no group, no computers.
@MainActor
final class PendingGroup: GroupController {
    enum Failure: Error { case notReady, noComputers }
    var hasGroup: Bool { false }
    var isAdmin: Bool { true }
    var computers: [AppModel.Computer] { [] }
    var devices: [AppModel.Computer] { [] }
    func prepare() throws {}
    func remove(_ id: String) async throws {}
    func makeAdmin(_ id: String) async throws {}
    func sync(board: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult { throw Failure.noComputers }
    func refresh() async {}
}
