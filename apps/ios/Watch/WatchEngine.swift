// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CBBScreens
import CryptoKit
import Foundation
import os
import WatchConnectivity
import WatchKit

private let log = Logger(subsystem: "tools.cbb.watch", category: "engine")

/// The watch's engine: the watch is a device of the group like any other. It
/// runs while the app is open. Near its iPhone the two apps carry its
/// connection to that one (WatchWire). The other devices it reaches over the
/// group's server, and the iPhone too when that is far: the watch opens no
/// connection itself, so its system sends the engine's requests (AppRequests).
@MainActor
final class WatchEngine {
    static let shared = WatchEngine()

    /// The person's switch in the watch's Settings, on by default: whether the
    /// watch goes over the internet also while the iPhone is out of reach.
    static let ownNetworkKey = "watchOwnNetwork"

    /// Whether the person lets this watch use the internet: they agreed when
    /// it joined by an invitation, and while its iPhone is in the same group
    /// they say so with that one's Internet switch.
    private static let internetKey = "watchInternet"

    static var internet: Bool {
        get { UserDefaults.standard.bool(forKey: internetKey) }
        set { UserDefaults.standard.set(newValue, forKey: internetKey) }
    }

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
    private var host: Host?
    private var events: Task<Void, Never>?
    /// Whether the engine runs a group.
    private(set) var running = false
    /// This watch's device ID and the group's, hex; nil in no group.
    private(set) var me: String?
    private(set) var group: String?
    /// The engine's app state, newest revision, while it runs a group.
    private(set) var app: Cbb_Api_V1_AppState?
    /// The code of this watch for its iPhone, while it is good.
    private(set) var code: WatchState.JoinCode?
    /// The process that it belongs to.
    private var joining: String?
    /// Why the last joining did not end in a group.
    private(set) var joinProblem: Engine.Failure?
    /// Whether the engine was told to go over the internet; nil before the
    /// first word of it.
    private var goes: Bool?
    /// The shared logic of the screens (docs/screens.md): why the watch does
    /// not sync, and joining by an invitation.
    private var logic: ScreenLogic?
    /// Calls the engine when the watch is on another network.
    private var network: NetworkChanges?
    /// Why this device does not sync, the worst first.
    var reasons: [WhyReason] {
        (logic?.screens[Screens.WH.name]?.why.reasons ?? []).map { WhyReason($0.why) }.filter { $0.level != "info" }
    }
    /// The invitation that the iPhone handed over, while it shows.
    var invitation: SharedScreen? { handing ? nil : logic?.screens[Screens.JI.name] }
    /// The invitation is on its way into that screen.
    private var handing = false
    var changed: (@MainActor () -> Void)?

    /// The connection with the iPhone that the two apps carry.
    var wire: AppWire? { host?.wire }

    enum Failure: Error {
        /// The engine is not running.
        case notRunning
        /// The watch is in a group already.
        case inGroup
        /// The watch asks about an invitation now.
        case invited
        /// No way to that action on the watch.
        case unknown(String)
        /// The device answered a command with no.
        case refused(String)
        /// The command did not reach the device.
        case notReached
    }

    /// The app is on the screen or left it. An engine that did not open, as
    /// before the watch was first unlocked, opens now.
    func onScreen(_ on: Bool) {
        if on, engine == nil { start() }
        guard let e = engine, running else { return }
        Task.detached { _ = try? e.call(on ? .hostResume(.init()) : .hostPause(.init())) }
    }

    /// The watch goes over the internet where the person lets it. Near the
    /// iPhone watchOS takes that one's network for it, else Wi-Fi, and a
    /// cellular one when there is nothing else.
    func follow(reachable: Bool) {
        let on = Self.internet && (reachable || Self.ownNetwork)
        guard running, on != goes, let e = engine else { return }
        goes = on
        log.notice("sync over the internet is \(on ? "on" : "off", privacy: .public)")
        var away = Cbb_Api_V1_AwaySet()
        // The person agreed where they let it (internet).
        (away.on, away.consent) = (on, on)
        Task.detached {
            do { _ = try e.call(.awaySet(away)) } catch { log.error("internet: \(String(reflecting: error), privacy: .public)") }
        }
    }

