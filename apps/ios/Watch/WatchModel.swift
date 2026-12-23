// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CryptoKit
import Foundation
import LocalAuthentication
import os
import Security
import WatchConnectivity
import WatchKit

private let log = Logger(subsystem: "tools.cbb.watch", category: "watch")

/// The group as the phone last told it, or as the watch's own engine keeps
/// it while the iPhone is out of reach (D-146), and the away switch, which
/// asks the phone; the watch's key, which it makes when the root phone adds it
/// to the group (WatchKey), and the actions it signs with that key while it
/// is an admin (D-140).
@MainActor
final class WatchModel: NSObject, ObservableObject {
    @Published private(set) var state = WatchState() { didSet { settle() } }
    /// Whether the phone answers now; the state may be old without it.
    @Published private(set) var reachable = false {
        didSet {
            state.mark(own: admission?.device, reachable: reachable)
            WatchEngine.shared.follow(reachable: reachable)
            if reachable != oldValue || !reachable { lookForPhone() }
        }
    }
    /// Whether the iPhone has been out of reach for a few seconds, with
    /// nothing else to go by: the page says so. The link comes and goes, so
    /// a shorter gap is no news.
    @Published private(set) var phoneAway = false
    private var phoneAwayTask: Task<Void, Never>?

    /// Once the iPhone is in reach, asks it for the state as it is now; out
    /// of its reach, says so after 5 seconds.
    private func lookForPhone() {
        phoneAwayTask?.cancel()
        phoneAwayTask = nil
        if reachable {
            phoneAway = false
            refresh()
        } else if !phoneAway {
            phoneAwayTask = Task { @MainActor [weak self] in
                try? await Task.sleep(for: .seconds(5))
                guard !Task.isCancelled, let self, !self.reachable else { return }
                self.phoneAway = true
            }
        }
    }

    /// Asks the iPhone for the group as it is now: what it said last may be
    /// from before this app opened, when it did not see the watch online.
    func refresh() {
        let session = WCSession.default
        guard session.activationState == .activated, session.isReachable, !onOwn else { return }
        session.sendMessage([WatchState.refreshKey: true], replyHandler: { reply in
            nonisolated(unsafe) let r = reply
            Task { @MainActor in self.take(r) }
        }, errorHandler: { error in
            log.error("the iPhone did not say its state: \(String(reflecting: error), privacy: .public)")
        })
    }
    /// The person's switch for the watch's own network (D-146).
    @Published private(set) var ownNetwork = WatchEngine.ownNetwork
    /// Whether the watch's own engine runs now: the screens draw its state
    /// and the actions go to it, not to the iPhone.
    @Published private(set) var onOwn = false
    /// How the watch's own engine reaches the group, while it runs.
    @Published private(set) var ownAway: WatchState.Away?

    /// Takes what the watch's own engine says: its state while it runs,
    /// the phone's last context once it stops.
    private func engineChanged() {
        let engine = WatchEngine.shared
        let was = onOwn
        onOwn = engine.running
        if let app = engine.app, engine.running {
            var own = Self.own(app)
            (own.details, own.theme, own.dark) = (state.details, state.theme, state.dark)
            state = own
            ownAway = !app.internet.on ? .off : app.internet.hub.id.isEmpty ? .waiting : .connected
        } else if was {
            ownAway = nil
            take(WCSession.default.receivedApplicationContext)
        }
    }

