// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import os
import Security
import UIKit
import UserNotifications

/// Push to this phone while the app is closed: asks iOS for the device
/// token and gives it to the core, which registers it with the group. The
/// core does not do that yet (docs/bus.md, "Not built"): its answer is in
/// the log and in `problem`.
@MainActor
final class PushSetup {
    static let shared = PushSetup()

    /// Whether push is on: it follows iOS's permission (SE3).
    static let onKey = "push.on"

    private static let log = Logger(subsystem: "tools.cbb", category: "push")

    /// The push keychain group: set in release builds, empty in debug ones
    /// signed ad hoc, which have neither the entitlement nor push.
    nonisolated static var accessGroup: String? {
        (Bundle.main.object(forInfoDictionaryKey: "CBBPushKeychain") as? String).flatMap { $0.isEmpty ? nil : $0 }
    }

    /// The last problem, for the log.
    private(set) var problem: String?

    /// Push is off until the person turns it on in Settings, after reading
    /// what Apple and the push service learn (docs/design.md, "Push").
    var on: Bool { UserDefaults.standard.object(forKey: Self.onKey) as? Bool ?? false }

    /// At launch: the token when on.
    func start() {
        guard let group = Self.accessGroup else { return }
        Self.erase(group)
        if on { ask() }
    }

    /// iOS's permission changed.
    func set(on: Bool) {
        UserDefaults.standard.set(on, forKey: Self.onKey)
        if on { ask() } else { UIApplication.shared.unregisterForRemoteNotifications() }
    }

    private func ask() {
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) { granted, error in
            Task { @MainActor in
                if let error { self.fail(error) }
                if granted { UIApplication.shared.registerForRemoteNotifications() }
            }
        }
    }

    /// iOS gave the device token.
    func got(token: Data) {
        guard Self.accessGroup != nil, on else { return }
        do {
            try Push.register(Engine.shared(), token: token, env: Self.env())
            problem = nil
        } catch {
            fail(error)
        }
    }

    func failed(_ error: Error) { fail(error) }

    /// The phone left its group, whose devices hold the token: iOS drops it.
    func left() {
        guard Self.accessGroup != nil else { return }
        UIApplication.shared.unregisterForRemoteNotifications()
    }

    private func fail(_ error: Error) {
        problem = AppModel.describe(error, summary: String(localized: "Notifications while the app is closed could not be set up.", bundle: .app))
        Self.log.error("push: \(String(reflecting: error), privacy: .public)")
    }

    /// Deletes the push keys of a group of another format, unread, as the
    /// core does with that group's folder (engine/src/erase.rs).
    private static func erase(_ group: String) {
        for service in ["tools.cbb.push", "tools.cbb.push.sender"] {
            let s = SecItemDelete([kSecClass: kSecClassGenericPassword, kSecAttrService: service,
                                   kSecAttrAccessGroup: group] as CFDictionary)
            if s != errSecSuccess, s != errSecItemNotFound { log.error("push: old keys not deleted: \(s, privacy: .public)") }
        }
    }

    /// The APNs environment this build was signed for: the provisioning
    /// profile says `development` for a development build; App Store and
    /// TestFlight builds carry no profile and use production.
    nonisolated static func env() -> UInt64 {
        guard let url = Bundle.main.url(forResource: "embedded", withExtension: "mobileprovision"),
              let data = try? Data(contentsOf: url),
              let text = String(data: data, encoding: .isoLatin1),
              let key = text.range(of: "<key>aps-environment</key>") else { return Push.Env.apns }
        let rest = text[key.upperBound...].prefix(80)
        return rest.contains("<string>development</string>") ? Push.Env.apnsSandbox : Push.Env.apns
    }
}
