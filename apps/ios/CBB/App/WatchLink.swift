// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import os
import UIKit
import WatchConnectivity

private let log = Logger(subsystem: "tools.cbb", category: "watch")

/// The phone's side of the Apple Watch app: it hands the watch the group as
/// the app sees it, and turns sync away from home on or off when the watch
/// asks (docs/apps.md, Apple Watch); on the root phone it asks the watch for
/// its key and adds the watch to the group (docs/protocol.md, section 10,
/// "Watches"); for a watch that is an admin it passes what the engine needs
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
        case refused(String)
    }

    /// Whether a paired watch has the app.
    var watchApp: Bool {
        guard let session, session.activationState == .activated else { return false }
        return session.isPaired && session.isWatchAppInstalled
    }

    /// Asks the watch, whose app must be open, to make a new key: for the
    /// group, or with renew, its device ID, in place of the admin key the
    /// root took back (D-143).
    func keyRequest(renew: String? = nil) async throws -> WatchState.KeyRequest {
        let reply = try await send(renew.map { [WatchState.renewKey: $0] } ?? [WatchState.certifyKey: true])
        if let d = reply[WatchState.requestKey] as? Data { return try JSONDecoder().decode(WatchState.KeyRequest.self, from: d) }
        switch reply[WatchState.refusedKey] as? String {
        case WatchState.notProtected: throw Failure.notProtected
        case WatchState.noSecureEnclave: throw Failure.noSecureEnclave
        case let why: throw Failure.refused(why ?? "")
        }
    }

    /// Tells the watch its place in the group once the root added it.
    func admit(_ a: WatchState.Admission) async throws {
        let reply = try await send([WatchState.admittedKey: try JSONEncoder().encode(a)])
        guard reply[WatchState.admittedKey] as? Bool == true else { throw Failure.refused(reply[WatchState.refusedKey] as? String ?? "") }
    }

    private func send(_ message: [String: Any]) async throws -> [String: Any] {
        start()
        guard let session, session.isReachable else { throw Failure.notReachable }
        nonisolated(unsafe) let m = message
        return try await withCheckedThrowingContinuation { (c: CheckedContinuation<[String: Any], Error>) in
            session.sendMessage(m, replyHandler: { reply in
                nonisolated(unsafe) let r = reply
                c.resume(returning: r)
            }, errorHandler: { c.resume(throwing: $0) })
        }
    }

    func eventsChanged() {
        update(AppModel.shared)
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
            w.can = watchCan(d)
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
        s.events = Notifier.shared.recent
        s.theme = UserDefaults.standard.string(forKey: ThemeChoice.key) ?? Tokens.themes[0].name
        return s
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
        Task { @MainActor in self.update(AppModel.shared) }
    }

    nonisolated func sessionDidBecomeInactive(_ session: WCSession) {}

    /// After the user switches to another watch.
    nonisolated func sessionDidDeactivate(_ session: WCSession) {
        session.activate()
    }

    /// The watch's two switches, the same as Home's: the house (sync) and
    /// the globe (away from home); and the actions it signs.
    nonisolated func session(_ session: WCSession, didReceiveMessage message: [String: Any], replyHandler: @escaping ([String: Any]) -> Void) {
        nonisolated(unsafe) let reply = replyHandler
        if let d = message[WatchState.signKey] as? Data {
            Task { @MainActor in reply(await self.sign(d)) }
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
        guard let on = message[WatchState.awayKey] as? Bool else { return replyHandler([:]) }
        Task { @MainActor in
            let model = AppModel.shared
            await model.setAway(on)
            reply(Self.state(model).data)
        }
    }
}