    private func start() {
        do {
            WatchKey.eraseOld()
            try FileManager.default.createDirectory(at: Self.dir, withIntermediateDirectories: true)
            AppFolder.protect(Self.dir)
        } catch {
            log.error("the watch's folder: \(String(reflecting: error), privacy: .public)")
            return
        }
        var c = Cbb_Api_V1_EngineConfig()
        c.dir = Self.dir.path
        c.name = WKInterfaceDevice.current().name
        c.os = "watchos"
        c.osVersion = WKInterfaceDevice.current().systemVersion
        c.version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
        // The engine's key is sealed under this one, which the keychain keeps
        // on this watch only, as the iPhone's is.
        c.folderKey = AppFolder.key()
        c.keysInFile = !SecureEnclave.isAvailable
        // No sockets but loopback on the watch (TN3135): no mDNS, nothing
        // on the local network, and the app sends what goes to the server.
        c.noMdns = true
        c.host = ["requests"]
        let host = Host()
        do {
            let e = try Engine.open(c, host: host)
            host.carry(for: e)
            var hello = Cbb_Api_V1_EngineHello()
            (hello.app, hello.appVersion) = ("watchos", c.version)
            let h = try e.ask(.engineHello(hello), "engine.hello") { if case let .engineHello(h) = $0 { h } else { nil } }
            (engine, self.host) = (e, host)
            logic = screens(e)
            network = NetworkChanges {
                host.requests?.moved()
                do { _ = try e.call(.hostNetwork(.init())) } catch {
                    log.error("the engine not told of another network: \(String(reflecting: error), privacy: .public)")
                }
            }
            events = Task { [weak self] in
                for await event in host.events { self?.took(event) }
            }
            if h.inGroup { try joined() }
            log.notice("the watch's engine is open, in a group: \(h.inGroup, privacy: .public)")
        } catch {
            log.error("the engine did not start: \(String(reflecting: error), privacy: .public)")
            WatchBugs.tell(kind: "error", name: "engine_start", details: String(reflecting: error))
        }
        changed?()
    }

    private func screens(_ e: Engine) -> ScreenLogic {
        let logic = ScreenLogic(log: { log.error("\($0, privacy: .public)") },
                                send: { op in try await Task.detached { try e.call(op) }.value })
        logic.changed = { [weak self] name in
            guard let self else { return }
            if name == Screens.JI.name {
                switch invitation?.joining.step {
                case .done?: joinedByInvitation()
                // Declined; or the next try takes another invitation, which
                // the person opens on the iPhone again.
                case .closed?: closeInvitation()
                case .take? where invitation?.hasProblem == false: closeInvitation()
                default: break
                }
            }
            changed?()
        }
        logic.broke = { WatchBugs.tell(kind: "panic", name: $0.code, details: $0.error.details) }
        return logic
    }

    /// The engine runs a group now.
    private func joined() throws {
        guard let e = engine else { return }
        let id = try e.ask(.engineStatus(.init()), "engine.status") { if case let .engineStatus(s) = $0 { s.device.id } else { nil } }
        let g = try e.ask(.groupSnapshot(.init()), "group.snapshot") { if case let .groupSnapshot(s) = $0 { s.group } else { nil } }
        (running, me, group) = (true, id.hex, Data(base64Encoded: g)?.hex)
        // The state now; each new revision then comes as an event.
        if case let .state(st)? = try e.call(.stateWatch(.init())) { take(st) }
        var why = Cbb_Api_V1_ScreenOpen()
        why.screen = Screens.WH.name
        Task { [logic] in await logic?.open(why) }
    }

