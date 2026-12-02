// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation
#if canImport(Security)
import Security
#endif

/// The app's folders and the key of its member folder (docs/cryptography.md,
/// "Keys"): the folders stay out of the device's backups and closed until
/// the phone is first unlocked, and the key that wraps the engine's local
/// key lives in the keychain of this device only, never in the folder, so
/// that the folder alone opens nothing.
public enum AppFolder {
    /// Keeps dir out of the device's backups and gives the files made in
    /// it the protection that opens them once the phone was first unlocked
    /// (the background sync reads them while it is locked). A file system
    /// without protection classes, as a Mac's for the tests, keeps only the
    /// exclusion.
    public static func protect(_ dir: URL) {
        #if canImport(Darwin)
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        var d = dir
        try? d.setResourceValues(values)
        #if os(iOS) || os(watchOS)
        try? FileManager.default.setAttributes([.protectionKey: FileProtectionType.completeUntilFirstUserAuthentication],
                                               ofItemAtPath: dir.path)
        #endif
        #endif
    }

    #if canImport(Security) && canImport(Network)
    /// The keychain item of the member folder's key.
    public static let keyService = "tools.cbb.folder"

    /// The member folder's key (EngineConfig.folder_key, 32 bytes): the one
    /// the keychain keeps, or a new one it keeps from now on. Empty when the
    /// keychain cannot answer now (before the first unlock, say): the engine
    /// then opens nothing a key wrapped, and the app tries again. A key is
    /// never made over one the keychain could not read.
    public static func key() -> Data {
        var q = KeychainIdentity.inGroup([kSecClass: kSecClassGenericPassword, kSecAttrService: keyService, kSecAttrAccount: "key"])
        var read = q
        read[kSecReturnData] = true
        var out: CFTypeRef?
        switch SecItemCopyMatching(read as CFDictionary, &out) {
        case errSecSuccess:
            return (out as? Data).flatMap { $0.count == 32 ? $0 : nil } ?? Data()
        case errSecItemNotFound:
            var key = Data(count: 32)
            let ok = key.withUnsafeMutableBytes { SecRandomCopyBytes(kSecRandomDefault, 32, $0.baseAddress!) } == errSecSuccess
            guard ok else { return Data() }
            q[kSecValueData] = key
            q[kSecAttrAccessible] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            // Added, never updated: a key another start kept first wins.
            let s = SecItemAdd(q as CFDictionary, nil)
            if s == errSecDuplicateItem { return Self.key() }
            return s == errSecSuccess ? key : Data()
        default:
            return Data()
        }
    }
    #endif
}
