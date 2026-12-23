// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import os
import UIKit
import WatchConnectivity

private let log = Logger(subsystem: "tools.cbb", category: "watch")

/// The phone's side of the Apple Watch app: it hands the watch the group as
/// the app sees it, and turns sync over the internet on or off when the watch
/// asks (docs/apps.md, Apple Watch); on the root phone it asks the watch for
/// its key and adds the watch to the group (docs/protocol.md, section 10); for a watch that is an admin it passes what the engine needs
/// signed to the watch and the signatures back (D-140).
@MainActor
final class WatchLink: NSObject {
    static let shared = WatchLink()

    private var session: WCSession? { WCSession.isSupported() ? WCSession.default : nil }
    private var last: WatchState?
    /// The engine's process watch_sign under way, one at a time, and the
    /// background task that keeps it running while the app is closed.
    private var signing: String?
    private var signingTask: UIBackgroundTaskIdentifier = .invalid
    /// The background tasks of the actions the watch asked with the phone's
    /// key (D-145).
    private var nearTasks: Set<UIBackgroundTaskIdentifier> = []
    /// The window the watch asked for, while it is open (D-155).
    private var windowTask: Task<Void, Never>?
    /// The paired watch's device ID in the group, as its own context says.
    private var watchDevice: String?
    /// The code the paired watch shows now, as its hello said: its six
    /// digits typed on Add a device stand for scanning it.
    private(set) var shownCode: WatchState.JoinCode?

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
        case noSecureEnclave
        /// The watch shows no code with the nonce the person scanned: it
        /// is another watch than this iPhone's own (D-155).
        case notThisWatch
        case refused(String)
    }

    /// Whether a paired watch has the app.
    var watchApp: Bool {
        guard let session, session.activationState == .activated else { return false }
        return session.isPaired && session.isWatchAppInstalled
    }

    /// Asks the watch, whose app must be open, to make a new key: for the
    /// group, or with renew, its device ID, in place of the admin key the
    /// root took back (D-144).
    /// With code, the nonce of the code the person scanned on the watch:
    /// the watch refuses it unless it shows that code (D-155).
    func keyRequest(renew: String? = nil, code: String? = nil) async throws -> WatchState.KeyRequest {
        var ask: [String: Any] = renew.map { [WatchState.renewKey: $0] } ?? [WatchState.certifyKey: true]
        if let code { ask[WatchState.codeKey] = code }
        // Adding the watch: it is looked for over WatchConnectivity for a
        // while, so that a moment when it is out of reach fails nothing.
        let reply = try await send(ask, lookingFor: Self.looking)
        if let d = reply[WatchState.requestKey] as? Data { return try JSONDecoder().decode(WatchState.KeyRequest.self, from: d) }
        switch reply[WatchState.refusedKey] as? String {
        case WatchState.notProtected: throw Failure.notProtected
        case WatchState.noSecureEnclave: throw Failure.noSecureEnclave
        case WatchState.notThisWatch: throw Failure.notThisWatch
        case let why: throw Failure.refused(why ?? "")
        }
    }

    /// Tells the watch its place in the group once the root added it.
    func admit(_ a: WatchState.Admission) async throws {
        let reply = try await send([WatchState.admittedKey: try JSONEncoder().encode(a)], lookingFor: Self.looking)
        guard reply[WatchState.admittedKey] as? Bool == true else { throw Failure.refused(reply[WatchState.refusedKey] as? String ?? "") }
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
                : WatchState.Device(id: d.id, name: d.name, symbol: d.kind.symbol, online: d.online,
                                    actions: d.actions, collection: c)
            w.role = d.isRoot ? "root" : d.admin ? "admin" : nil
            w.hub = d.hub ? true : nil
            w.frozen = d.frozen ? true : nil
            w.waits = model.isWaiting(d) ? true : nil
            w.can = watchCan(d)
            w.near = nearCan(d, model)
            return w
        }
        s.away = model.away.map { a in
            guard a.on else { return .off }
            switch a.status {
            case .atHome: return .atHome
            case .connecting: return .connecting
            case .connected: return .connected
            case .off, .waitingForHub: return .waiting
            }
        }
        s.sync = s.hasGroup ? model.syncOff == nil : nil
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
        if let scheme = chosen.scheme { return scheme == .dark }
        let scene = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
        return (scene?.traitCollection ?? .current).userInterfaceStyle != .light
    }
}

