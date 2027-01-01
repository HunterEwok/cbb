// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import os
import Security
import UIKit
import UserNotifications

/// Push to this phone while the app is closed (docs/wake.md): asks iOS for the
/// device token and tells the engine, which gets the address by which the
/// group's devices wake the phone. iOS gives the token anew at each start, and
/// each engine that runs a group hears it.
@MainActor
final class PushSetup: ObservableObject {
    static let shared = PushSetup()

    /// Whether push is on: it follows iOS's permission (SE3).
    static let onKey = "push.on"

    private static let log = Logger(subsystem: "tools.cbb", category: "push")

    /// The push keychain group: set in release builds, empty in debug ones
    /// signed ad hoc, which have neither the entitlement nor push.
    nonisolated static var accessGroup: String? {
        (Bundle.main.object(forInfoDictionaryKey: "CBBPushKeychain") as? String).flatMap { $0.isEmpty ? nil : $0 }
    }

    /// Why no push wakes this phone though it is on, for Settings.
    @Published private(set) var problem: String?
    /// What iOS gave since the app started.
    private var token: Data?
    /// The engine hears one after another, so that an older word never comes
    /// after a newer one.
    private var telling: Task<Void, Never>?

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
        if on { return ask() }
        UIApplication.shared.unregisterForRemoteNotifications()
        token = nil
        tell()
    }

    /// An engine runs a group now.
    func joined() {
        guard Self.accessGroup != nil else { return }
        if on, token == nil { ask() } else { tell() }
    }

    /// The app is back on the screen: what did not work is tried again.
    func again() { if problem != nil { joined() } }

    /// Tells the engine how iOS wakes this phone, or that it does not. The
    /// answer comes once the group's devices have an address for it.
    private func tell() {
        var push = Cbb_Api_V1_HostPush()
        if on {
            guard let token else { return }
            if Self.development() { push.appleSandbox = token } else { push.apple = token }
        }
        telling = Task { [push, before = telling] in
            await before?.value
            do {
                try await AppModel.shared.group.wakes(by: push)
                problem = nil
            } catch { fail(error) }
        }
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
        self.token = token
        tell()
    }

    func failed(_ error: Error) { fail(error) }

    /// The phone left its group: iOS drops the token, and the address that
    /// the group's devices have wakes nobody.
    func left() {
        guard Self.accessGroup != nil else { return }
        UIApplication.shared.unregisterForRemoteNotifications()
        (token, problem) = (nil, nil)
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

    /// Whether this build was signed for Apple's push service for developers:
    /// its provisioning profile says `development`. App Store and TestFlight
    /// builds carry no profile.
    nonisolated static func development() -> Bool {
        guard let url = Bundle.main.url(forResource: "embedded", withExtension: "mobileprovision"),
              let data = try? Data(contentsOf: url),
              let text = String(data: data, encoding: .isoLatin1),
              let key = text.range(of: "<key>aps-environment</key>") else { return false }
        let rest = text[key.upperBound...].prefix(80)
        return rest.contains("<string>development</string>")
    }
}
