// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import Foundation

/// Why the key of this phone did not seal or open the keys of the group
/// owner (`Engine.OwnerHost`).
public enum OwnerKeyFailure: Error {
    /// The person did not confirm.
    case declined
    /// This phone does not have the key any more.
    case lost
    case unsupported
    case keychain(Error)
}

#if canImport(Security) && canImport(Network)
#if canImport(LocalAuthentication)
import LocalAuthentication
#endif
import Security

/// The key of this phone that the keys of the group owner are sealed to
/// (docs/bus-owner.md, "On a phone"): a P-256 key of the Secure Enclave that
/// opens only after its person. Anyone may seal to it, since that takes its
/// public half alone, so what it sealed counts only once it opened again.
public struct OwnerKey: @unchecked Sendable {
    /// ECIES as the Secure Enclave opens it: P-256, SHA-256 and AES-GCM.
    private static let algorithm = SecKeyAlgorithm.eciesEncryptionCofactorVariableIVX963SHA256AESGCM

    /// The private key with the check its person passed; nil when the
    /// keychain has none.
    private let key: SecKey?

    public init(_ key: SecKey?) { self.key = key }

    public func seal(_ bytes: Data) throws -> Data {
        guard let key else { throw OwnerKeyFailure.lost }
        guard let pub = SecKeyCopyPublicKey(key), SecKeyIsAlgorithmSupported(pub, .encrypt, Self.algorithm) else { throw OwnerKeyFailure.unsupported }
        var error: Unmanaged<CFError>?
        guard let sealed = SecKeyCreateEncryptedData(pub, Self.algorithm, bytes as CFData, &error) as Data? else {
            throw Self.failure(error!.takeRetainedValue())
        }
        return sealed
    }

    public func open(_ sealed: Data) throws -> Data {
        guard let key else { throw OwnerKeyFailure.lost }
        var error: Unmanaged<CFError>?
        guard let bytes = SecKeyCreateDecryptedData(key, Self.algorithm, sealed as CFData, &error) as Data? else {
            throw Self.failure(error!.takeRetainedValue())
        }
        return bytes
    }

    /// What a refusal of the system means: the person's own is no fault.
    static func failure(_ error: Error) -> OwnerKeyFailure {
        let e = error as NSError
        #if canImport(LocalAuthentication)
        if e.domain == LAError.errorDomain {
            let declined: [LAError.Code] = [.userCancel, .userFallback, .systemCancel, .appCancel, .authenticationFailed]
            if declined.contains(where: { $0.rawValue == e.code }) { return .declined }
        }
        #endif
        if e.domain == NSOSStatusErrorDomain {
            if e.code == Int(errSecUserCanceled) { return .declined }
            if e.code == Int(errSecItemNotFound) { return .lost }
        }
        return .keychain(error)
    }
}
#endif
