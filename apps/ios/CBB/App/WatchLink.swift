// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CBBScreens
import Foundation
import os
import UIKit
import WatchConnectivity

private let log = Logger(subsystem: "tools.cbb", category: "watch")

/// The phone's side of the Apple Watch app: it hands the watch the group as
/// the app sees it, and turns sync over the internet on or off when the watch
/// asks (docs/apps.md, Apple Watch); and it carries the connection of the two
/// engines, over which the watch joins the group and stays in it
/// (docs/bus.md, "Over the app").
@MainActor
final class WatchLink: NSObject {
    static let shared = WatchLink()

    private var session: WCSession? { WCSession.isSupported() ? WCSession.default : nil }
    private var last: WatchState?
    /// The background tasks of the actions the watch asked with the phone's
    /// key.
    private var nearTasks: Set<UIBackgroundTaskIdentifier> = []
    /// The window the watch asked for, while it is open.
    private var windowTask: Task<Void, Never>?
    /// The paired watch's device ID in the group, as its own context says.
    private var watchDevice: String?
    /// The code the paired watch shows now, as its hello said: its eight
    /// digits typed on Add a device stand for scanning it.
    private var shownCode: WatchState.JoinCode?
    /// Keeps a connection open while the watch is in reach.
    private var carrying: Task<Void, Never>?
    /// What the connection is for, and the pause before the next one.
    private var carried: Dials?, pausing: Task<Void, Never>?

    /// Starts the session once; a phone without a paired watch has nothing
    /// to send to.
    func start() {
        guard let session, session.delegate == nil else { return }
        session.delegate = self
        session.activate()
    }

    /// Sends the state when it changed and a watch app is there to read it.
    func update(_ model: AppModel) {
        start()
        let state = Self.state(model)
        // A group the engine started again knows no near devices yet.
        if state.group != last?.group { reportNear(model) }
        carry()
        guard state != last, let session, session.activationState == .activated, session.isWatchAppInstalled else { return }
        do {
            try session.updateApplicationContext(state.data)
            last = state
        } catch {
            log.error("watch not updated: \(String(reflecting: error), privacy: .public)")
        }
    }

    enum Failure: Error {
        /// No paired watch with the app open.
        case notReachable
        /// The watch has no passcode, or its wrist detection is off.
        case notProtected
        /// The watch shows another code than the person read: that is another
        /// watch than this iPhone's own.
        case notThisWatch
        /// The watch is in a group already.
        case hasGroup
        /// The watch's Join a group is not open.
        case notJoining
        case refused(String)
    }

    /// Whether a paired watch has the app.
    var watchApp: Bool {
        guard let session, session.activationState == .activated else { return false }
        return session.isPaired && session.isWatchAppInstalled
    }

    /// The code of a watch that `text` is, or the one the paired watch shows
    /// with these eight digits; nil for any other code.
    func joinCode(named text: String) -> WatchState.JoinCode? {
        if let code = WatchState.JoinCode(text) { return code }
        return shownCode.flatMap { $0.isNamed(by: text) ? $0 : nil }
    }

    /// Asks the watch, whose app must be open, for its code. With `shown`,
    /// what the person read on a watch, it says so when that is another one's.
    func joinCode(_ shown: WatchState.JoinCode? = nil) async throws -> WatchState.JoinCode {
        // It is looked for for a while, so that a moment when it is out of
        // reach fails nothing.
        let reply = try await send([WatchState.codeKey: shown?.text ?? ""], lookingFor: Self.looking)
        if let code = (reply[WatchState.shownKey] as? String).flatMap(WatchState.JoinCode.init) { return code }
        throw Self.refusal(reply)
    }

    private static func refusal(_ reply: [String: Any]) -> Failure {
        switch reply[WatchState.refusedKey] as? String {
        case WatchState.notProtected: .notProtected
        case WatchState.notThisWatch: .notThisWatch
        case WatchState.hasGroupOfItsOwn: .hasGroup
        case WatchState.notJoining: .notJoining
        case let why: .refused(why ?? "")
        }
    }

    /// Hands the watch an invitation that the person opened on this iPhone,
    /// which is in the group itself (docs/apps.md, "Apple Watch").
    func invite(_ text: String) async throws {
        let reply = try await send([WatchState.invitationKey: text])
        guard reply[WatchState.doneKey] as? Bool == true else { throw Self.refusal(reply) }
    }

