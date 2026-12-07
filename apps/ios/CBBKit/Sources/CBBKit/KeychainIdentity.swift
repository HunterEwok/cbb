// SPDX-License-Identifier: AGPL-3.0-only

#if canImport(Security) && canImport(Network)
import Crypto
import Foundation
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
import Security

/// Turns a certificate and its private key into the SecIdentity that TLS
/// presents. On a device the key lives in the Secure Enclave; the keychain
/// pairs it with its certificate.
public enum KeychainIdentity {
    public enum Failure: Error { case keychain(OSStatus), noIdentity }

    /// The keychain access group of the app's own keys and secrets
    /// (`$(AppIdentifierPrefix)tools.cbb.shared`, the bundle's
    /// `CBBSharedKeychain`), which every query of the app's names, so that
    /// an item under the same label in the push group, which the app can
    /// read too, never answers one. Nil in builds without the entitlement
    /// (debug builds signed ad hoc, the Mac, tests and tools).
    public static let accessGroup: String? =
        (Bundle.main.object(forInfoDictionaryKey: "CBBSharedKeychain") as? String).flatMap { $0.isEmpty ? nil : $0 }

    /// The query with the app's access group named, when there is one.
    public static func inGroup(_ q: [CFString: Any]) -> [CFString: Any] {
        guard let g = accessGroup else { return q }
        var q = q
        q[kSecAttrAccessGroup] = g
        return q
    }

    /// A SecKey for a software P-256 key, for tests and tools.
    public static func secKey(_ key: P256.Signing.PrivateKey) throws -> SecKey {
        var error: Unmanaged<CFError>?
        let attrs: [CFString: Any] = [kSecAttrKeyType: kSecAttrKeyTypeECSECPrimeRandom, kSecAttrKeyClass: kSecAttrKeyClassPrivate]
        guard let k = SecKeyCreateWithData(key.x963Representation as CFData, attrs as CFDictionary, &error) else {
            throw error!.takeRetainedValue() as Error
        }
        return k
    }

    /// Creates a P-256 key in the keychain under label: in the Secure
    /// Enclave with secureEnclave (on a device), a keychain key otherwise.
    /// With userPresence, a Secure Enclave key signs only after Face ID,
    /// Touch ID or the passcode (an evaluated LAContext that loadKey takes)
    /// and only while the phone is unlocked; without it the key also signs
    /// while the phone is locked, once it was unlocked after starting, so
    /// that the member key syncs in the background. With a password in
    /// place of userPresence, a Secure Enclave key signs only for an
    /// authentication context that holds that password, and asks no one,
    /// even while the phone is locked once it was unlocked after starting
    /// (D-145): the app keeps the password behind Face ID, and the person's
    /// Apple Watch keeps a copy. The rule is fixed when the key is made.
    public static func makeKey(label: String, secureEnclave: Bool = false, userPresence: Bool = false, password: Data? = nil) throws -> SecKey {
        // Only the private key is stored: a public key under the same label
        // and key hash can pair with the certificate in an identity, and TLS
        // then fails to sign with it.
        var privateAttrs: [CFString: Any] = [kSecAttrIsPermanent: true, kSecAttrLabel: label]
        var attrs: [CFString: Any] = [
            kSecAttrKeyType: kSecAttrKeyTypeECSECPrimeRandom,
            kSecAttrKeySizeInBits: 256,
            kSecPublicKeyAttrs: [kSecAttrIsPermanent: false] as [CFString: Any],
        ]
        if secureEnclave {
            // A Secure Enclave key needs an access control that allows
            // signing; it stays on this device.
            var error: Unmanaged<CFError>?
            let flags = accessFlags(userPresence: userPresence, password: password != nil)
            let when = userPresence && password == nil ? kSecAttrAccessibleWhenUnlockedThisDeviceOnly : kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            guard let access = SecAccessControlCreateWithFlags(nil, when, flags, &error) else {
                throw error!.takeRetainedValue() as Error
            }
            attrs[kSecAttrTokenID] = kSecAttrTokenIDSecureEnclave
            privateAttrs[kSecAttrAccessControl] = access
            #if canImport(LocalAuthentication)
            // The key takes its password as it is made.
            if let password {
                let context = LAContext()
                guard context.setCredential(password, type: .applicationPassword) else { throw Failure.noIdentity }
                attrs[kSecUseAuthenticationContext] = context
            }
            #endif
        } else {
            #if !os(macOS)
            privateAttrs[kSecAttrAccessible] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
            #endif
        }
        attrs[kSecPrivateKeyAttrs] = inGroup(privateAttrs)
        #if os(macOS)
        if !secureEnclave { attrs[kSecUseDataProtectionKeychain] = false }
        #endif
        var error: Unmanaged<CFError>?
        guard let key = SecKeyCreateRandomKey(attrs as CFDictionary, &error) else {
            throw error!.takeRetainedValue() as Error
        }
        return key
    }