    /// The engine's app state as the watch lists it (docs/api.md, "The
    /// app's state"): what may be pressed on each device as the engine
    /// says, what waits and may be cancelled, and the outcomes of actions
    /// that did not go through.
    static func own(_ s: Cbb_Api_V1_AppState) -> WatchState {
        var w = WatchState()
        w.hasGroup = s.hasGroup
        w.group = s.hasGroup ? WatchKey.admission?.group : nil
        let can = Dictionary(s.can.devices.map { ($0.device.hex, $0.actions.filter(\.allowed).map(\.action)) },
                             uniquingKeysWith: { a, _ in a })
        w.devices = s.devices.filter { !$0.unlisted }.map { d in
            let id = d.id.hex
            var x = WatchState.Device(id: id, name: d.displayName.isEmpty ? d.name : d.displayName,
                                      symbol: symbol(d), online: d.self_p || d.online)
            x.role = d.root ? "root" : d.admin ? "admin" : nil
            x.hub = d.relay ? true : nil
            x.frozen = d.frozen ? true : nil
            let waiting = s.pending.filter { $0.device == d.id }
            x.waits = waiting.isEmpty ? nil : true
            x.cancel = waiting.first { $0.canCancel && $0.stage != .cancelling }?.id
            x.can = d.self_p ? nil : can[id]
            return x
        }
        let names = Dictionary(w.devices.map { ($0.id, $0.name) }, uniquingKeysWith: { a, _ in a })
        w.outcomes = s.notices.compactMap { n in
            let kind: String
            switch n.kind {
            case "action_refused": kind = "refused"
            case "action_no_answer": kind = "no_answer"
            case "cancel_refused": kind = "cancel_refused"
            default: return nil
            }
            let device = n.args["device"] ?? ""
            return WatchState.Outcome(id: n.id, kind: kind, device: names[device] ?? device)
        }
        return w
    }

    /// An SF Symbol for a device: by the form its hello says, else by its
    /// kind, as the iPhone's tiles pick them.
    static func symbol(_ d: Cbb_Api_V1_Device) -> String {
        switch d.form {
        case "laptop": return "laptopcomputer"
        case "desktop": return "desktopcomputer"
        case "phone": return "iphone"
        case "tablet": return "ipad"
        case "tv": return "tv"
        case "board": return "cpu"
        case "server": return "server.rack"
        case "router": return "wifi.router"
        case "console": return "gamecontroller"
        case "watch": return "applewatch"
        case "retro": return "keyboard"
        default: break
        }
        switch d.kind {
        case .phone: return "iphone"
        case .watch: return "applewatch"
        case .small: return "cpu"
        default: return d.os == "macos" ? "laptopcomputer" : "desktopcomputer"
        }
    }

    /// Turns the watch's own network on or off: it is used only while the
    /// iPhone is out of reach.
    func setOwnNetwork(_ on: Bool) {
        WatchEngine.ownNetwork = on
        ownNetwork = on
        WatchEngine.shared.follow(reachable: reachable)
    }
    @Published private(set) var switching = false
    /// What the last switch said, when it failed.
    @Published private(set) var note: String?
    /// The watch's place in the group, once the root added it.
    @Published private(set) var admission = WatchKey.admission {
        didSet { tellDevice() }
    }
    /// Whether an action is on its way, and what the last one said.
    @Published private(set) var acting = false
    /// The action each device waits for after the phone took it, by the
    /// device's ID, until the phone's state shows it done or a minute
    /// passed: its buttons wait meanwhile, as on the iPhone.
    @Published private(set) var expecting: [String: (action: String, until: Date)] = [:]
    @Published private(set) var actionNote: String?
    @Published private(set) var actionDone = false

    enum ActionFailure: Error {
        case refused(String)
    }

    /// Whether the group lists this watch as an admin, not frozen.
    var isAdmin: Bool {
        guard let a = admission else { return false }
        return state.devices.contains { $0.id == a.device && $0.role == "admin" && $0.frozen != true }
    }

    /// Whether the watch keeps the password of its phone's key for the
    /// group the phone is in, and the phone answers (D-145).
    var approves: Bool { reachable && keepsPassword }

    /// Whether the watch keeps the password of its phone's key for this
    /// group (D-145), whether the phone answers this moment or not: the
    /// link comes and goes, and an action waits for it (send).
    var keepsPassword: Bool {
        guard let p = WatchKey.password, let g = state.group else { return false }
        return g.hasPrefix(p.group) || p.group.hasPrefix(g)
    }

    /// Whether the device still waits for an action: as the phone's app
    /// state says, or for one this watch signed through a process, which
    /// the state does not hold, until the phone's state shows it done.
    func waits(_ id: String) -> Bool {
        if state.devices.first(where: { $0.id == id })?.waits == true { return true }
        guard let e = expecting[id] else { return false }
        return e.until > Date()
    }

    /// Forgets what each device waited for once the phone's state shows it
    /// done, or its minute is up.
    private func settle() {
        let now = Date()
        for (id, e) in expecting {
            let d = state.devices.first { $0.id == id }
            let done: Bool = switch e.action {
            case "remove": d == nil
            case "make_admin": d?.role == "admin"
            case "take_admin": d?.role != "admin"
            case "make_hub": d?.hub == true
            case "stop_hub": d?.hub != true
            case "freeze": d?.frozen == true
            case "thaw": d?.frozen != true
            default: true
            }
            if done || e.until <= now { expecting[id] = nil }
        }
    }