    /// Whether the paired watch has the app and is in no group yet.
    var watchOutside: Bool { watchApp && watchDevice == nil }

    private typealias Dials = Cbb_Api_V1_HostWireOpen.Dials

    /// What a connection with the watch is good for at this moment: to let it in, while Add a
    /// device waits for it, or to one device of the group; nil for none.
    private var dials: Dials? {
        guard let session, session.activationState == .activated, session.isReachable else { return nil }
        let model = AppModel.shared
        if model.screens.screens[Screens.AD.name]?.joining.carries == true { return .new }
        return model.devices.contains { $0.id == watchDevice } ? .group : nil
    }

    /// Opens the connection with the watch, and the next one when it ends,
    /// while there is a reason for one. Called whenever that may have changed.
    func carry() {
        let now = dials
        if now != carried {
            // The connection by which the watch came in goes on as one of the group's.
            if !(carried == .new && now == .group) { AppModel.shared.group.watchWire?.lost() }
            carried = now
            pausing?.cancel()
        }
        guard now != nil, carrying == nil else { return }
        carrying = Task {
            defer { carrying = nil }
            var failed = 0
            while let dials = self.dials, let wire = AppModel.shared.group.watchWire {
                let began = ContinuousClock.now
                do { try await wire.run(dials) } catch {
                    log.notice("no connection with the watch: \(String(reflecting: error), privacy: .public)")
                }
                // The watch of a person who waits is tried at once; one whose
                // engine takes none is asked ever less often.
                failed = dials == .new || began.duration(to: .now) > .seconds(10) ? 0 : failed + 1
                let wait = Duration.milliseconds(500 << min(failed, 6))
                let pause = Task { _ = try? await Task.sleep(for: wait) }
                pausing = pause
                await pause.value
            }
        }
    }

    /// How long adding the watch looks for it.
    static let looking: Duration = .seconds(30)

    /// Sends message to the watch's app and returns its answer. With
    /// lookingFor, a watch out of reach is looked for that long: tried
    /// again every half second while WatchConnectivity says it is not
    /// reachable; the watch's app, while it shows its code, says hello
    /// every two seconds, which wakes this app's side of the link.
    private func send(_ message: [String: Any], lookingFor: Duration = .seconds(2)) async throws -> [String: Any] {
        start()
        guard let session else { throw Failure.notReachable }
        nonisolated(unsafe) let m = message
        let clock = ContinuousClock()
        let end = clock.now.advanced(by: lookingFor)
        var said = false
        while true {
            if session.activationState == .activated, session.isReachable {
                do {
                    return try await withCheckedThrowingContinuation { (c: CheckedContinuation<[String: Any], Error>) in
                        session.sendMessage(m, replyHandler: { reply in
                            nonisolated(unsafe) let r = reply
                            c.resume(returning: r)
                        }, errorHandler: { c.resume(throwing: $0) })
                    }
                } catch let e as WCError where e.code == .notReachable && clock.now < end {
                    log.notice("the watch went out of reach while it was asked; looking for it again")
                }
            } else if clock.now >= end {
                log.error("""
                    the watch is not reachable: session \(session.activationState.rawValue, privacy: .public), \
                    paired \(session.isPaired, privacy: .public), app installed \(session.isWatchAppInstalled, privacy: .public)
                    """)
                throw Failure.notReachable
            } else if !said {
                said = true
                log.info("""
                    looking for the watch: session \(session.activationState.rawValue, privacy: .public), \
                    paired \(session.isPaired, privacy: .public), app installed \(session.isWatchAppInstalled, privacy: .public)
                    """)
            }
            try await Task.sleep(for: .milliseconds(500))
        }
    }

    /// Waits until the watch's app is in reach, at most lookingFor.
    private func reach(lookingFor: Duration) async throws {
        start()
        guard let session else { throw Failure.notReachable }
        let clock = ContinuousClock()
        let end = clock.now.advanced(by: lookingFor)
        while !(session.activationState == .activated && session.isReachable) {
            guard clock.now < end else {
                log.error("the watch is not reachable for its password")
                throw Failure.notReachable
            }
            try await Task.sleep(for: .milliseconds(500))
        }
    }