    /// What a Secure Enclave key needs before it signs: nothing but the
    /// unlocked phone, its person (Face ID, Touch ID or the passcode), or
    /// its application password, which takes the person's place (D-145).
    static func accessFlags(userPresence: Bool, password: Bool) -> SecAccessControlCreateFlags {
        if password { return [.privateKeyUsage, .applicationPassword] }
        return userPresence ? [.privateKeyUsage, .userPresence] : .privateKeyUsage
    }

    /// An authentication context that opens a key made with password, and
    /// asks no one: a key that needs a person fails with it.
    public static func context(password: Data) throws -> AnyObject {
        #if canImport(LocalAuthentication)
        let context = LAContext()
        context.interactionNotAllowed = true
        guard context.setCredential(password, type: .applicationPassword) else { throw Failure.noIdentity }
        return context
        #else
        throw Failure.noIdentity
        #endif
    }

    /// The key that makeKey created under label, or nil.
    public static func loadKey(label: String) throws -> SecKey? { try loadKey(label: label, context: nil) }

    /// The same, signing with an authentication context: one that the
    /// user already passed signs without asking again, and one that does
    /// not allow interaction makes a key that needs the user fail instead
    /// of asking.
    public static func loadKey(label: String, context: AnyObject?) throws -> SecKey? {
        var query: [CFString: Any] = [
            kSecClass: kSecClassKey,
            kSecAttrLabel: label,
            kSecAttrKeyClass: kSecAttrKeyClassPrivate,
            kSecReturnRef: true,
        ]
        #if canImport(LocalAuthentication)
        if let context = context as? LAContext { query[kSecUseAuthenticationContext] = context }
        #endif
        #if os(macOS)
        query[kSecUseDataProtectionKeychain] = false
        #endif
        var out: CFTypeRef?
        let status = SecItemCopyMatching(inGroup(query) as CFDictionary, &out)
        if status == errSecItemNotFound { return nil }
        guard status == errSecSuccess, let out else { throw Failure.keychain(status) }
        return (out as! SecKey)
    }

    /// Whether the private key stored under label lives in the Secure
    /// Enclave, where it signs only on this device and can never be read
    /// out. The token is fixed when the key is made (kSecAttrTokenID), and
    /// the keychain item's own attributes carry it, as Apple documents; a
    /// SecKey's attributes may leave it out. The answer names what was
    /// found, for the log: the token, or why there is none.
    public static func inSecureEnclave(label: String) -> (yes: Bool, found: String) {
        var query: [CFString: Any] = [
            kSecClass: kSecClassKey,
            kSecAttrLabel: label,
            kSecAttrKeyClass: kSecAttrKeyClassPrivate,
            kSecReturnAttributes: true,
        ]
        #if os(macOS)
        query[kSecUseDataProtectionKeychain] = false
        #endif
        var out: CFTypeRef?
        let status = SecItemCopyMatching(inGroup(query) as CFDictionary, &out)
        guard status == errSecSuccess, let attrs = out as? [CFString: Any] else { return (false, "no key item (\(status))") }
        return inSecureEnclave(attributes: attrs)
    }

    /// Whether a key item's attributes name the Secure Enclave as its token;
    /// a software key's item names none.
    static func inSecureEnclave(attributes attrs: [CFString: Any]) -> (yes: Bool, found: String) {
        guard let token = attrs[kSecAttrTokenID] as? String else { return (false, "no token") }
        return (token == (kSecAttrTokenIDSecureEnclave as String), token)
    }

    /// Removes the key stored under label, before a new one replaces it.
    public static func removeKey(label: String) {
        var query: [CFString: Any] = [kSecClass: kSecClassKey, kSecAttrLabel: label]
        #if os(macOS)
        query[kSecUseDataProtectionKeychain] = false
        #endif
        SecItemDelete(inGroup(query) as CFDictionary)
    }

    /// Removes public keys stored under label, as makeKey stored them
    /// before: they could stand in for the private key in an identity.
    public static func removePublicKeys(label: String) {
        var query: [CFString: Any] = [kSecClass: kSecClassKey, kSecAttrLabel: label, kSecAttrKeyClass: kSecAttrKeyClassPublic]
        #if os(macOS)
        query[kSecUseDataProtectionKeychain] = false
        #endif
        SecItemDelete(inGroup(query) as CFDictionary)
    }

    /// Removes the certificates stored under label, before a new one
    /// replaces them.
    public static func removeCertificates(label: String) {
        var query: [CFString: Any] = [kSecClass: kSecClassCertificate, kSecAttrLabel: label]
        #if os(macOS)
        query[kSecUseDataProtectionKeychain] = false
        #endif
        SecItemDelete(inGroup(query) as CFDictionary)
    }
}
#endif