    /// The action took: the device's buttons wait until the state shows it.
    private func expect(_ action: String, on device: String) {
        expecting[device] = (action, Date().addingTimeInterval(60))
        settle()
        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .seconds(61))
            self?.settle()
        }
    }

    /// What the watch offers on a device's card, in a steady order: near
    /// its phone, what the phone does with its own key (D-145), and what
    /// the watch signs itself while it is an admin (D-140).
    func actions(_ d: WatchState.Device) -> [String] {
        // The watch's own engine says what its rights let it press.
        if onOwn { return Self.order.filter { (d.can ?? []).contains($0) } }
        let near = keepsPassword ? Set(d.near ?? []).intersection(WatchState.nearActions) : []
        let own = isAdmin ? Set(d.can ?? []).intersection(WatchState.watchActions) : []
        return Self.order.filter { near.contains($0) || own.contains($0) }
    }

    private static let order = ["make_admin", "take_admin", "make_hub", "stop_hub", "mute", "unmute", "thaw", "freeze", "remove"]

    /// Runs an action from a device's card: through the phone near it with
    /// the phone's key when the phone offers it (D-145), else with the
    /// watch's own key.
    func run(_ action: String, on device: String) async {
        let d = state.devices.first { $0.id == device }
        if onOwn {
            await runOwn(action, on: device)
        } else if keepsPassword, d?.near?.contains(action) == true {
            await runNear(action, on: device)
        } else if isAdmin, d?.can?.contains(action) == true {
            await sign(action, on: device)
        } else {
            // Neither way takes it: the phone's own card does.
            actionDone = false
            actionNote = String(localized: "The iPhone cannot do that now.")
        }
    }

    /// Runs an action on the watch's own engine while the iPhone is out of
    /// reach: after the watch's passcode, the engine signs with the watch's
    /// admin key; what waits shows from the engine's state.
    private func runOwn(_ action: String, on device: String) async {
        acting = true
        actionNote = nil
        actionDone = false
        defer { acting = false }
        do {
            let ok = try await approve(String(localized: "Sign the action with this watch's key"))
            guard ok else { throw WatchKey.Failure.notProtected }
            try await WatchEngine.shared.act(action, on: device)
            actionDone = true
            actionNote = String(localized: "Done.")
        } catch WatchEngine.Failure.refused(let why) {
            let name = state.devices.first { $0.id == device }?.name ?? ""
            actionNote = detailed(String(localized: "\(name) refused it."), ActionFailure.refused(why))
        } catch {
            log.error("action on the watch's own engine failed: \(String(reflecting: error), privacy: .public)")
            actionNote = detailed(String(localized: "The action was not signed. Keep the watch on your wrist, then try again."), error)
        }
    }

    /// Cancels the action that waits for a device (DC20), on the watch's
    /// own engine: it sends the reverse once the outcome is known.
    func cancel(on device: String) async {
        guard onOwn, let id = state.devices.first(where: { $0.id == device })?.cancel else { return }
        do {
            let ok = try await approve(String(localized: "Sign the action with this watch's key"))
            guard ok else { throw WatchKey.Failure.notProtected }
            try await WatchEngine.shared.cancel(id)
        } catch {
            log.error("cancel failed: \(String(reflecting: error), privacy: .public)")
            actionDone = false
            actionNote = detailed(String(localized: "The action was not signed. Keep the watch on your wrist, then try again."), error)
        }
    }

    /// Closes an outcome of the watch's own engine for good.
    func dismiss(_ outcome: WatchState.Outcome) {
        Task { await WatchEngine.shared.dismiss(outcome.id) }
    }

    /// The counter of the last ask: the time in milliseconds, or one more
    /// than the last when the clock went back, so that each is higher than
    /// any before, also after the watch kept a new password.
    private static let counterKey = "watchNearCounter"

    private static func nextCounter() -> UInt64 {
        let last = UInt64(UserDefaults.standard.string(forKey: counterKey) ?? "") ?? 0
        let next = max(last + 1, UInt64(Date().timeIntervalSince1970 * 1000))
        UserDefaults.standard.set(String(next), forKey: counterKey)
        return next
    }

    /// The passcode check on screen, which another step waits for: a
    /// second check would cancel the first ("Canceled by another
    /// authentication").
    private var checking: Task<Bool, Error>?

    /// When the person last passed a check.
    private var approvedAt: Date?
    /// How long one check counts (D-156), as LiveGroup.authorizedFor on
    /// the iPhone and KEEP_SECS on computers: a step right after another
    /// asks no second time.
    static let approvalLasts: TimeInterval = 30

    /// The person's passcode for an action (D-156), good for the next ten
    /// seconds; a step that comes while a check is on screen takes that
    /// check's answer.
    private func approve(_ reason: String) async throws -> Bool {
        if let at = approvedAt, case let age = Date().timeIntervalSince(at), age >= 0, age < Self.approvalLasts {
            WatchEngine.shared.approve(until: at.addingTimeInterval(Self.approvalLasts))
            return true
        }
        if let pending = checking { return try await pending.value }
        let check = Task { @MainActor () throws -> Bool in
            try await LAContext().evaluatePolicy(.deviceOwnerAuthentication, localizedReason: reason)
        }
        checking = check
        defer { checking = nil }
        let ok = try await check.value
        if ok {
            approvedAt = Date()
            WatchEngine.shared.approve(until: Date().addingTimeInterval(Self.approvalLasts))
        }
        return ok
    }

    /// Asks the phone to run the action with its own key (D-145): the
    /// person enters the watch's passcode first, for each action as Face ID
    /// is asked on the phone for each, and the watch sends the password
    /// it keeps, which opens the phone's key for this action alone while
    /// the phone may be locked in a pocket.
    private func runNear(_ action: String, on device: String) async {
        acting = true
        actionNote = nil
        actionDone = false
        defer { acting = false }
        do {
            guard let p = WatchKey.password else { throw WatchKey.Failure.noKey }
            let ok = try await approve(String(localized: "Approve the action with this watch"))
            guard ok else { throw WatchKey.Failure.notProtected }
            let ask = WatchState.Near(action: action, device: device, counter: Self.nextCounter(), password: p.password)
            let reply = try await send([WatchState.nearKey: try JSONEncoder().encode(ask)])
            guard reply[WatchState.doneKey] as? Bool == true else {
                throw ActionFailure.refused(reply[WatchState.refusedKey] as? String ?? "")
            }
            actionDone = true
            actionNote = String(localized: "Done.")
        } catch ActionFailure.refused(let why) {
            actionNote = why.isEmpty ? String(localized: "The iPhone did not do it. Try again.") : why
        } catch let e as WatchKey.Failure {
            log.error("action not approved: \(String(reflecting: e), privacy: .public)")
            actionNote = detailed(String(localized: "The action was not approved. Keep the watch on your wrist, then try again."), e)
        } catch {
            log.error("action through the phone failed: \(String(reflecting: error), privacy: .public)")
            actionNote = detailed(String(localized: "The iPhone did not answer. Try again."), error)
        }
    }

    /// Asks the phone for one of WatchState.watchActions in the name of the
    /// watch's own key. The watch signs nothing: actions on other devices
    /// are not in the bus yet (docs/bus.md, "Not built"), and the phone's
    /// engine answers so.
    private func sign(_ action: String, on device: String) async {
        guard let a = admission else { return }
        acting = true
        actionNote = nil
        actionDone = false
        defer { acting = false }
        do {
            guard let key = try WatchKey.adminKey() else { throw WatchKey.Failure.noKey }
            let point = key.publicKey.x963Representation
            let reply = try await send([WatchState.signKey: try JSONEncoder().encode(WatchState.Sign(action: action, device: device, watch: a.device, key: point))])
            guard reply[WatchState.doneKey] as? Bool == true else {
                throw ActionFailure.refused(reply[WatchState.refusedKey] as? String ?? "")
            }
            actionDone = true
            actionNote = String(localized: "Done.")
            expect(action, on: device)
        } catch ActionFailure.refused(let why) {
            actionNote = why.isEmpty ? String(localized: "The iPhone did not do it. Try again.") : why
        } catch {
            log.error("watch action failed: \(String(reflecting: error), privacy: .public)")
            actionNote = detailed(String(localized: "The action was not signed. Keep the watch on your wrist, then try again."), error)
        }
    }

    /// The window the phone opened for the watch's Add a device (D-155),
    /// while it is open; what its end said.
    @Published private(set) var window: WatchState.Window?
    @Published private(set) var opening = false
    @Published private(set) var windowNote: String?
    @Published private(set) var windowJoined = false
    /// Whether the Add a device screen is still open: a window the phone
    /// opens after it closed is closed at once.
    private var windowWanted = false

    /// Asks the phone to open a window with its own key (D-155), after the
    /// watch's passcode, as for an action near the phone: the watch then
    /// shows the window's QR code and digits, which the new device scans or
    /// asks for, while the phone keeps the window open.
    func openWindow() async {
        guard window == nil, !opening else { return }
        windowWanted = true
        opening = true
        windowNote = nil
        windowJoined = false
        defer { opening = false }
        do {
            guard let p = WatchKey.password else { throw WatchKey.Failure.noKey }
            let ok = try await approve(String(localized: "Approve the action with this watch"))
            guard ok else { throw WatchKey.Failure.notProtected }
            let ask = WatchState.Near(action: WatchState.addDevice, device: "", counter: Self.nextCounter(), password: p.password)
            let reply = try await send([WatchState.windowKey: try JSONEncoder().encode(ask)])
            guard let d = reply[WatchState.windowKey] as? Data else {
                throw ActionFailure.refused(reply[WatchState.refusedKey] as? String ?? "")
            }
            window = try JSONDecoder().decode(WatchState.Window.self, from: d)
            if !windowWanted { closeWindow() }
        } catch ActionFailure.refused(let why) {
            windowNote = why.isEmpty ? String(localized: "The iPhone did not do it. Try again.") : why
        } catch let e as WatchKey.Failure {
            log.error("window not approved: \(String(reflecting: e), privacy: .public)")
            windowNote = detailed(String(localized: "The action was not approved. Keep the watch on your wrist, then try again."), e)
        } catch {
            log.error("window through the phone failed: \(String(reflecting: error), privacy: .public)")
            windowNote = detailed(String(localized: "The iPhone did not answer. Try again."), error)
        }
    }

    /// Closes the window when the screen closes; the phone closes it too
    /// when its time is up.
    func closeWindow() {
        windowWanted = false
        guard window != nil else { return }
        window = nil
        WCSession.default.sendMessage([WatchState.closeWindowKey: true], replyHandler: nil) { e in
            log.error("window not closed: \(String(reflecting: e), privacy: .public)")
        }
    }

    @Published private(set) var leaving = false
    @Published private(set) var leaveNote: String?

    /// Leaves the group (Leave the group on the watch): the phone removes
    /// the watch with its key, after the watch's passcode where the watch
    /// approves its actions, then the watch deletes its keys and can join
    /// again.
    func leave() async {
        guard let a = admission, !leaving else { return }
        leaving = true
        leaveNote = nil
        defer { leaving = false }
        if onOwn {
            // Without the iPhone: the watch says it left with its own key
            // (D-153), and every device drops it from its list.
            do {
                try await WatchEngine.shared.leave()
                WatchKey.forget()
                WatchKey.forgetPassword()
                admission = nil
                log.notice("the watch left the group on its own network: its keys are deleted")
            } catch {
                log.error("leaving on the watch's own engine failed: \(String(reflecting: error), privacy: .public)")
                leaveNote = detailed(String(localized: "Something went wrong. Try again."), error)
            }
            return
        }
        do {
            var password: Data?
            if let p = WatchKey.password {
                let ok = try await approve(String(localized: "Approve the action with this watch"))
                guard ok else { throw WatchKey.Failure.notProtected }
                password = p.password
            }
            let ask = WatchState.Leave(device: a.device, counter: Self.nextCounter(), password: password)
            let reply = try await send([WatchState.leaveKey: try JSONEncoder().encode(ask)])
            guard reply[WatchState.doneKey] as? Bool == true else {
                throw ActionFailure.refused(reply[WatchState.refusedKey] as? String ?? "")
            }
            WatchKey.forget()
            WatchKey.forgetPassword()
            admission = nil
            log.notice("the watch left the group: its keys are deleted")
        } catch ActionFailure.refused(let why) {
            leaveNote = why.isEmpty ? String(localized: "The iPhone did not do it. Try again.") : why
        } catch {
            log.error("leaving failed: \(String(reflecting: error), privacy: .public)")
            leaveNote = detailed(String(localized: "The iPhone did not answer. Try again."), error)
        }
    }

    /// What the phone tells without asking: the end of the window.
    fileprivate func told(_ message: [String: Any]) {
        guard let name = message[WatchState.windowEndKey] as? String else { return }
        window = nil
        if name.isEmpty {
            windowNote = message[WatchState.refusedKey] as? String ?? String(localized: "The iPhone did not do it. Try again.")
        } else {
            windowJoined = true
            windowNote = String(localized: "\(name) joined the group.")
        }
    }

    /// The message, with the error under it while the phone shows error
    /// details (its Settings' switch, on by default in a debug build).
    private func detailed(_ message: String, _ error: Error) -> String {
        state.details == true ? message + "\n" + String(reflecting: error) : message
    }

    private func send(_ message: [String: Any], lookingFor: Duration = .seconds(10)) async throws -> [String: Any] {
        nonisolated(unsafe) let m = message
        let end = ContinuousClock.now + lookingFor
        while true {
            do {
                return try await withCheckedThrowingContinuation { (c: CheckedContinuation<[String: Any], Error>) in
                    WCSession.default.sendMessage(m, replyHandler: { reply in
                        nonisolated(unsafe) let r = reply
                        c.resume(returning: r)
                    }, errorHandler: { c.resume(throwing: $0) })
                }
            } catch let e as WCError where e.code == .notReachable && ContinuousClock.now < end {
                // The link comes and goes: the phone is looked for a while.
                log.notice("the iPhone is out of reach; trying again")
                try await Task.sleep(for: .milliseconds(500))
            }
        }
    }

    override init() {
        super.init()
        #if DEBUG
        // The made-up group for the App Store's screenshots, as the phone's
        // -showcase (docs/testing.md): nothing is asked of a phone.
        if ProcessInfo.processInfo.arguments.contains("-showcase") {
            state = Self.showcase
            admission = .init(device: "wrist", group: "showcase")
            reachable = true
            return
        }
        #endif
        WatchEngine.shared.changed = { [weak self] in self?.engineChanged() }
        guard WCSession.isSupported() else { return }
        WCSession.default.delegate = self
        WCSession.default.activate()
    }

    /// Turns the phone's sync over the internet on or off, as its globe does.
    func setAway(_ on: Bool) { ask(WatchState.awayKey, on) }

    /// Turns CBB on the phone on or off, as its power button does.
    func setSync(_ on: Bool) { ask(WatchState.syncKey, on) }

    /// Asks the phone to turn a switch, and takes its new state. Out of
    /// the iPhone's reach the switch waits: the system keeps it
    /// (`transferUserInfo`) and hands it to the iPhone once it is in reach,
    /// and the watch says only that it goes later.
    private func ask(_ key: String, _ on: Bool) {
        let session = WCSession.default
        guard session.isReachable else {
            later(key, on)
            return
        }
        switching = true
        note = nil
        session.sendMessage([key: on], replyHandler: { reply in
            let s = WatchState(reply)
            Task { @MainActor in
                if let s {
                    self.show(s)
                    self.forgetIfLeft(s)
                }
                self.switching = false
            }
        }, errorHandler: { error in
            log.error("\(key, privacy: .public) not switched now, kept for later: \(String(reflecting: error), privacy: .public)")
            Task { @MainActor in
                self.switching = false
                self.later(key, on)
            }
        })
    }

    /// Keeps a switch for the iPhone until it is in reach: the last turn of
    /// a switch replaces one still waiting; the page shows it turned.
    private func later(_ key: String, _ on: Bool) {
        let session = WCSession.default
        guard session.activationState == .activated else {
            note = String(localized: "Open CBB on the iPhone, then try again.")
            return
        }
        for t in session.outstandingUserInfoTransfers where t.userInfo[key] != nil { t.cancel() }
        session.transferUserInfo([key: on])
        if key == WatchState.syncKey { state.sync = on }
        if key == WatchState.awayKey { state.away = on ? .waiting : .off }
        note = String(localized: "No network: it goes as soon as there is one.")
    }

    /// The code the Join a group screen shows (D-155): one nonce until the
    /// watch is in a group or 10 minutes pass, so that the screen drawn
    /// again as the phone's state comes shows the same code the phone may
    /// have scanned a moment before.
    @Published private(set) var joinCode: WatchState.JoinCode?
    private var joinCodeMade = Date.distantPast

    /// Shows the Join a group screen's code, a new one only when there is
    /// none or it is older than 10 minutes.
    func showJoinCode() {
        if joinCode != nil, Date().timeIntervalSince(joinCodeMade) < 600 { return }
        joinCodeMade = Date()
        var nonce = [UInt8](repeating: 0, count: 16)
        guard SecRandomCopyBytes(kSecRandomDefault, nonce.count, &nonce) == errSecSuccess else { return }
        joinCode = WatchState.JoinCode(name: WKInterfaceDevice.current().name,
                                       nonce: nonce.map { String(format: "%02x", $0) }.joined())
    }

    /// Says hello to the iPhone every two seconds while the Join a group
    /// screen shows the code, until the screen goes: a message from the
    /// watch wakes the iPhone's app and keeps the link awake, so that the
    /// iPhone that scans the code reaches this watch at once.
    func helloWhileShowing() async {
        showJoinCode()
        while !Task.isCancelled, joinCode != nil {
            let session = WCSession.default
            if session.activationState == .activated, session.isReachable {
                var hello: [String: Any] = [WatchState.helloKey: true]
                if let code = joinCode { hello[WatchState.shownKey] = code.text }
                session.sendMessage(hello, replyHandler: nil) { e in
                    log.debug("hello to the iPhone: \(String(reflecting: e), privacy: .public)")
                }
            } else {
                log.info("the iPhone is not reachable while the code shows (session \(session.activationState.rawValue, privacy: .public))")
            }
            try? await Task.sleep(for: .seconds(2))
        }
    }

    /// Answers the root phone: a new key for the group, or the watch's
    /// place in the group once it is in. An ask with the nonce of a scanned
    /// code is answered only while this watch shows that code (D-155).
    fileprivate func answer(_ message: [String: Any]) -> [String: Any] {
        let renew = message[WatchState.renewKey] as? String
        if let code = message[WatchState.codeKey] as? String, code != joinCode?.nonce {
            log.error("asked with a code this watch does not show (shows one: \(self.joinCode != nil, privacy: .public))")
            return [WatchState.refusedKey: WatchState.notThisWatch]
        }
        if message[WatchState.certifyKey] != nil || renew != nil {
            do {
                let name = WKInterfaceDevice.current().name
                let r = try renew.map { try WatchKey.renew(device: $0, name: name) } ?? WatchKey.request(name: name)
                return [WatchState.requestKey: try JSONEncoder().encode(r)]
            } catch let e as WatchKey.Failure where e == .notProtected {
                return [WatchState.refusedKey: WatchState.notProtected]
            } catch let e as WatchKey.Failure where e == .noSecureEnclave {
                return [WatchState.refusedKey: WatchState.noSecureEnclave]
            } catch {
                log.error("no admin key made: \(String(reflecting: error), privacy: .public)")
                return [WatchState.refusedKey: String(reflecting: error)]
            }
        }
        if let d = message[WatchState.passwordKey] as? Data {
            do {
                try WatchKey.keepPassword(try JSONDecoder().decode(WatchState.Password.self, from: d))
                objectWillChange.send()
                return [WatchState.passwordKey: true]
            } catch {
                log.error("password not kept: \(String(reflecting: error), privacy: .public)")
                return [WatchState.refusedKey: String(reflecting: error)]
            }
        }
        if message[WatchState.forgetKey] != nil {
            WatchKey.forgetPassword()
            objectWillChange.send()
            return [WatchState.forgetKey: true]
        }
        if let d = message[WatchState.admittedKey] as? Data {
            do {
                try WatchKey.admit(try JSONDecoder().decode(WatchState.Admission.self, from: d))
                admission = WatchKey.admission
                joinCode = nil
                return [WatchState.admittedKey: true]
            } catch {
                log.error("admission not kept: \(String(reflecting: error), privacy: .public)")
                return [WatchState.refusedKey: String(reflecting: error)]
            }
        }
        return [:]
    }

    private func take(_ context: [String: Any]) {
        // The watch's own engine is newer than what the phone said last.
        if onOwn { return }
        if let s = WatchState(context) {
            show(s)
            forgetIfLeft(s)
        }
    }

    /// Shows the phone's state, with who is online as the watch knows it.
    private func show(_ s: WatchState) {
        var s = s
        s.mark(own: admission?.device, reachable: reachable)
        state = s
    }

    /// Tells the phone, in the watch's own context, the watch's device ID
    /// in the group, so that the phone shows the watch online while the two
    /// reach each other (host.near).
    func tellDevice() {
        let session = WCSession.default
        guard session.activationState == .activated else { return }
        do {
            try session.updateApplicationContext(admission.map { [WatchState.deviceKey: $0.device] } ?? [:])
        } catch {
            log.error("device ID not told: \(String(reflecting: error), privacy: .public)")
        }
    }

    /// Forgets the key once the phone is in no group or in another one
    /// than the root added the watch to: the phone left its group (D-83),
    /// and the key signs for nothing any more.
    private func forgetIfLeft(_ s: WatchState) {
        if let p = WatchKey.password, !s.hasGroup || (s.group != nil && !(s.group ?? "").hasPrefix(p.group)) {
            WatchKey.forgetPassword()
            log.notice("the phone left the group: the password of its key is deleted")
        }
        // A watch added before 0.7 kept the group's tag, the start of its ID.
        guard let a = admission, !s.hasGroup || (s.group != nil && !(s.group ?? "").hasPrefix(a.group)) else { return }
        WatchKey.forget()
        admission = nil
        log.notice("the phone left the group: the watch's key is deleted")
    }
}