extension WatchLink {
    /// What an admin watch may do to a device, of what this phone's card
    /// offers (D-140): the watch has an admin phone's grants and is never
    /// the main device, so it removes no admin (member/src/roster.rs,
    /// actions), and it acts on no watch and not on the main device. The
    /// engine checks each action again with the watch's own rights.
    static func watchCan(_ d: AppModel.Computer) -> [String]? {
        guard !d.isRoot, d.role != "watch" else { return nil }
        var can = d.may.intersection(WatchState.watchActions)
        if d.admin { can.remove("remove") }
        return can.isEmpty ? nil : can.sorted()
    }

    /// What the phone does to a device for its watch (D-145): what its
    /// card offers, of WatchState.nearActions, while the watch keeps the
    /// password of its root or admin key; never to itself or to a watch,
    /// which the phone's own card handles with the watch's link.
    static func nearCan(_ d: AppModel.Computer, _ model: AppModel) -> [String]? {
        guard model.group.watchActsNear, !d.isSelf, d.role != "watch" else { return nil }
        var can = d.may.intersection(WatchState.nearActions)
        // The phone's card warns first before it makes a computer whose
        // keys sit in a file an admin, and a rootless one never is: the
        // watch leaves those to the phone.
        if d.keysInFile || d.rootless { can.remove("make_admin") }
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

    /// Runs what the watch asked with the phone's own key (D-145): the
    /// person confirmed it on the wrist, and the password the watch sent
    /// opens the key for this action in place of Face ID, while the phone
    /// may be locked in a pocket. An ask the phone saw, or an older one, is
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

    /// Opens a window for the watch with the phone's own key (D-155), as
    /// near opens the key for an action: the person confirmed it on the
    /// wrist and the password the watch sent opens the key in place of Face
    /// ID. The answer is the window's code once it is open; the window stays
    /// open until a device joins, the watch closes it or its time is up, and
    /// the end goes to the watch with windowEndKey.
    func openWindow(_ data: Data) async -> [String: Any] {
        do {
            let ask = try JSONDecoder().decode(WatchState.Near.self, from: data)
            let model = AppModel.shared
            let seen = UInt64(UserDefaults.standard.string(forKey: Self.counterKey) ?? "") ?? 0
            guard ask.counter > seen, ask.action == WatchState.addDevice, model.group.watchActsNear, model.isAdmin else {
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
                    do {
                        let name = try await LiveGroup.$watchPassword.withValue(ask.password) {
                            try await model.group.openWindow(joiner: "") { qr, digits in
                                if once.take() { c.resume(returning: WatchState.Window(qr: qr, digits: digits)) }
                            }
                        }
                        log.info("\(name, privacy: .public) joined through the window the watch asked for")
                        await model.refresh()
                        self.update(model)
                        self.tell([WatchState.windowEndKey: name])
                    } catch {
                        if once.take() {
                            c.resume(throwing: error)
                        } else if !(error is CancellationError) {
                            log.error("watch's window ended: \(String(reflecting: error), privacy: .public)")
                            self.tell([WatchState.windowEndKey: "", WatchState.refusedKey: AppModel.describe(error)])
                        }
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
    /// the watch sent where it keeps one (D-145), else after Face ID. Only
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
                return [WatchState.refusedKey: String(localized: "Only an admin removes the watch. Remove it on an admin's device.", bundle: .app)]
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
    /// root or admin key after Face ID, or asks it to forget it (D-145).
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
        case "make_hub": try await group.makeHub(d.id)
        case "stop_hub": try await group.stopHub(d.id)
        case "make_admin": try await group.makeAdmin(d.id)
        case "take_admin": try await group.takeAdmin(d.id)
        case "freeze": try await group.freeze(d.id)
        case "thaw": try await group.unfreeze(d.id)
        case "mute": try await group.setMuted(d.id, true, forMS: 0)
        case "unmute": try await group.setMuted(d.id, false, forMS: 0)
        case "remove": try await group.remove(d.id)
        default: throw Failure.refused(action)
        }
    }

    /// Runs what the watch asked with its key (D-140): the engine's process
    /// watch_sign, whose messages go to the watch to sign. The answer is
    /// the first message to sign, done or why not. The watch may have
    /// woken the app, which goes on in a background task.
    func sign(_ data: Data) async -> [String: Any] {
        do {
            let ask = try JSONDecoder().decode(WatchState.Sign.self, from: data)
            guard WatchState.watchActions.contains(ask.action) else {
                return [WatchState.refusedKey: String(localized: "The iPhone cannot do that now.", bundle: .app)]
            }
            endSigning()
            signingTask = UIApplication.shared.beginBackgroundTask(withName: "watch action") { [weak self] in
                Task { @MainActor in self?.endSigning() }
            }
            signing = try await AppModel.shared.group.watchSign(ask)
            return await step()
        } catch {
            endSigning()
            log.error("watch's action not started: \(String(reflecting: error), privacy: .public)")
            return [WatchState.refusedKey: AppModel.describe(error)]
        }
    }

    /// Hands the watch's signature to the engine, and answers with what
    /// comes next.
    func signed(_ data: Data) async -> [String: Any] {
        guard let p = signing else {
            return [WatchState.refusedKey: String(localized: "The iPhone did not do it. Try again.", bundle: .app)]
        }
        do {
            let s = try JSONDecoder().decode(WatchState.Signature.self, from: data)
            try await AppModel.shared.group.watchSigned(p, signature: s.signature)
            return await step()
        } catch {
            endSigning()
            log.error("watch's signature not taken: \(String(reflecting: error), privacy: .public)")
            return [WatchState.refusedKey: AppModel.describe(error)]
        }
    }

    /// Waits for the process's next state: a message to sign, done or failed.
    private func step() async -> [String: Any] {
        guard let p = signing else { return [WatchState.refusedKey: ""] }
        do {
            switch try await AppModel.shared.group.watchNext(p) {
            case let .sign(message):
                return [WatchState.needKey: try JSONEncoder().encode(WatchState.Need(message: message))]
            case .done:
                endSigning()
                await AppModel.shared.refresh()
                return [WatchState.doneKey: true]
            }
        } catch {
            endSigning()
            log.error("watch's action failed: \(String(reflecting: error), privacy: .public)")
            return [WatchState.refusedKey: AppModel.describe(error)]
        }
    }

    private func endSigning() {
        if let p = signing {
            AppModel.shared.group.watchClose(p)
            signing = nil
        }
        if signingTask != .invalid {
            UIApplication.shared.endBackgroundTask(signingTask)
            signingTask = .invalid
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
        Task { @MainActor in self.reportNear(AppModel.shared) }
    }

    /// The watch's own context: its device ID in the group.
    nonisolated func session(_ session: WCSession, didReceiveApplicationContext context: [String: Any]) {
        let device = context[WatchState.deviceKey] as? String
        Task { @MainActor in
            self.watchDevice = device
            self.reportNear(AppModel.shared)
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

    /// The watch's code whose six digits are typed; nil when the watch
    /// shows none with those digits.
    @MainActor func watchCode(digits: String) -> WatchState.JoinCode? {
        guard let c = shownCode, c.digits == digits else { return nil }
        return c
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
    /// ask for the state as it is now; and the actions it signs.
    nonisolated func session(_ session: WCSession, didReceiveMessage message: [String: Any], replyHandler: @escaping ([String: Any]) -> Void) {
        nonisolated(unsafe) let reply = replyHandler
        if let d = message[WatchState.signKey] as? Data {
            Task { @MainActor in reply(await self.sign(d)) }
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
        if message[WatchState.closeWindowKey] != nil {
            Task { @MainActor in
                self.windowTask?.cancel()
                self.windowTask = nil
                reply([:])
            }
            return
        }
        if let d = message[WatchState.signatureKey] as? Data {
            Task { @MainActor in reply(await self.signed(d)) }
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
