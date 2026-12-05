// SPDX-License-Identifier: AGPL-3.0-only

import CryptoKit
import Foundation
import LocalAuthentication
import Security

/// The watch's key (docs/protocol.md, section 10, "Watches"; D-140): a
/// P-256 key in the watch's Secure Enclave, usable only while the watch is
/// unlocked, which the root phone adds to the group as the watch's device
/// key, and which signs as an admin's once the root makes the watch one.
/// The key's blob, which only this Secure Enclave can use, sits in the
/// keychain; the watch's place in the group in the defaults.
enum WatchKey {
    enum Failure: Error, Equatable {
        /// The watch has no passcode, or its wrist detection is off.
        case notProtected
        /// No Secure Enclave here, as in the simulator.
        case noSecureEnclave
        case keychain(OSStatus)
        /// The watch is in no group yet.
        case noKey
    }

    private static let service = "tools.cbb.watch"
    /// The key the watch offered and the root has not added yet, and the
    /// one in the group.
    private static let pendingAccount = "admin-key-pending", adminAccount = "admin-key"
    /// The member key for the watch's own network (D-146): pending until
    /// the root added the watch with it, then the one in the group.
    private static let pendingMemberAccount = "member-key-pending", memberAccount = "member-key"
    private static let pendingDeviceKey = "watchPendingDevice", admissionKey = "watchAdmission"

    /// Whether the watch has a passcode and is on the wrist with wrist
    /// detection on: watchOS fails this policy once the watch noticed it
    /// left the wrist, and without a passcode.
    static func protected() -> Bool {
        var error: NSError?
        return LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithWristDetection, error: &error)
    }

    /// Makes a new key for the root to add, under a new device ID, and
    /// returns what the phone needs: the ID, the watch's name and the key's
    /// SubjectPublicKeyInfo. An earlier pending key goes; the key in the
    /// group stays until the new one is added.
    static func request(name: String) throws -> WatchState.KeyRequest {
        guard protected() else { throw Failure.notProtected }
        guard SecureEnclave.isAvailable else { throw Failure.noSecureEnclave }
        var error: Unmanaged<CFError>?
        guard let access = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, .privateKeyUsage, &error) else {
            throw error.map { $0.takeRetainedValue() as Error } ?? Failure.noSecureEnclave
        }
        let key = try SecureEnclave.P256.Signing.PrivateKey(accessControl: access)
        // The member key signs without the person, as the iPhone's does, so
        // that the watch syncs on its own network with its screen off;
        // after the first unlock, on this watch only.
        guard let memberAccess = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly, .privateKeyUsage, &error) else {
            throw error.map { $0.takeRetainedValue() as Error } ?? Failure.noSecureEnclave
        }
        let member = try SecureEnclave.P256.Signing.PrivateKey(accessControl: memberAccess)
        try store(key.dataRepresentation, account: pendingAccount)
        try store(member.dataRepresentation, account: pendingMemberAccount)
        let device = (0..<16).map { _ in String(format: "%02x", UInt8.random(in: 0...255)) }.joined()
        UserDefaults.standard.set(device, forKey: pendingDeviceKey)
        return WatchState.KeyRequest(device: device, name: name, key: key.publicKey.derRepresentation,
                                     member: member.publicKey.derRepresentation)
    }

    /// Makes a new key for the root to take in place of the admin key it
    /// took back, under the watch's own device ID in the group (D-144); the
    /// old key stays until the root's answer. Refuses another device's ID.
    static func renew(device: String, name: String) throws -> WatchState.KeyRequest {
        guard let a = admission, a.device == device else { throw Failure.noKey }
        guard protected() else { throw Failure.notProtected }
        guard SecureEnclave.isAvailable else { throw Failure.noSecureEnclave }
        var error: Unmanaged<CFError>?
        guard let access = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, .privateKeyUsage, &error) else {
            throw error.map { $0.takeRetainedValue() as Error } ?? Failure.noSecureEnclave
        }
        let key = try SecureEnclave.P256.Signing.PrivateKey(accessControl: access)
        try store(key.dataRepresentation, account: pendingAccount)
        remove(account: pendingMemberAccount)
        UserDefaults.standard.set(device, forKey: pendingDeviceKey)
        return WatchState.KeyRequest(device: device, name: name, key: key.publicKey.derRepresentation)
    }

    /// Takes the root's answer to the pending request: the pending key
    /// becomes the admin key. An answer for another request is refused.
    static func admit(_ a: WatchState.Admission) throws {
        guard a.request ?? a.device == UserDefaults.standard.string(forKey: pendingDeviceKey), let blob = load(account: pendingAccount) else {
            throw Failure.keychain(errSecItemNotFound)
        }
        try store(blob, account: adminAccount)
        remove(account: pendingAccount)
        // A renewal (D-144) brings no member key: the one in the group stays.
        if let member = load(account: pendingMemberAccount) {
            try store(member, account: memberAccount)
            remove(account: pendingMemberAccount)
        }
        UserDefaults.standard.removeObject(forKey: pendingDeviceKey)
        UserDefaults.standard.set(try JSONEncoder().encode(a), forKey: admissionKey)
    }

    /// The watch's place in the group, once the root added it.
    static var admission: WatchState.Admission? {
        UserDefaults.standard.data(forKey: admissionKey).flatMap { try? JSONDecoder().decode(WatchState.Admission.self, from: $0) }
    }

    /// The key in the group, for signing; nil without one.
    static func adminKey() throws -> SecureEnclave.P256.Signing.PrivateKey? {
        guard let blob = load(account: adminAccount) else { return nil }
        return try SecureEnclave.P256.Signing.PrivateKey(dataRepresentation: blob)
    }

    /// The member key in the group, for the watch's own network (D-146);
    /// nil for a watch the root added before it.
    static func memberKey() throws -> SecureEnclave.P256.Signing.PrivateKey? {
        guard let blob = load(account: memberAccount) else { return nil }
        return try SecureEnclave.P256.Signing.PrivateKey(dataRepresentation: blob)
    }

    /// Forgets the keys, the pending ones and the admission, as when the
    /// phone left the group the root added the watch to.
    static func forget() {
        remove(account: adminAccount)
        remove(account: pendingAccount)
        remove(account: memberAccount)
        remove(account: pendingMemberAccount)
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
