// SPDX-License-Identifier: AGPL-3.0-only

#if os(iOS)
import Foundation
import LocalAuthentication
import Security

/// The application password of a root or admin key in the Secure Enclave
/// (D-145): 32 random bytes that the key takes as it is made and asks for
/// before each signature. The phone keeps it in the keychain behind Face
/// ID, Touch ID or the passcode, beside the key, so that its own signatures
/// still need its person; the person's Apple Watch keeps a copy and sends it
/// with an action it confirmed on the wrist, so that the phone signs that
/// action while it is locked in a pocket.
public enum KeyPassword {
    public enum Failure: Error { case keychain(OSStatus), random(OSStatus) }

    /// A new password.
    public static func random() throws -> Data {
        var p = Data(count: 32)
        let status = p.withUnsafeMutableBytes { SecRandomCopyBytes(kSecRandomDefault, 32, $0.baseAddress!) }
        guard status == errSecSuccess else { throw Failure.random(status) }
        return p
    }

    /// Keeps the password of the key under label, in place of an earlier
    /// one: it opens only after the person, and only while the phone has a
    /// passcode.
    public static func save(_ password: Data, label: String) throws {
        remove(label: label)
        var error: Unmanaged<CFError>?
        guard let access = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenPasscodeSetThisDeviceOnly, .userPresence, &error) else {
            throw error!.takeRetainedValue() as Error
        }
        var q = query(label)
        q[kSecValueData] = password
        q[kSecAttrAccessControl] = access
        let status = SecItemAdd(KeychainIdentity.inGroup(q) as CFDictionary, nil)
        guard status == errSecSuccess else { throw Failure.keychain(status) }
    }

    /// The password of the key under label, opened with an authentication
    /// context the person already passed; nil when the key has none, as a
    /// key made before D-145.
    public static func load(label: String, context: LAContext) throws -> Data? {
        var q = query(label)
        q[kSecReturnData] = true
        q[kSecUseAuthenticationContext] = context
        var out: CFTypeRef?
        let status = SecItemCopyMatching(KeychainIdentity.inGroup(q) as CFDictionary, &out)
        if status == errSecItemNotFound { return nil }
        guard status == errSecSuccess, let d = out as? Data else { throw Failure.keychain(status) }
        return d
    }

    /// Whether the key under label has a password, asking no one: the
    /// keychain answers that it would need the person for one that is
    /// there.
    public static func exists(label: String) -> Bool {
        let context = LAContext()
        context.interactionNotAllowed = true
        var q = query(label)
        q[kSecUseAuthenticationContext] = context
        let status = SecItemCopyMatching(KeychainIdentity.inGroup(q) as CFDictionary, nil)
        return status == errSecSuccess || status == errSecInteractionNotAllowed
    }

    public static func remove(label: String) {
        SecItemDelete(KeychainIdentity.inGroup(query(label)) as CFDictionary)
    }

    private static func query(_ label: String) -> [CFString: Any] {
        [kSecClass: kSecClassGenericPassword, kSecAttrService: "tools.cbb.key-password", kSecAttrAccount: label]
    }
}
#endif
