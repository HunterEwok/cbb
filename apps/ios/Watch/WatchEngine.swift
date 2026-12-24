// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import os
import WatchConnectivity
import WatchKit

private let log = Logger(subsystem: "tools.cbb.watch", category: "engine")

/// The watch's own way to its group (D-146): the kit's engine on the
/// wrist, with the watch's member key (WatchKey.memberKey). It runs only
/// while the person turned the watch's own network on and its iPhone is out
/// of reach, and stops as soon as the iPhone is back: the watch goes
/// through its phone whenever it can (the owner, 2026-12-05).
@MainActor
final class WatchEngine {
    static let shared = WatchEngine()

    /// The person's switch in the watch's Settings, on by default: the
    /// watch's own network is used only while the iPhone is out of reach.
    static let ownNetworkKey = "watchOwnNetwork"

    static var ownNetwork: Bool {
        get { UserDefaults.standard.object(forKey: ownNetworkKey) as? Bool ?? true }
        set { UserDefaults.standard.set(newValue, forKey: ownNetworkKey) }
    }

    /// The group's folder on the watch, out of its backups.
    static var dir: URL {
        let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first ?? FileManager.default.temporaryDirectory
        return support.appendingPathComponent("cbb-group", isDirectory: true)
    }

    private var engine: Engine?
    private let host = Host()
    /// Whether the engine runs, in a group.
    private(set) var running = false
    /// The engine's app state, newest revision, while it runs.
    private(set) var app: Cbb_Api_V1_AppState?
    var changed: (@MainActor () -> Void)?

    enum Failure: Error {
        /// The engine is not running: the iPhone is near, or the switch
        /// is off.
        case notRunning
        /// No way to that action on the watch.
        case unknown(String)
        /// The device answered a command with no.
        case refused(String)
        /// The command did not reach the device.
        case notReached
    }

    /// Starts or stops the engine for what holds now: the switch, whether
    /// the iPhone is in reach, and a member key in the group.
    func follow(reachable: Bool) {
        let want = Self.ownNetwork && !reachable && WatchKey.admission != nil
        if want, engine == nil { start() }
        if !want, engine != nil { stop() }
    }

    private func start() {
        let member: SecKeySigner
        do {
            guard let m = try WatchKey.memberKey() else {
                log.notice("no member key of its own: the watch was added before it, and reaches the group only through its iPhone")
                return
            }
            member = m
            try FileManager.default.createDirectory(at: Self.dir, withIntermediateDirectories: true)
            AppFolder.protect(Self.dir)
        } catch {
            log.error("the watch's member key: \(String(reflecting: error), privacy: .public)")
            return
        }
        host.member = member
        var c = Cbb_Api_V1_EngineConfig()
        c.dir = Self.dir.path
        c.name = WKInterfaceDevice.current().name
        c.os = "watchos"
        c.osVersion = WKInterfaceDevice.current().systemVersion
        c.version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
        c.deviceKey = member.publicKeyDER.suffix(65)
        c.folderKey = AppFolder.key()
        let enclave = KeychainIdentity.inSecureEnclave(label: WatchKey.memberLabel)
        log.info("member key in the Secure Enclave: \(enclave.yes, privacy: .public) (\(enclave.found, privacy: .public))")
        c.keysInFile = !enclave.yes
        // No sockets but loopback on the watch (TN3135): no mDNS, nothing
        // on the local network; the hub through its forwarder only.
        c.noMdns = true
        do {
            let e = try Engine.open(c, host: host)
            var hello = Cbb_Api_V1_EngineHello()
            (hello.app, hello.appVersion) = ("watchos", c.version)
            let h = try e.ask(.engineHello(hello), "engine.hello") { if case let .engineHello(h) = $0 { h } else { nil } }
            engine = e
            running = h.inGroup
            if h.inGroup {
                var away = Cbb_Api_V1_AwaySet()
                // The person agreed to reach a server on the internet when
                // turning the watch's own network on.
                (away.on, away.consent) = (true, true)
                _ = try e.call(.awaySet(away))
                // The state now; each new revision then comes as an event.
                if case let .state(st)? = try e.call(.stateWatch(.init())) { take(st) }
            } else if isOver() {
                forget()
                return
            }
            log.notice("the watch's own network is on, in a group: \(h.inGroup, privacy: .public)")
        } catch {
            log.error("the engine did not start: \(String(reflecting: error), privacy: .public)")
            WatchBugs.tell(kind: "error", name: "engine_start", details: String(reflecting: error))
        }
        changed?()
    }

    private func stop() {
        engine?.close()
        engine = nil
        running = false
        app = nil
        log.notice("the watch goes through its iPhone again")
        changed?()
    }

    /// Takes a revision of the app's state; an older one than held is
    /// dropped, a new epoch taken whole.
    fileprivate func take(_ s: Cbb_Api_V1_AppState) {
        guard engine != nil else { return }
        if let old = app, old.epoch == s.epoch, old.revision >= s.revision { return }
        app = s
        if running, !s.hasGroup, isOver() {
            forget()
            return
        }
        changed?()
    }

    /// Whether the last group is over for the watch: it was removed, or the
    /// group was closed, and the engine erased it (docs/bus-group.md, "When the
    /// group is over").
    private func isOver() -> Bool {
        let s = try? engine?.ask(.engineStatus(.init()), "engine.status") { if case let .engineStatus(s) = $0 { s } else { nil } }
        return s?.group.isEmpty == true && s?.why.isEmpty == false
    }