    private func stop() {
        host?.wire?.lost()
        host?.requests?.close()
        events?.cancel()
        engine?.close()
        (engine, host, events, logic, network) = (nil, nil, nil, nil, nil)
        (running, me, group, app, goes) = (false, nil, nil, nil, nil)
        (joining, code) = (nil, nil)
    }

    /// The group is over for the watch: its folder goes with the key, and the
    /// next group gets a new one.
    func forget() {
        stop()
        do { try FileManager.default.removeItem(at: Self.dir) } catch {
            log.error("the group's folder is not deleted: \(String(reflecting: error), privacy: .public)")
        }
        WatchKey.forgetPassword()
        Self.internet = false
        log.notice("the group is over for the watch: its key is deleted")
        start()
    }

    private func took(_ event: ApiEvent) {
        switch event.event {
        case let .stateChanged(s)?: take(s)
        case let .process(p)?:
            took(p)
            logic?.event(event)
        default: break
        }
    }

    /// Takes a revision of the app's state; an older one than held is
    /// dropped, a new epoch taken whole.
    private func take(_ s: Cbb_Api_V1_AppState) {
        guard engine != nil, running else { return }
        if let old = app, old.epoch == s.epoch, old.revision >= s.revision { return }
        app = s
        var event = ApiEvent()
        event.stateChanged = s
        logic?.event(event)
        // The watch was removed, or the group was closed, and the engine
        // erased it (docs/bus-group.md, "When the group is over").
        if !s.hasGroup { forget() } else { changed?() }
    }

    // MARK: Joining