    /// Tells the engine whether the paired watch is near: it is online
    /// while this phone reaches its app now ("Online" in docs/api.md).
    func reportNear(_ model: AppModel) {
        let reachable = session.map { $0.activationState == .activated && $0.isReachable } ?? false
        model.group.near(reachable ? watchDevice.map { [$0] } ?? [] : [])
    }

    static func state(_ model: AppModel) -> WatchState {
        var s = WatchState()
        s.hasGroup = model.phase == .home
        s.group = s.hasGroup ? model.group.groupID : nil
        s.details = AppModel.showsErrorDetails
        // In the user's order, as the phone's own list has it, the phone
        // among them; a collection's devices one after another.
        let arranged: [(AppModel.Computer, String?)] = model.arranged.flatMap { item -> [(AppModel.Computer, String?)] in
            switch item {
            case .device(let d): [(d, nil)]
            case .collection(let c, let ds): ds.map { ($0, c.name) }
            }
        }
        s.devices = arranged.map { d, c in
            var w = d.isSelf
                ? WatchState.Device(id: d.id, name: d.name, symbol: d.kind.symbol, online: true, collection: c, phone: true)
                : WatchState.Device(id: d.id, name: d.name, symbol: d.kind.symbol, online: d.online, collection: c)
            w.role = d.isRoot ? "root" : d.admin ? "admin" : nil
            w.waits = model.isWaiting(d) ? true : nil
            w.near = nearCan(d, model)
            return w
        }
        s.away = model.away.map { a in
            guard a.on else { return .off }
            return a.status == .connected ? .connected : .connecting
        }
        s.sync = s.hasGroup ? model.syncOff == nil && !model.groupClosed : nil
        s.why = s.hasGroup ? model.warnings : nil
        s.theme = UserDefaults.standard.string(forKey: ThemeChoice.key) ?? Tokens.themes[0].name
        s.dark = dark()
        return s
    }

    /// Whether the app shows the theme's dark colours: as the person chose,
    /// else as the system has it now, which the window's own choice does not
    /// change on its scene.
    private static func dark() -> Bool {
        let chosen = Appearance(rawValue: UserDefaults.standard.string(forKey: Appearance.key) ?? "") ?? .system
        if chosen != .system { return chosen == .dark }
        let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
        return (scene?.traitCollection ?? .current).userInterfaceStyle != .light
    }
}

extension WatchLink {
    /// What the phone does to a device for its watch: what its
    /// card offers, of WatchState.nearActions, while the watch keeps the
    /// password of its group key; never to itself or to a watch,
    /// which the phone's own card handles with the watch's link.
    static func nearCan(_ d: AppModel.Computer, _ model: AppModel) -> [String]? {
        guard model.group.watchActsNear, !d.isSelf, d.role != "watch" else { return nil }
        var can = d.may.intersection(WatchState.nearActions)
        // The phone's card warns first before it makes a device whose keys
        // sit in a file an admin: the watch leaves those to the phone.
        if d.keys == "file" { can.remove("make_admin") }
        return can.isEmpty ? nil : can.sorted()
    }

    /// Ends the background task of a watch's action, once; nil ends them
    /// all, as when the time for them ran out.
    private func endNearTask(_ task: UIBackgroundTaskIdentifier? = nil) {
        for t in task.map({ nearTasks.contains($0) ? [$0] : [] }) ?? Array(nearTasks) {
            nearTasks.remove(t)
            UIApplication.shared.endBackgroundTask(t)
        }
    }

    /// The highest counter the phone took from its watch's asks.
    private static let counterKey = "watchNearCounter"

