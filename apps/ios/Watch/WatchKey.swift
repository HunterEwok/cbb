// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CryptoKit
import Foundation
import LocalAuthentication
import Security

/// The watch's key (docs/protocol.md, section 10; D-146): a P-256 key in the
/// watch's Secure Enclave, made as the iPhone's (KeychainIdentity) with each
/// request to be added, by which the group knows the watch once it is in.
/// The watch's place in the group sits in the defaults.
enum WatchKey {
    enum Failure: Error, Equatable {
        /// The watch has no passcode, or its wrist detection is off.
        case notProtected
        /// No Secure Enclave here, as in the simulator.
        case noSecureEnclave
        case keychain(OSStatus)
        /// The watch keeps no password of its iPhone's key.
        case noKey
        /// An answer to another request than the watch's last.
        case notAsked
    }

    private static let service = "tools.cbb.watch"
    static let memberLabel = "tools.cbb.watch.member"
    private static let pendingDeviceKey = "watchPendingDevice", admissionKey = "watchAdmission"

    /// Whether the watch has a passcode and is on the wrist with wrist
    /// detection on: watchOS fails this policy once the watch noticed it
    /// left the wrist, and without a passcode.
    static func protected() -> Bool {
        var error: NSError?
        return LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithWristDetection, error: &error)
    }

    /// Makes a new key for the iPhone to add, under a new device ID, and
    /// returns what the phone needs: the ID, the watch's name and the key's
    /// SubjectPublicKeyInfo.
    static func request(name: String) throws -> WatchState.KeyRequest {
        guard protected() else { throw Failure.notProtected }
        guard SecureEnclave.isAvailable else { throw Failure.noSecureEnclave }
        // It signs without the person, as the iPhone's does, so that the
        // watch syncs on its own network with its screen off; after the
        // first unlock, on this watch only.
        KeychainIdentity.removeKey(label: memberLabel)
        let key = try SecKeySigner(KeychainIdentity.makeKey(label: memberLabel, secureEnclave: true))
        let device = (0..<16).map { _ in String(format: "%02x", UInt8.random(in: 0...255)) }.joined()
        UserDefaults.standard.set(device, forKey: pendingDeviceKey)
        return WatchState.KeyRequest(device: device, name: name, key: key.publicKeyDER)
    }

    /// Takes the iPhone's answer to the last request; an answer to another
    /// one is refused.
    static func admit(_ a: WatchState.Admission) throws {
        guard a.request ?? a.device == UserDefaults.standard.string(forKey: pendingDeviceKey) else { throw Failure.notAsked }
        UserDefaults.standard.removeObject(forKey: pendingDeviceKey)
        UserDefaults.standard.set(try JSONEncoder().encode(a), forKey: admissionKey)
    }

    /// The watch's place in the group, once the root added it.
    static var admission: WatchState.Admission? {
        UserDefaults.standard.data(forKey: admissionKey).flatMap { try? JSONDecoder().decode(WatchState.Admission.self, from: $0) }
    }

    /// The watch's key in the group, for its own network; nil in no group.
    static func memberKey() throws -> SecKeySigner? {
        guard admission != nil, let k = try KeychainIdentity.loadKey(label: memberLabel) else { return nil }
        return try SecKeySigner(k)
    }

    /// Forgets the key and the admission, as when the phone left the group
    /// it added the watch to.
    static func forget() {
        KeychainIdentity.removeKey(label: memberLabel)
        UserDefaults.standard.removeObject(forKey: pendingDeviceKey)
        UserDefaults.standard.removeObject(forKey: admissionKey)
    }

    /// The password of the phone's root or admin key (D-145), which the
    /// phone handed the watch: kept while the watch is unlocked, on this
    /// watch only, with the group it is for.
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