    /// The code of this watch for its iPhone, which lets it in
    /// (docs/bus-joining.md, "A watch"): a new one when none is good.
    func join() throws -> WatchState.JoinCode {
        if let code { return code }
        if engine == nil { start() }
        guard let e = engine else { throw Failure.notRunning }
        guard !running else { throw Failure.inGroup }
        guard !handing, invitation == nil else { throw Failure.invited }
        guard WatchKey.protected() else { throw WatchKey.Failure.notProtected }
        joinProblem = nil
        var open = Cbb_Api_V1_ProcessOpen()
        open.join.ownCode.carried = true
        let opened = try e.ask(.processOpen(open), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
        joining = opened.process
        took(opened.state)
        guard let code else { throw Failure.notRunning }
        return code
    }

    /// The person left the code.
    func closeJoin() { Task { await endJoin() } }

    private func endJoin() async {
        guard let e = engine, let process = joining else { return }
        (joining, code) = (nil, nil)
        changed?()
        var c = Cbb_Api_V1_ProcessClose()
        c.process = process
        do { _ = try await Task.detached { try e.call(.processClose(c)) }.value } catch {
            log.notice("the code is not closed: \(String(reflecting: error), privacy: .public)")
        }
    }

    private func took(_ p: Cbb_Api_V1_ProcessState) {
        guard p.process == joining else { return }
        switch p.state {
        case let .showCode(c)?: code = WatchState.JoinCode(c.qr)
        case .done?:
            (joining, code) = (nil, nil)
            do { try joined() } catch {
                log.error("the group after joining: \(String(reflecting: error), privacy: .public)")
            }
        case let .failed(f)?:
            (joining, code) = (nil, nil)
            let why = Engine.Failure(f.error)
            log.notice("the watch did not join: \(String(reflecting: why), privacy: .public)")
            // A code that nobody read in its time, and a no of the person,
            // need no word: the next code shows.
            if !["join/late", "join/digits_late", "join/refused"].contains(why.code) { joinProblem = why }
        case .closed?: (joining, code) = (nil, nil)
        default: break
        }
        changed?()
    }

    /// The iPhone hands over an invitation that the person opened there
    /// (docs/apps.md, "Apple Watch"): this screen asks them about it.
    func invited(_ text: String) async throws {
        if engine == nil { start() }
        guard let logic else { throw Failure.notRunning }
        guard !running else { throw Failure.inGroup }
        guard WatchKey.protected() else { throw WatchKey.Failure.notProtected }
        handing = true
        defer {
            handing = false
            changed?()
        }
        await endJoin()
        var open = Cbb_Api_V1_ScreenOpen()
        (open.screen, open.name) = (Screens.JI.name, WKInterfaceDevice.current().name)
        await logic.open(open)
        await logic.press(Screens.JI.code, on: Screens.JI.name, with: .code(text))
    }

    /// The person presses a button under the invitation.
    func press(_ button: String) {
        Task { [logic] in await logic?.press(button, on: Screens.JI.name) }
    }

    /// The person left the invitation, or it is done with.
    func closeInvitation() {
        guard invitation != nil else { return }
        Task { [weak self, logic] in
            await logic?.close(Screens.JI.name)
            self?.changed?()
        }
    }

    private func joinedByInvitation() {
        // The screen said that the internet goes on with it.
        guard !running else { return }
        Self.internet = true
        do { try joined() } catch {
            log.error("the group after joining: \(String(reflecting: error), privacy: .public)")
        }
        closeInvitation()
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
        case "take_admin":
            var t = Cbb_Api_V1_AdminsTake()
            t.device = id
            op = .adminsTake(t)
        case "mute", "unmute":
            var c = Cbb_Api_V1_CommandSend()
            c.device = id
            if action == "mute" { c.mute = .init() } else { c.unmute = .init() }
            op = .commandSend(c)
        default:
            throw Failure.unknown(action)
        }
        do {
            _ = try await Task.detached { try e.call(op) }.value
        } catch let f as Engine.Failure where f.code.hasPrefix("command/") {
            throw Failure.refused(f.error.details)
        } catch let f as Engine.Failure where f.code == "commands/not_done" {
            throw Failure.notReached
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

    /// Leaves the group by itself: the engine says to the others that the
    /// watch left, then the watch deletes the group.
    func leave() async throws {
        guard let e = engine, running else { throw Failure.notRunning }
        _ = try await Task.detached { try e.call(.groupLeave(.init())) }.value
        forget()
    }

    /// What the watch does for the engine; it has no card and owns no group.
    private final class Host: Engine.Host, @unchecked Sendable {
        /// The engine's events for the screens, in their order.
        let events: AsyncStream<ApiEvent>
        private let yield: AsyncStream<ApiEvent>.Continuation
        private let lock = NSLock()
        private var _wire: AppWire?
        private var _requests: AppRequests?
        /// What the engine asked before it was open.
        private var early: [Cbb_Api_V1_HostRequest] = []
        var wire: AppWire? { lock.withLock { _wire } }
        var requests: AppRequests? { lock.withLock { _requests } }

        init() { (events, yield) = AsyncStream.makeStream() }

        func carry(for engine: Engine) {
            let wire = WatchWire.make(call: { _ = try engine.call($0) }, log: { [weak self] in self?.log($0) })
            let requests = AppRequests(call: { _ = try engine.call($0) }, log: { [weak self] in self?.log($0) })
            let early = lock.withLock {
                (_wire, _requests) = (wire, requests)
                defer { self.early = [] }
                return self.early
            }
            early.forEach(requests.event)
        }

        private func asks(_ r: Cbb_Api_V1_HostRequest) {
            let requests = lock.withLock {
                if _requests == nil { early.append(r) }
                return _requests
            }
            requests?.event(r)
        }

        func event(_ event: ApiEvent) {
            switch event.event {
            case let .hostWire(w)?: wire?.event(w)
            case let .hostRequest(r)?: asks(r)
            case let .engineBug(b)?:
                // The member broke and the engine started it again: the iPhone
                // offers the report.
                Logger(subsystem: "tools.cbb.watch", category: "engine").error("the engine broke: \(b.code, privacy: .public): \(b.details, privacy: .public)")
                WatchBugs.tell(kind: "panic", name: b.code.isEmpty ? "panic" : b.code, details: b.details.isEmpty ? b.message : b.details)
            default: yield.yield(event)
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
