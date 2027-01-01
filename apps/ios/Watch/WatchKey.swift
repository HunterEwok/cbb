// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import LocalAuthentication
import Security

/// What the watch keeps in its keychain beside its engine's key (AppFolder):
/// the password of its iPhone's group key.
enum WatchKey {
    enum Failure: Error, Equatable {
        /// The watch has no passcode, or its wrist detection is off.
        case notProtected
        case keychain(OSStatus)
        /// The watch keeps no password of its iPhone's key.
        case noKey
    }

    private static let service = "tools.cbb.watch"

    /// Whether the watch has a passcode and is on the wrist with wrist
    /// detection on: watchOS fails this policy once the watch noticed it
    /// left the wrist, and without a passcode.
    static func protected() -> Bool {
        #if targetEnvironment(simulator)
        // It has neither, and its keys are in a file to the group.
        return true
        #else
        var error: NSError?
        return LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithWristDetection, error: &error)
        #endif
    }

    /// Deletes the key and the place in the group that a watch of CBB 0.6
    /// kept: its group is over.
    static func eraseOld() {
        KeychainIdentity.removeKey(label: "tools.cbb.watch.member")
        for key in ["watchPendingDevice", "watchAdmission"] { UserDefaults.standard.removeObject(forKey: key) }
    }

    /// The password of the phone's group key, which the phone handed the
    /// watch: kept while the watch is unlocked, on this watch only, with
    /// the group it is for.
    private static let passwordAccount = "phone-key-password", passwordGroupKey = "watchPasswordGroup"

    static func keepPassword(_ p: WatchState.Password) throws {
        try store(p.password, account: passwordAccount)
        UserDefaults.standard.set(p.group, forKey: passwordGroupKey)
    }

    /// The password and the group it is for; nil without one.
    static var password: WatchState.Password? {
        guard let group = UserDefaults.standard.string(forKey: passwordGroupKey), let p = load(account: passwordAccount) else { return nil }
        return WatchState.Password(group: group, password: p)
    }

    static func forgetPassword() {
        remove(account: passwordAccount)
        UserDefaults.standard.removeObject(forKey: passwordGroupKey)
    }

    private static func query(_ account: String) -> [String: Any] {
        [kSecClass as String: kSecClassGenericPassword, kSecAttrService as String: service, kSecAttrAccount as String: account]
    }

    private static func store(_ data: Data, account: String) throws {
        remove(account: account)
        var q = query(account)
        q[kSecValueData as String] = data
        q[kSecAttrAccessible as String] = kSecAttrAccessibleWhenUnlockedThisDeviceOnly
        let status = SecItemAdd(q as CFDictionary, nil)
        guard status == errSecSuccess else { throw Failure.keychain(status) }
    }

    private static func load(account: String) -> Data? {
        var q = query(account)
        q[kSecReturnData as String] = true
        var out: AnyObject?
        return SecItemCopyMatching(q as CFDictionary, &out) == errSecSuccess ? out as? Data : nil
    }

    private static func remove(account: String) {
        SecItemDelete(query(account) as CFDictionary)
    }
}
