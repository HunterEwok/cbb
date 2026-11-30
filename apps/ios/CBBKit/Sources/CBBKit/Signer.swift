// SPDX-License-Identifier: AGPL-3.0-only

import Crypto
import Foundation

/// A P-256 key that signs for the engine: a software key in tests, a key
/// in the Secure Enclave in the app, which never leaves it.
public protocol CertificateSigner {
    /// The public key as a SubjectPublicKeyInfo, DER.
    var publicKeyDER: Data { get }
    /// An ECDSA signature with SHA-256 over data, DER.
    func signature(for data: Data) throws -> Data
    /// An ECDSA signature, DER, of a SHA-256 digest: what the engine's
    /// signing callback asks for; not every key gives one.
    func signature(digest: Data) throws -> Data
}

/// What a key that signs only whole data answers for a digest.
public struct WholeDataOnly: Error, CustomStringConvertible {
    public var description: String { "this key signs only whole data" }
}

public extension CertificateSigner {
    func signature(digest _: Data) throws -> Data { throw WholeDataOnly() }
}

/// A software P-256 key as a CertificateSigner, for the tests; with an
/// engine it signs digests too.
public struct SoftwareSigner: CertificateSigner, Sendable {
    public let key: P256.Signing.PrivateKey
    public let engine: Engine?
    public init(_ key: P256.Signing.PrivateKey = .init(), engine: Engine? = nil) { (self.key, self.engine) = (key, engine) }
    public var publicKeyDER: Data { key.publicKey.derRepresentation }
    public func signature(for data: Data) throws -> Data { try key.signature(for: data).derRepresentation }

    /// An ECDSA signature, DER, of a SHA-256 digest, as the engine asks its
    /// host for one (host.sign_digest).
    public func signature(digest: Data) throws -> Data {
        guard let engine else { throw WholeDataOnly() }
        var r = Cbb_Api_V1_HostSignDigest()
        (r.pkcs8, r.digest) = (key.derRepresentation, digest)
        return try engine.ask(.hostSignDigest(r), "host.sign_digest") { if case let .hostSignDigest(a) = $0 { a.sig } else { nil } }
    }
}