    /// Runs what the watch asked with the phone's own key: the person
    /// confirmed it on the wrist, and the password the watch sent opens
    /// the key for this action in place of Face ID, while the phone may
    /// be locked in a pocket. An ask the phone saw, or an older one, is
    /// refused. The watch may have woken the app, which goes on in a
    /// background task.
    func near(_ data: Data) async -> [String: Any] {
        let task = UIApplication.shared.beginBackgroundTask(withName: "watch action") { [weak self] in
            Task { @MainActor in self?.endNearTask() }
        }
        nearTasks.insert(task)
        defer { endNearTask(task) }
        do {
            let ask = try JSONDecoder().decode(WatchState.Near.self, from: data)
            let model = AppModel.shared
            let seen = UInt64(UserDefaults.standard.string(forKey: Self.counterKey) ?? "") ?? 0
            guard ask.counter > seen, WatchState.nearActions.contains(ask.action),
                  let d = model.devices.first(where: { $0.id == ask.device }),
                  Self.nearCan(d, model)?.contains(ask.action) == true else {
                return [WatchState.refusedKey: String(localized: "The iPhone cannot do that now.", bundle: .app)]
            }
            UserDefaults.standard.set(String(ask.counter), forKey: Self.counterKey)
            try await LiveGroup.$watchPassword.withValue(ask.password) {
                try await Self.run(ask.action, on: d, model.group)
            }
            await model.refresh()
            update(model)
            return [WatchState.doneKey: true]
        } catch {
            log.error("watch's action failed: \(String(reflecting: error), privacy: .public)")
            return [WatchState.refusedKey: AppModel.describe(error)]
        }
    }

    /// Adds a device for the watch with the phone's own key, as near opens
    /// the key for an action: the person confirmed it on the wrist and the
    /// password the watch sent opens the key in place of Face ID. The
    /// answer is this phone's code once it shows; the watch then hears who
    /// came (windowAskKey) and says whether to add it, and how it ended
    /// (windowEndKey).
    func openWindow(_ data: Data) async -> [String: Any] {
        do {
            let ask = try JSONDecoder().decode(WatchState.Near.self, from: data)
            let model = AppModel.shared
            let seen = UInt64(UserDefaults.standard.string(forKey: Self.counterKey) ?? "") ?? 0
            guard ask.counter > seen, ask.action == WatchState.addDevice, model.group.watchActsNear, model.isRoot else {
                return [WatchState.refusedKey: String(localized: "The iPhone cannot do that now.", bundle: .app)]
            }
            UserDefaults.standard.set(String(ask.counter), forKey: Self.counterKey)
            windowTask?.cancel()
            let once = Once()
            let shown: WatchState.Window = try await withCheckedThrowingContinuation { c in
                windowTask = Task { @MainActor in
                    let task = UIApplication.shared.beginBackgroundTask(withName: "watch window") {
                        Task { @MainActor in WatchLink.shared.windowTask?.cancel() }
                    }
                    defer { UIApplication.shared.endBackgroundTask(task) }
                    let joined = await LiveGroup.$watchPassword.withValue(ask.password) {
                        await model.addForWatch { j in
                            switch j.step {
                            case .shows:
                                if once.take() { c.resume(returning: WatchState.Window(qr: j.qr)) }
                            case let .asks(name, kind, key):
                                self.tell([WatchState.windowAskKey: name, WatchState.windowKindKey: kind.rawValue, WatchState.windowLevelKey: key.rawValue])
                            case .over:
                                // The watch gives no code: it asks again.
                                let why = j.why ?? Engine.Failure(code: "process/closed", kind: .failed, message: "it ended")
                                if once.take() {
                                    c.resume(throwing: why)
                                } else {
                                    self.tell([WatchState.windowEndKey: "", WatchState.refusedKey: AppModel.describe(why)])
                                }
                                self.windowTask?.cancel()
                            default: break
                            }
                        }
                    }
                    if once.take() { c.resume(throwing: CancellationError()) }
                    if joined, case let .done(name) = model.joining.step {
                        self.update(model)
                        self.tell([WatchState.windowEndKey: name])
                    }
                }
            }
            return [WatchState.windowKey: try JSONEncoder().encode(shown)]
        } catch {
            log.error("watch's window not opened: \(String(reflecting: error), privacy: .public)")
            return [WatchState.refusedKey: AppModel.describe(error)]
        }
    }