    /// Forgets the watch's keys to a group that is over: no group takes them
    /// again.
    private func forget() {
        WatchKey.forget()
        WatchKey.forgetPassword()
        log.notice("the group is over for the watch: its keys are deleted")
        stop()
    }

    /// Runs one of a device's actions with the watch's own rights, as the
    /// iPhone's card does: the engine refuses what the group does not let the
    /// watch do.
    func act(_ action: String, on device: String) async throws {
        guard let e = engine, running else { throw Failure.notRunning }
        let id = Data(hex: device) ?? Data()
        let op: ApiRequest.OneOf_Op
        switch action {
        case "remove":
            var r = Cbb_Api_V1_MembersRemove()
            r.device = id
            op = .membersRemove(r)
        case "freeze":
            var f = Cbb_Api_V1_AdminsFreeze()
            f.device = id
            op = .adminsFreeze(f)
        case "thaw":
            var t = Cbb_Api_V1_AdminsThaw()
            t.device = id
            op = .adminsThaw(t)
        case "take_admin":
            var t = Cbb_Api_V1_AdminsTake()
            t.device = id
            op = .adminsTake(t)
        case "mute", "unmute":
            var c = Cbb_Api_V1_CommandSend()
            c.device = id
            if action == "mute" { c.mute = .init() } else { c.unmute = .init() }
            op = .commandSend(c)
        case "make_hub", "stop_hub":
            var a = Cbb_Api_V1_AwayServe()
            // As the iPhone's card: the person saw whether another hub stays.
            (a.device, a.on, a.force) = (id, action == "make_hub", action == "stop_hub")
            op = .awayServe(a)
        default:
            throw Failure.unknown(action)
        }
        let r = try await Task.detached { try e.call(op) }.value
        if case let .commandSend(c)? = r {
            switch c.status {
            case .done: break
            case .failedToReach: throw Failure.notReached
            default: throw Failure.refused(c.reason)
            }
        }
    }

    /// Cancels an action that waits (DC20): the engine sends its reverse
    /// once the outcome is known.
    func cancel(_ pending: String) async throws {
        guard let e = engine, running else { throw Failure.notRunning }
        var c = Cbb_Api_V1_IntentCancel()
        c.id = pending
        _ = try await Task.detached { try e.call(.intentCancel(c)) }.value
    }

    /// Closes a notice for good (group.dismiss).
    func dismiss(_ id: String) async {
        guard let e = engine, running else { return }
        var d = Cbb_Api_V1_GroupDismiss()
        d.id = id
        do {
            _ = try await Task.detached { try e.call(.groupDismiss(d)) }.value
        } catch {
            log.error("notice not closed: \(String(reflecting: error), privacy: .public)")
        }
    }

    /// Leaves the group on the watch's own: the engine says to the others
    /// that the watch left (D-153), signed with its member key, then stops;
    /// the watch deletes the group's files.
    func leave() async throws {
        guard let e = engine, running else { throw Failure.notRunning }
        _ = try await Task.detached { try e.call(.groupLeave(.init())) }.value
        stop()
        try? FileManager.default.removeItem(at: Self.dir)
    }

    /// Signs with the watch's key for the engine; the watch has no card.
    private final class Host: Engine.Host, @unchecked Sendable {
        private let lock = NSLock()
        private var _member: SecKeySigner?
        var member: SecKeySigner? {
            get { lock.withLock { _member } }
            set { lock.withLock { _member = newValue } }
        }

        func sign(key: Data, digest: Data) throws -> Data {
            guard let m = member, m.publicKeyDER.suffix(65) == key else { throw KeychainIdentity.Failure.noIdentity }
            return try m.signature(digest: digest)
        }

        /// Hands each revision of the app's state to the screens; the
        /// member broke and the engine started it again: the iPhone offers
        /// the report.
        func event(_ event: ApiEvent) {
            if case let .stateChanged(s)? = event.event {
                Task { @MainActor in WatchEngine.shared.take(s) }
                return
            }
            if case let .engineBug(b)? = event.event {
                Logger(subsystem: "tools.cbb.watch", category: "engine").error("the engine broke: \(b.code, privacy: .public): \(b.details, privacy: .public)")
                WatchBugs.tell(kind: "panic", name: b.code.isEmpty ? "panic" : b.code, details: b.details.isEmpty ? b.message : b.details)
            }
        }

        func log(_ line: String) {
            Logger(subsystem: "tools.cbb.watch", category: "engine").debug("\(line, privacy: .public)")
        }

        func transmit(_ apdu: Data, cap: Int) -> Data? { nil }
    }
}

/// Hands the watch's breaks to its iPhone, which files and offers the
/// report (WatchState.bugKey): the watch has no screen for the question.
enum WatchBugs {
    static func tell(kind: String, name: String, details: String) {
        guard WCSession.isSupported() else { return }
        var u = utsname()
        uname(&u)
        let model = withUnsafeBytes(of: &u.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        WCSession.default.transferUserInfo([WatchState.bugKey: [
            "kind": kind, "name": name, "details": details, "model": model, "build": build,
        ]])
    }
}
