// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import os
import UserNotifications

private let log = Logger(subsystem: "tools.cbb", category: "events")

/// An event of the group the app notifies of (docs/apps.md, Notifications);
/// iOS shows the notification on a paired Apple Watch too.
enum GroupEvent: Equatable {
    case added(String)
    case removed(String)
    case madeAdmin(String)
    case takenOver(String)
    case serverUnreachable

    /// The settings, one for each kind of event, all on by default.
    enum Kind: String, CaseIterable, Identifiable {
        case devices, admins, takeover, server

        var id: String { rawValue }
        var key: String { "notify." + rawValue }

        func on(_ defaults: UserDefaults) -> Bool {
            defaults.object(forKey: key) as? Bool ?? true
        }
    }

    var kind: Kind {
        switch self {
        case .added, .removed: .devices
        case .madeAdmin: .admins
        case .takenOver: .takeover
        case .serverUnreachable: .server
        }
    }

    /// The notification's one line, which the watch lists too.
    var text: String {
        switch self {
        case let .added(n): String(localized: "\(n) joined the group.", bundle: .app)
        case let .removed(n): String(localized: "\(n) was removed from the group.", bundle: .app)
        case let .madeAdmin(n): String(localized: "\(n) is an admin now.", bundle: .app)
        case let .takenOver(n): String(localized: "\(n) moved the group to itself: it is the group's main device now.", bundle: .app)
        case .serverUnreachable: String(localized: "The server does not answer.", bundle: .app)
        }
    }

    /// What the app knew of a device when it last looked.
    struct Seen: Codable, Equatable {
        var name: String
        var admin = false
        var root = false
    }

    static func seen(_ devices: [AppModel.Computer]) -> [String: Seen] {
        Dictionary(devices.filter { !$0.isSelf }.map { ($0.id, Seen(name: $0.name, admin: $0.admin, root: $0.isRoot)) },
                   uniquingKeysWith: { a, _ in a })
    }

    /// The events between what the app saw before and what it sees now, in
    /// a fixed order: by name, removals after the rest.
    static func between(_ old: [String: Seen], _ new: [String: Seen]) -> [GroupEvent] {
        var events: [GroupEvent] = []
        for (id, now) in new.sorted(by: { $0.value.name < $1.value.name }) {
            guard let was = old[id] else {
                events.append(.added(now.name))
                continue
            }
            if now.root, !was.root {
                events.append(.takenOver(now.name))
            } else if now.admin, !was.admin {
                events.append(.madeAdmin(now.name))
            }
        }
        for (id, was) in old.sorted(by: { $0.value.name < $1.value.name }) where new[id] == nil {
            events.append(.removed(was.name))
        }
        return events
    }
}

/// Notifies of the group's events: compares the devices with what it saw
/// last time, and watches the server while it syncs over the internet. It learns of
/// events only while the app runs, at each refresh.
@MainActor
final class Notifier {
    static let shared = Notifier()
    static let seenKey = "events.seen"
    /// How long the server may stay silent before it is news.
    static let serverGrace: Duration = .seconds(120)

    private let defaults: UserDefaults
    private var failingSince: ContinuousClock.Instant?
    private var serverNotified = false

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    /// Notifies of what changed since the last look; the first look only
    /// remembers.
    func observe(_ devices: [AppModel.Computer]) {
        guard !devices.isEmpty else { return }
        let now = GroupEvent.seen(devices)
        let old = defaults.data(forKey: Self.seenKey).flatMap { try? JSONDecoder().decode([String: GroupEvent.Seen].self, from: $0) }
        guard old != now else { return }
        if let data = try? JSONEncoder().encode(now) { defaults.set(data, forKey: Self.seenKey) }
        guard let old else { return }
        let events = GroupEvent.between(old, now)
        events.forEach(post)
    }

    /// Forgets the group's devices and events, once the phone left its
    /// group: the next group's devices are not news of this one.
    func forget() {
        defaults.removeObject(forKey: Self.seenKey)
        failingSince = nil
        serverNotified = false
    }

    /// Notifies once when the server has not answered for a while, and again
    /// only after it answered.
    func away(trying: Bool) {
        guard trying else {
            failingSince = nil
            serverNotified = false
            return
        }
        let now = ContinuousClock.now
        let since = failingSince ?? now
        failingSince = since
        if !serverNotified, now - since >= Self.serverGrace {
            serverNotified = true
            post(.serverUnreachable)
        }
    }

    /// The name of the notification about the files id, and what it carries
    /// for the press on it.
    private static func filesKey(_ id: Data) -> String { "files." + id.hex }
    nonisolated static let filesID = "files"

    /// Says that files of another device wait here. What they are is not
    /// shown on a locked phone.
    func filesArrived(_ files: Cbb_Api_V1_Files) {
        let content = UNMutableNotificationContent()
        content.title = "CBB"
        content.body = String(localized: "Files from \(files.origin.name)", bundle: .app)
        content.sound = .default
        content.threadIdentifier = Self.filesID
        content.userInfo = [Self.filesID: files.id.hex]
        // Under the files' own name, so that they are told of once.
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: Self.filesKey(files.id), content: content, trigger: nil)) { error in
            if let error { log.error("notification not posted: \(String(reflecting: error), privacy: .public)") }
        }
    }

    /// Takes back the notifications about files that do not wait any more.
    func filesWait(_ files: [Cbb_Api_V1_Files]) async {
        let center = UNUserNotificationCenter.current()
        let waiting = Set(files.map { Self.filesKey($0.id) })
        let shown = await center.deliveredNotifications().map(\.request.identifier)
        center.removeDeliveredNotifications(withIdentifiers: shown.filter { $0.hasPrefix(Self.filesKey(Data())) && !waiting.contains($0) })
    }

    func post(_ event: GroupEvent) {
        guard event.kind.on(defaults) else { return }
        let content = UNMutableNotificationContent()
        content.title = "CBB"
        content.body = event.text
        content.threadIdentifier = event.kind.rawValue
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil)) { error in
            if let error { log.error("notification not posted: \(String(reflecting: error), privacy: .public)") }
        }
    }
}

/// Lets the group's notifications show while the app is in front too: iOS
/// drops them there unless its delegate says how to present them.
final class ForegroundNotifications: NSObject, UNUserNotificationCenterDelegate, @unchecked Sendable {
    static let shared = ForegroundNotifications()

    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
        [.banner, .list, .sound]
    }

    /// A press on the notification about files opens the app at them. The
    /// system wants its answer on the main thread, where it asks.
    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
                                withCompletionHandler done: @escaping () -> Void) {
        let id = response.notification.request.content.userInfo[Notifier.filesID] as? String
        if let id = id.flatMap({ Data(hex: $0) }) {
            Task { @MainActor in AppModel.shared.pressedFiles = id }
        }
        done()
    }
}