    /// Removes the paired watch from the group as it asked (Leave the
    /// group on the watch): with the phone's key, opened by the password
    /// the watch sent where it keeps one, else after Face ID. Only
    /// the watch's own device, and only by an admin phone.
    func leave(_ data: Data) async -> [String: Any] {
        do {
            let ask = try JSONDecoder().decode(WatchState.Leave.self, from: data)
            let model = AppModel.shared
            let seen = UInt64(UserDefaults.standard.string(forKey: Self.counterKey) ?? "") ?? 0
            guard ask.counter > seen, ask.device == watchDevice,
                  model.devices.contains(where: { $0.id == ask.device && $0.role == "watch" }) else {
                return [WatchState.refusedKey: String(localized: "The iPhone cannot do that now.", bundle: .app)]
            }
            guard model.isAdmin else {
                return [WatchState.refusedKey: String(localized: "Only the main device removes the watch. Remove it there.", bundle: .app)]
            }
            UserDefaults.standard.set(String(ask.counter), forKey: Self.counterKey)
            if let p = ask.password, model.group.watchActsNear {
                try await LiveGroup.$watchPassword.withValue(p) { try await model.group.remove(ask.device) }
            } else {
                try await model.group.remove(ask.device)
            }
            await model.refresh()
            update(model)
            return [WatchState.doneKey: true]
        } catch {
            log.error("watch not removed: \(String(reflecting: error), privacy: .public)")
            return [WatchState.refusedKey: AppModel.describe(error)]
        }
    }

    /// Resumes a continuation once, from whichever comes first.
    @MainActor private final class Once {
        private var taken = false
        func take() -> Bool {
            defer { taken = true }
            return !taken
        }
    }

    /// Tells the watch something it does not answer, when it is reachable.
    private func tell(_ message: [String: Any]) {
        guard let session, session.isReachable else { return }
        session.sendMessage(message, replyHandler: nil) { log.error("watch not told: \(String(reflecting: $0), privacy: .public)") }
    }

    /// Hands the watch, whose app must be open, the password of the phone's
    /// group key after Face ID, or asks it to forget it.
    func handPassword(_ on: Bool, _ model: AppModel) async throws {
        if on {
            guard let group = model.group.groupID else { throw Failure.refused("") }
            // The watch must be in reach before Face ID opens the key: a
            // watch out of reach would leave a password asked for nothing.
            // It is looked for as long as adding it looks, since its link
            // comes and goes for seconds right after it was added; the
            // password goes again when the link dropped the watch's answer,
            // and the watch keeps the same one once.
            try await reach(lookingFor: Self.looking)
            let p = WatchState.Password(group: group, password: try await model.group.passwordForWatch())
            let reply = try await send([WatchState.passwordKey: try JSONEncoder().encode(p)], lookingFor: Self.looking)
            guard reply[WatchState.passwordKey] as? Bool == true else { throw Failure.refused(reply[WatchState.refusedKey] as? String ?? "") }
        } else {
            // The phone stops taking the watch's asks even when the watch
            // is out of reach and keeps the password till it hears.
            model.group.watchKept(false)
            update(model)
            _ = try await send([WatchState.forgetKey: true])
        }
        model.group.watchKept(on)
        update(model)
    }

    /// One of WatchState.nearActions, as the phone's card runs it.
    private static func run(_ action: String, on d: AppModel.Computer, _ group: GroupController) async throws {
        switch action {
        case "make_admin": try await group.makeAdmin(d.id)
        case "take_admin": try await group.takeAdmin(d.id)
        case "mute": try await group.setMuted(d.id, true, forMS: 0)
        case "unmute": try await group.setMuted(d.id, false, forMS: 0)
        case "remove": try await group.remove(d.id)
        default: throw Failure.refused(action)
        }
    }

}

extension WatchLink: WCSessionDelegate {
    nonisolated func session(_ session: WCSession, activationDidCompleteWith state: WCSessionActivationState, error: Error?) {
        if let error { log.error("watch session: \(String(reflecting: error), privacy: .public)") }
        let device = session.receivedApplicationContext[WatchState.deviceKey] as? String
        Task { @MainActor in
            self.watchDevice = device
            self.update(AppModel.shared)
            self.reportNear(AppModel.shared)
        }
    }

    nonisolated func sessionReachabilityDidChange(_ session: WCSession) {
        Task { @MainActor in
            self.reportNear(AppModel.shared)
            self.carry()
        }
    }

    /// The watch's own context: its device ID in the group.
    nonisolated func session(_ session: WCSession, didReceiveApplicationContext context: [String: Any]) {
        let device = context[WatchState.deviceKey] as? String
        Task { @MainActor in
            self.watchDevice = device
            self.reportNear(AppModel.shared)
            self.carry()
        }
    }

