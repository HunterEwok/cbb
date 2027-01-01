// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CBBScreens
import Foundation
import LocalAuthentication
import os
import Security
import WatchConnectivity
import WatchKit

private let log = Logger(subsystem: "tools.cbb.watch", category: "watch")

/// The group as the phone last told it, or as the watch's own engine keeps
/// it while the iPhone is out of reach or in another group, and the away
/// switch, which asks the phone; and the code by which the iPhone lets the
/// watch into the group.
@MainActor
final class WatchModel: NSObject, ObservableObject {
    @Published private(set) var state = WatchState()
    /// Whether the phone answers now; the state may be old without it.
    @Published private(set) var reachable = false {
        didSet {
            if !reachable { WatchEngine.shared.wire?.lost() }
            WatchEngine.shared.follow(reachable: reachable)
            draw()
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
        guard session.activationState == .activated, session.isReachable else { return }
        session.sendMessage([WatchState.refreshKey: true], replyHandler: { reply in
            nonisolated(unsafe) let r = reply
            Task { @MainActor in self.take(r) }
        }, errorHandler: { error in
            log.error("the iPhone did not say its state: \(String(reflecting: error), privacy: .public)")
        })
    }
    /// The person's switch for the watch's own network.
    @Published private(set) var ownNetwork = WatchEngine.ownNetwork
    /// Whether the screens draw the state of the watch's own engine, and the
    /// actions go to it, not to the iPhone.
    @Published private(set) var onOwn = false
    /// How the watch's own engine reaches the group, while it is drawn.
    @Published private(set) var ownAway: WatchState.Away?
    /// This watch's device ID in its group; nil in none.
    @Published private(set) var me: String? {
        didSet { if me != oldValue { tellDevice() } }
    }
    /// What the phone said last.
    private var phone = WatchState()
    /// The made-up group shows, and no engine runs.
    private var showcased = false

    /// Takes what the watch's own engine says.
    private func engineChanged() {
        let engine = WatchEngine.shared
        me = engine.me
        joinCode = engine.code
        joinNote = engine.joinProblem.map { detailed(String(localized: "Something went wrong. Try again."), $0) }
        invitation = engine.invitation
        engine.follow(reachable: reachable)
        draw()
    }

    /// Draws the phone's state while the two are in one group and reach each
    /// other, else the watch's own. With its own network off the watch has
    /// nothing newer than what the phone said last.
    private func draw() {
        let engine = WatchEngine.shared
        let together = phone.hasGroup && phone.group == engine.group
        if let app = engine.app, engine.running, !together || (!reachable && ownNetwork) {
            var own = Self.own(app, engine.group)
            (own.details, own.theme, own.dark) = (phone.details, phone.theme, phone.dark)
            own.why = engine.reasons
            (onOwn, state) = (true, own)
            ownAway = switch ServerLink.status(app.internet) {
            case .off: .off
            case .connecting: .connecting
            case .connected: .connected
            }
            return
        }
        var s = phone
        s.mark(own: me, reachable: reachable)
        (onOwn, ownAway, state) = (false, nil, s)
    }

    /// The engine's app state as the watch lists it (docs/api.md, "The
    /// app's state"): what may be pressed on each device as the engine
    /// says, what waits and may be cancelled, and the outcomes of actions
    /// that did not go through.
    static func own(_ s: Cbb_Api_V1_AppState, _ group: String?) -> WatchState {
        var w = WatchState()
        w.hasGroup = s.hasGroup
        w.group = s.hasGroup ? group : nil
        let can = Dictionary(s.can.devices.map { ($0.device.hex, $0.actions.filter(\.allowed).map(\.action)) },
                             uniquingKeysWith: { a, _ in a })
        w.devices = s.devices.filter { !$0.unlisted }.map { d in
            let id = d.id.hex
            var x = WatchState.Device(id: id, name: d.displayName.isEmpty ? d.name : d.displayName,
                                      symbol: symbol(d), online: d.self_p || d.online)
            x.role = d.root ? "root" : d.admin ? "admin" : nil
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
        draw()
    }
    @Published private(set) var switching = false
    /// What the last switch said, when it failed.
    @Published private(set) var note: String?
    /// Whether an action is on its way, and what the last one said.
    @Published private(set) var acting = false
    @Published private(set) var actionNote: String?
    @Published private(set) var actionDone = false

    enum ActionFailure: Error {
        case refused(String)
    }

    /// Whether the watch keeps the password of its phone's key for the
    /// group the phone is in, and the phone answers.
    var approves: Bool { reachable && keepsPassword }

    /// Whether the watch keeps the password of its phone's key for this
    /// group, whether the phone answers this moment or not: the
    /// link comes and goes, and an action waits for it (send).
    var keepsPassword: Bool {
        guard let p = WatchKey.password else { return false }
        return state.group == p.group
    }

    /// Whether the device still waits for an action, as the state says.
    func waits(_ id: String) -> Bool {
        state.devices.first { $0.id == id }?.waits == true
    }

    /// What the watch offers on a device's card, in a steady order: near
    /// its phone, what the phone does with its own key.
    func actions(_ d: WatchState.Device) -> [String] {
        // The watch's own engine says what its rights let it press.
        if onOwn { return Self.order.filter { (d.can ?? []).contains($0) } }
        let near = keepsPassword ? Set(d.near ?? []).intersection(WatchState.nearActions) : []
        return Self.order.filter { near.contains($0) }
    }

    private static let order = ["make_admin", "take_admin", "mute", "unmute", "remove"]

    /// Runs an action from a device's card: through the phone near it with
    /// the phone's key when the phone offers it.
    func run(_ action: String, on device: String) async {
        let d = state.devices.first { $0.id == device }
        if onOwn {
            await runOwn(action, on: device)
        } else if keepsPassword, d?.near?.contains(action) == true {
            await runNear(action, on: device)
        } else {
            // The phone's own card does it.
            actionDone = false
            actionNote = String(localized: "The iPhone cannot do that now.")
        }
    }

    /// Runs an action on the watch's own engine while the iPhone is out of
    /// reach, after the watch's passcode; what waits shows from the engine's
    /// state.
    private func runOwn(_ action: String, on device: String) async {
        acting = true
        actionNote = nil
        actionDone = false
        defer { acting = false }
        do {
            let ok = try await approve(String(localized: "Approve the action with this watch"))
            guard ok else { throw WatchKey.Failure.notProtected }
            try await WatchEngine.shared.act(action, on: device)
            actionDone = true
            actionNote = String(localized: "Done.")
        } catch WatchEngine.Failure.refused(let why) {
            let name = state.devices.first { $0.id == device }?.name ?? ""
            actionNote = detailed(String(localized: "\(name) refused it."), ActionFailure.refused(why))
        } catch WatchEngine.Failure.notReached {
            actionNote = detailed(
                String(localized: "The device is not connected. Try again when it shows as connected."), WatchEngine.Failure.notReached)
        } catch {
            log.error("action on the watch's own engine failed: \(String(reflecting: error), privacy: .public)")
            actionNote = detailed(String(localized: "The action was not approved. Keep the watch on your wrist, then try again."), error)
        }
    }

    /// Cancels the action that waits for a device (DC20), on the watch's
    /// own engine: it sends the reverse once the outcome is known.
    func cancel(on device: String) async {
        guard onOwn, let id = state.devices.first(where: { $0.id == device })?.cancel else { return }
        do {
            let ok = try await approve(String(localized: "Approve the action with this watch"))
            guard ok else { throw WatchKey.Failure.notProtected }
            try await WatchEngine.shared.cancel(id)
        } catch {
            log.error("cancel failed: \(String(reflecting: error), privacy: .public)")
            actionDone = false
            actionNote = detailed(String(localized: "The action was not approved. Keep the watch on your wrist, then try again."), error)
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
    /// How long one check counts, as LiveGroup.authorizedFor on
    /// the iPhone and KEEP_SECS on computers: a step right after another
    /// asks no second time.
    static let approvalLasts: TimeInterval = 30

    /// The person's passcode for an action, good for the next ten
    /// seconds; a step that comes while a check is on screen takes that
    /// check's answer.
    private func approve(_ reason: String) async throws -> Bool {
        if let at = approvedAt, case let age = Date().timeIntervalSince(at), age >= 0, age < Self.approvalLasts {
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
        }
        return ok
    }

    /// Asks the phone to run the action with its own key: the person enters
    /// the watch's passcode first, for each action as Face ID is asked on
    /// the phone for each, and the watch sends the password it keeps, which
    /// opens the phone's key for this action alone while the phone may be
    /// locked in a pocket.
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

    /// The window the phone opened for the watch's Add a device, while it is
    /// open; what its end said.
    @Published private(set) var window: WatchState.Window?
    @Published private(set) var opening = false
    @Published private(set) var windowNote: String?
    @Published private(set) var windowJoined = false
    /// The device that came, until the person answers.
    @Published private(set) var windowAsks: String?
    /// What that device says about itself.
    @Published private(set) var windowSays = DeviceSays(kind: .unspecified, key: .unspecified)
    /// Whether the Add a device screen is still open: a window the phone
    /// opens after it closed is closed at once.
    private var windowWanted = false

    /// Asks the phone to open a window with its own key, after the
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

    /// Lets the device that came into the group.
    func letIn() {
        guard windowAsks != nil else { return }
        windowAsks = nil
        opening = true
        WCSession.default.sendMessage([WatchState.windowYesKey: true], replyHandler: nil) { e in
            log.error("the yes did not reach the iPhone: \(String(reflecting: e), privacy: .public)")
            Task { @MainActor in self.windowNote = self.detailed(String(localized: "The iPhone did not answer. Try again."), e) }
        }
    }

    /// Closes the window when the screen closes; the phone closes it too
    /// when its time is up.
    func closeWindow() {
        windowWanted = false
        windowAsks = nil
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
    /// approves its actions, then the watch deletes its key and can join
    /// again.
    func leave() async {
        guard let me, !leaving else { return }
        leaving = true
        leaveNote = nil
        defer { leaving = false }
        if onOwn {
            // Without the iPhone: the watch says it left with its own key,
            // and every device drops it from its list.
            do {
                try await WatchEngine.shared.leave()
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
            let ask = WatchState.Leave(device: me, counter: Self.nextCounter(), password: password)
            let reply = try await send([WatchState.leaveKey: try JSONEncoder().encode(ask)])
            guard reply[WatchState.doneKey] as? Bool == true else {
                throw ActionFailure.refused(reply[WatchState.refusedKey] as? String ?? "")
            }
            WatchEngine.shared.forget()
        } catch ActionFailure.refused(let why) {
            leaveNote = why.isEmpty ? String(localized: "The iPhone did not do it. Try again.") : why
        } catch {
            log.error("leaving failed: \(String(reflecting: error), privacy: .public)")
            leaveNote = detailed(String(localized: "The iPhone did not answer. Try again."), error)
        }
    }

    /// What the phone tells without asking: the end of the window.
    fileprivate func told(_ message: [String: Any]) {
        if let name = message[WatchState.windowAskKey] as? String {
            windowAsks = name
            windowSays = DeviceSays(kind: (message[WatchState.windowKindKey] as? Int).flatMap(Cbb_Api_V1_DeviceKind.init) ?? .unspecified,
                                    key: (message[WatchState.windowLevelKey] as? Int).flatMap(Cbb_Api_V1_KeyLevel.init) ?? .unspecified)
        }
        guard let name = message[WatchState.windowEndKey] as? String else { return }
        (window, windowAsks, opening) = (nil, nil, false)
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
            (phone, showcased) = (Self.showcase, true)
            me = "wrist"
            reachable = true
            return
        }
        #endif
        WatchEngine.shared.changed = { [weak self] in self?.engineChanged() }
        WatchEngine.shared.onScreen(true)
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
                if let s { self.take(s) }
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
        if key == WatchState.syncKey { phone.sync = on }
        if key == WatchState.awayKey { phone.away = on ? .connecting : .off }
        draw()
        note = String(localized: "No network: it goes as soon as there is one.")
    }

    /// The app is on the screen or left it.
    func onScreen(_ on: Bool) {
        if showcased { return }
        WatchEngine.shared.onScreen(on)
        if on { refresh() }
    }

    /// The code the Join a group screen shows: one until the iPhone took it
    /// or its five minutes are over.
    @Published private(set) var joinCode: WatchState.JoinCode?
    /// Why there is none, or why the last joining did not end in a group.
    @Published private(set) var joinNote: String?

    /// Shows the Join a group screen's code, a new one only when there is
    /// none.
    private func showJoinCode() {
        guard joinCode == nil, invitation == nil, me == nil else { return }
        do {
            let note = joinNote
            joinCode = try WatchEngine.shared.join()
            joinNote = note
        } catch WatchKey.Failure.notProtected {
            joinNote = String(localized: "The watch needs a passcode and wrist detection, and must be on your wrist. Turn them on in the Watch app on the iPhone.")
        } catch WatchEngine.Failure.invited {
            // The iPhone hands an invitation over at this moment.
        } catch {
            log.error("no code to join by: \(String(reflecting: error), privacy: .public)")
            joinNote = detailed(String(localized: "Something went wrong. Try again."), error)
        }
    }

    /// The Join a group screen went: its code is of no more use.
    func leaveJoinCode() {
        joins = false
        WatchEngine.shared.closeJoin()
        WatchEngine.shared.closeInvitation()
        (joinCode, joinNote) = (nil, nil)
    }

    /// Whether the Join a group screen is open, which shows an invitation too.
    private var joins = false
    /// The invitation that the person opened on the iPhone, as the shared
    /// logic has its screen (docs/scenario.md, JI).
    @Published private(set) var invitation: SharedScreen?

    /// Why that screen's last step did not work.
    var invitationNote: String? {
        guard let s = invitation, s.hasProblem else { return nil }
        let why = ApiFailure(s.problem)
        return detailed(joiningText(why, .main) ?? String(localized: "Something went wrong. Try again."), why)
    }

    func press(_ button: String) { WatchEngine.shared.press(button) }

    /// Takes an invitation from the iPhone while Join a group is open: the
    /// person looks at the watch then, and answers there.
    fileprivate func invited(_ text: String) async -> [String: Any] {
        if me != nil { return [WatchState.refusedKey: WatchState.hasGroupOfItsOwn] }
        guard joins else { return [WatchState.refusedKey: WatchState.notJoining] }
        do {
            try await WatchEngine.shared.invited(text)
            return [WatchState.doneKey: true]
        } catch WatchKey.Failure.notProtected {
            return [WatchState.refusedKey: WatchState.notProtected]
        } catch WatchEngine.Failure.inGroup {
            return [WatchState.refusedKey: WatchState.hasGroupOfItsOwn]
        } catch {
            log.error("the invitation is not taken: \(String(reflecting: error), privacy: .public)")
            return [WatchState.refusedKey: String(reflecting: error)]
        }
    }

    /// Says hello to the iPhone every two seconds while the Join a group
    /// screen shows the code, until the screen goes: a message from the
    /// watch wakes the iPhone's app and keeps the link awake, so that the
    /// iPhone that scans the code reaches this watch at once.
    func helloWhileShowing() async {
        joins = true
        while !Task.isCancelled, me == nil {
            // Also the next one, once the last is over.
            showJoinCode()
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

    /// Answers the phone: the code by which it lets this watch in, and the
    /// password of its key. A code that the person read elsewhere is another
    /// watch's.
    fileprivate func answer(_ message: [String: Any]) -> [String: Any] {
        if let read = message[WatchState.codeKey] as? String {
            if !read.isEmpty, read != joinCode?.text {
                log.error("asked for a code this watch does not show (shows one: \(self.joinCode != nil, privacy: .public))")
                return [WatchState.refusedKey: WatchState.notThisWatch]
            }
            do {
                return [WatchState.shownKey: try WatchEngine.shared.join().text]
            } catch WatchKey.Failure.notProtected {
                return [WatchState.refusedKey: WatchState.notProtected]
            } catch WatchEngine.Failure.inGroup {
                return [WatchState.refusedKey: WatchState.hasGroupOfItsOwn]
            } catch {
                log.error("no code for the iPhone: \(String(reflecting: error), privacy: .public)")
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
        return [:]
    }

    private func take(_ context: [String: Any]) {
        if let s = WatchState(context) { take(s) }
    }

    private func take(_ s: WatchState) {
        phone = s
        forgetIfLeft(s)
        // The two are in one group: the iPhone's switch is for both.
        if let away = s.away, let group = s.group, group == WatchEngine.shared.group {
            WatchEngine.internet = away != .off
            WatchEngine.shared.follow(reachable: reachable)
        }
        draw()
    }

    /// Tells the phone, in the watch's own context, the watch's device ID
    /// in the group, so that the phone shows the watch online while the two
    /// reach each other (host.near).
    func tellDevice() {
        let session = WCSession.default
        guard session.activationState == .activated else { return }
        do {
            try session.updateApplicationContext(me.map { [WatchState.deviceKey: $0] } ?? [:])
        } catch {
            log.error("device ID not told: \(String(reflecting: error), privacy: .public)")
        }
    }

    /// Forgets the password of the phone's key once the phone is in no group
    /// or in another one: that key signs for nothing any more. The watch
    /// stays in its group.
    private func forgetIfLeft(_ s: WatchState) {
        guard let p = WatchKey.password, s.group != p.group else { return }
        WatchKey.forgetPassword()
        log.notice("the phone left the group: the password of its key is deleted")
    }
}

#if DEBUG
extension WatchModel {
    /// The phone's -showcase group as the watch lists it, in the state of
    /// the connection mark that -showcaseConnection names.
    static var showcase: WatchState {
        var s = WatchState()
        s.hasGroup = true
        s.group = "showcase"
        s.devices = [
            .init(id: "ewok-iphone", name: "ewok-iphone", symbol: "iphone", online: true, phone: true, role: "root"),
            .init(id: "mac", name: "studio-mac", symbol: "laptopcomputer", online: true, can: ["mute", "take_admin"], role: "admin"),
            .init(id: "thinkpad", name: "thinkpad", symbol: "laptopcomputer", online: true, can: ["remove", "mute"]),
            .init(id: "win", name: "win-desk", symbol: "desktopcomputer", online: false),
            .init(id: "family", name: "iphone", symbol: "iphone", online: true, can: ["mute", "take_admin"], role: "admin"),
            .init(id: "wrist", name: "apple-watch", symbol: "applewatch", online: true, role: "admin"),
            .init(id: "deck", name: "steamdeck", symbol: "gamecontroller", online: false, role: "admin"),
            .init(id: "pi", name: "pi4", symbol: "cpu", online: true),
        ]
        let connection = UserDefaults.standard.string(forKey: "showcaseConnection").flatMap(Connection.init) ?? .good
        s.away = connection == .local ? .off : .connected
        s.sync = connection != .off
        s.why = connection == .trouble ? [WhyReason(code: "clock_off", level: "warn")] : []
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
        Task { @MainActor in
            if WatchWire.takes(m, WatchEngine.shared.wire, reply) { return }
            if let text = m[WatchState.invitationKey] as? String {
                reply(await self.invited(text))
                return
            }
            reply(self.answer(m))
        }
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