#if DEBUG
extension WatchModel {
    /// The phone's -showcase group as the watch lists it.
    static var showcase: WatchState {
        var s = WatchState()
        s.hasGroup = true
        s.group = "showcase"
        s.devices = [
            .init(id: "ewok-iphone", name: "ewok-iphone", symbol: "iphone", online: true, phone: true, role: "root"),
            .init(id: "mac", name: "studio-mac", symbol: "laptopcomputer", online: true, can: ["mute", "freeze"], role: "admin", hub: true),
            .init(id: "thinkpad", name: "thinkpad", symbol: "laptopcomputer", online: true, can: ["remove", "mute", "make_hub"]),
            .init(id: "win", name: "win-desk", symbol: "desktopcomputer", online: false),
            .init(id: "family", name: "iphone", symbol: "iphone", online: true, can: ["mute", "freeze"], role: "admin"),
            .init(id: "wrist", name: "apple-watch", symbol: "applewatch", online: true, role: "admin"),
            .init(id: "deck", name: "steamdeck", symbol: "gamecontroller", online: false, role: "admin", frozen: true),
            .init(id: "pi", name: "pi4", symbol: "cpu", online: true),
        ]
        s.away = .connected
        s.sync = true
        return s
    }
}
#endif

extension WatchModel: WCSessionDelegate {
    nonisolated func session(_ session: WCSession, activationDidCompleteWith state: WCSessionActivationState, error: Error?) {
        if let error { log.error("watch session: \(String(reflecting: error), privacy: .public)") }
        let context = session.receivedApplicationContext, reachable = session.isReachable
        nonisolated(unsafe) let c = context
        Task { @MainActor in
            self.take(c)
            self.reachable = reachable
            self.tellDevice()
        }
    }

    nonisolated func session(_ session: WCSession, didReceiveApplicationContext context: [String: Any]) {
        nonisolated(unsafe) let c = context
        Task { @MainActor in self.take(c) }
    }

    nonisolated func session(_ session: WCSession, didReceiveMessage message: [String: Any], replyHandler: @escaping ([String: Any]) -> Void) {
        nonisolated(unsafe) let m = message, reply = replyHandler
        Task { @MainActor in reply(self.answer(m)) }
    }

    nonisolated func session(_ session: WCSession, didReceiveMessage message: [String: Any]) {
        nonisolated(unsafe) let m = message
        Task { @MainActor in self.told(m) }
    }

    nonisolated func sessionReachabilityDidChange(_ session: WCSession) {
        let reachable = session.isReachable
        Task { @MainActor in self.reachable = reachable }
    }
}