    /// The watch's hello while it shows its code: nothing to answer; it
    /// keeps this side of the link awake while the person scans.
    nonisolated func session(_ session: WCSession, didReceiveMessage message: [String: Any]) {
        if message[WatchState.helloKey] != nil {
            log.debug("the watch says it shows its code")
            let code = (message[WatchState.shownKey] as? String).flatMap(WatchState.JoinCode.init)
            Task { @MainActor in self.shownCode = code }
        }
    }

    /// Something broke on the watch: the iPhone files the report and asks
    /// the person, as for its own breaks.
    nonisolated func session(_ session: WCSession, didReceiveUserInfo userInfo: [String: Any]) {
        // A switch the watch turned while the iPhone was out of reach: the
        // system kept it and hands it over now, in the order turned.
        if let on = userInfo[WatchState.syncKey] as? Bool {
            log.notice("a switch the watch turned while out of reach: sync \(on, privacy: .public)")
            Task { @MainActor in AppModel.shared.turnSync(on) }
            return
        }
        if let on = userInfo[WatchState.awayKey] as? Bool {
            log.notice("a switch the watch turned while out of reach: internet \(on, privacy: .public)")
            Task { @MainActor in await AppModel.shared.setAway(on) }
            return
        }
        guard let b = userInfo[WatchState.bugKey] as? [String: String] else { return }
        log.error("the watch broke: \(b["name"] ?? "", privacy: .public): \(b["details"] ?? "", privacy: .public)")
        Task { @MainActor in
            AppModel.shared.broke(kind: b["kind"] ?? "error", name: b["name"] ?? "watch", details: b["details"] ?? "",
                                  model: b["model"], build: b["build"])
        }
    }

    nonisolated func sessionDidBecomeInactive(_ session: WCSession) {}

    /// After the user switches to another watch.
    nonisolated func sessionDidDeactivate(_ session: WCSession) {
        session.activate()
    }

    /// The watch's two switches, the same as Home's, CBB and Internet; its
    /// ask for the state as it is now; and the actions it asks for.
    nonisolated func session(_ session: WCSession, didReceiveMessage message: [String: Any], replyHandler: @escaping ([String: Any]) -> Void) {
        nonisolated(unsafe) let reply = replyHandler
        nonisolated(unsafe) let m = message
        if AppWire.Message(message) != nil {
            Task { @MainActor in _ = WatchWire.takes(m, AppModel.shared.group.watchWire, reply) }
            return
        }
        if let d = message[WatchState.nearKey] as? Data {
            Task { @MainActor in reply(await self.near(d)) }
            return
        }
        if let d = message[WatchState.windowKey] as? Data {
            Task { @MainActor in reply(await self.openWindow(d)) }
            return
        }
        if let d = message[WatchState.leaveKey] as? Data {
            Task { @MainActor in reply(await self.leave(d)) }
            return
        }
        if message[WatchState.windowYesKey] != nil {
            Task { @MainActor in
                if self.windowTask != nil { AppModel.shared.joiningRun?.answer(true) }
                reply([:])
            }
            return
        }
        if message[WatchState.closeWindowKey] != nil {
            Task { @MainActor in
                self.windowTask?.cancel()
                self.windowTask = nil
                reply([:])
            }
            return
        }
        if let on = message[WatchState.syncKey] as? Bool {
            Task { @MainActor in
                let model = AppModel.shared
                model.turnSync(on)
                reply(Self.state(model).data)
            }
            return
        }
        if message[WatchState.refreshKey] != nil {
            Task { @MainActor in
                let model = AppModel.shared
                await model.refresh()
                reply(Self.state(model).data)
            }
            return
        }
        guard let on = message[WatchState.awayKey] as? Bool else { return replyHandler([:]) }
        Task { @MainActor in
            let model = AppModel.shared
            await model.setAway(on)
            reply(Self.state(model).data)
        }
    }
}

extension WatchState.JoinCode {
    /// Whether these are its eight digits, as the core reads what a person types.
    func isNamed(by typed: String) -> Bool { typedDigits(typed) == digits }
}
