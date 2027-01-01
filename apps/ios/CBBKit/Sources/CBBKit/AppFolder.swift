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
    /// exclusion. Without whileLocked they close each time the phone is
    /// locked, and one that is open then can still be written to its end.
    public static func protect(_ dir: URL, whileLocked: Bool = true) {
        #if canImport(Darwin)
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        var d = dir
        try? d.setResourceValues(values)
        #if os(iOS) || os(watchOS)
        try? FileManager.default.setAttributes([.protectionKey: whileLocked ? FileProtectionType.completeUntilFirstUserAuthentication : .completeUnlessOpen],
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
    public static func key() -> Data { key(keychain) }

    /// What keeps the key: the keychain, or a stand-in for it in the tests.
    struct Keeper {
        var read: () -> (status: OSStatus, key: Data?)
        /// Adds, and never updates: a key another start kept first wins.
        var add: (Data) -> OSStatus
    }

    static func key(_ keeper: Keeper) -> Data {
        let kept = keeper.read()
        if kept.status == errSecSuccess { return whole(kept.key) }
        guard kept.status == errSecItemNotFound else { return Data() }
        var key = Data(count: 32)
        let random = key.withUnsafeMutableBytes { SecRandomCopyBytes(kSecRandomDefault, 32, $0.baseAddress!) }
        guard random == errSecSuccess else { return Data() }
        switch keeper.add(key) {
        case errSecSuccess: return key
        case errSecDuplicateItem: return whole(keeper.read().key)
        default: return Data()
        }
    }

    private static func whole(_ key: Data?) -> Data { key.flatMap { $0.count == 32 ? $0 : nil } ?? Data() }

    private static var keychain: Keeper {
        let item = KeychainIdentity.inGroup([kSecClass: kSecClassGenericPassword, kSecAttrService: keyService, kSecAttrAccount: "key"])
        return Keeper(read: {
            var out: CFTypeRef?
            let status = SecItemCopyMatching(item.merging([kSecReturnData: true]) { $1 } as CFDictionary, &out)
            return (status, out as? Data)
        }, add: { key in
            let kept: [CFString: Any] = [kSecValueData: key, kSecAttrAccessible: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly]
            return SecItemAdd(item.merging(kept) { $1 } as CFDictionary, nil)
        })
    }
    #endif
}
