// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The owner key of a group, born in the chip of an iPhone, an iPad or a Mac
// and never outside it. The file uses nothing else of the kit: the Mac's
// cbb-owner-key (apps/macos/OwnerKey) is compiled from it too, without the
// Rust core.

import Dispatch
import Foundation

/// What went wrong, as the system said it: for the log, and for the app to
/// show in debug mode.
public struct ChipCause: Error, Equatable, Sendable, Codable {
    /// The domain or the type of the system's error.
    public var type: String
    public var code: Int
    public var message: String

    public init(type: String, code: Int, message: String) { (self.type, self.code, self.message) = (type, code, message) }

    public init(_ error: Error) {
        let e = error as NSError
        // Swift errors, such as CryptoKit's, have their case only here.
        self.init(type: e.domain, code: e.code, message: "\(e.localizedDescription) (\(String(reflecting: error)))")
    }

    /// The same, with what else is known of it.
    func adding(_ more: String) -> ChipCause { ChipCause(type: type, code: code, message: "\(message); \(more)") }

    /// A fault this file finds itself.
    static func own(_ message: String) -> ChipCause { ChipCause(type: "cbb", code: 0, message: message) }
}

/// Why there is no key or no signature.
public enum ChipFailure: Error, Equatable, Sendable {
    /// The person did not confirm, or the app took the question away.
    case declined
    /// The chip does not have this key any more, or never had it.
    case lost(ChipCause)
    /// This chip makes no such keys or signatures; trying again is no use.
    case unsupported(ChipCause)
    /// It did not work this time.
    case failed(ChipCause)
}

/// A signer's refusal that may mean a key of another chip, or that the chip
/// signs nothing now: the system does not say which.
public struct ChipDoubt: Error, Equatable, Sendable {
    public var cause: ChipCause

    public init(_ cause: ChipCause) { self.cause = cause }
}

/// A question to the person and, once they confirmed, the proof of it that
/// the chip takes.
public protocol ChipConfirmation: AnyObject, Sendable {
    /// Asks once; answers on any thread, with nil when the person confirmed.
    func ask(_ reason: String, _ answered: @escaping @Sendable (ChipFailure?) -> Void)
    /// Takes the question from the screen, and the confirmation from the
    /// chip. On any thread, more than once too.
    func forget()
}

/// The chip, or a stand-in for it in the tests.
public protocol OwnerChip: Sendable {
    associatedtype Confirmation: ChipConfirmation
    /// A key of its own, made without asking the person.
    func make() throws -> ChipKey
    func confirmation() -> Confirmation
    /// The signer of the key that `reference` names, which signs once
    /// `confirmation` was confirmed. Asks nobody. Signing throws ChipDoubt
    /// when the refusal does not tell a lost key from a chip that fails.
    func signer(_ reference: Data, _ confirmation: Confirmation) throws -> (Data) throws -> Data
    /// Makes a key like the owner's that asks nobody, signs with it and drops
    /// it; throws when the chip does not do that now.
    func trial() throws
}

/// A new key.
public struct ChipKey: Equatable, Sendable {
    /// Names the key to the chip that made it and is of no use to any other:
    /// Apple's encrypted block. Whoever drops it has deleted the key, since
    /// the chip itself keeps nothing.
    public var reference: Data
    public var publicKey: Data

    public init(reference: Data, publicKey: Data) { (self.reference, self.publicKey) = (reference, publicKey) }
}

/// Makes owner keys in a chip and signs with them, after the person confirmed.
///
/// One confirmation serves for 30 seconds, as on every device, and is
/// forgotten then. One signature is made at a time.
public final class ChipOwnerKey<Chip: OwnerChip>: @unchecked Sendable {
    /// The lengths of ML-DSA-87 (FIPS 204, table 2).
    public static var publicKeyLength: Int { 2592 }
    public static var signatureLength: Int { 4627 }
    /// The most bytes to sign.
    public static var most: Int { 64 << 10 }

    /// A signature, and the confirmation it was made with: on a phone the
    /// closure of the group is sealed with the same one (OwnerKey).
    public struct Signed: Sendable {
        public let signature: Data
        public let confirmation: Chip.Confirmation
    }

    public typealias Answer = @Sendable (Result<Signed, ChipFailure>) -> Void

    private final class Request: Sendable {
        let confirmation: Chip.Confirmation
        let answer: Answer
        init(_ confirmation: Chip.Confirmation, _ answer: @escaping Answer) { (self.confirmation, self.answer) = (confirmation, answer) }
    }

    private let chip: Chip
    private let lasts: Duration
    private let now: @Sendable () -> ContinuousClock.Instant
    private let expired: @Sendable () -> Void
    /// The chip works here, so that no call waits for it.
    private let work = DispatchQueue(label: "tools.cbb.owner-key")
    private let lock = NSLock()
    private var going: Request?
    private var kept: (confirmation: Chip.Confirmation, at: ContinuousClock.Instant)?

    /// `expired` is called when a confirmation was forgotten because its
    /// time was over.
    public init(_ chip: Chip, lasts: Duration = .seconds(30), now: @escaping @Sendable () -> ContinuousClock.Instant = { .now },
                expired: @escaping @Sendable () -> Void = {}) {
        (self.chip, self.lasts, self.now, self.expired) = (chip, lasts, now, expired)
    }

    /// A new key. The person is not asked.
    public func make() throws -> ChipKey {
        let key: ChipKey
        do { key = try chip.make() } catch { throw Self.failure(error) }
        guard key.publicKey.count == Self.publicKeyLength else {
            throw ChipFailure.unsupported(.own("a public key of \(key.publicKey.count) bytes"))
        }
        return key
    }

    /// Signs `bytes` as they are with the key of `reference`, and answers
    /// exactly once, on any thread. The person reads `reason`; with
    /// `askAgain` they are asked also within the 30 seconds.
    public func sign(_ bytes: Data, with reference: Data, reason: String, askAgain: Bool, answer: @escaping Answer) {
        guard bytes.count <= Self.most else {
            return later(answer, .failed(.own("\(bytes.count) bytes to sign, more than \(Self.most)")))
        }
        let (request, confirmed) = lock.withLock { () -> (Request?, Bool) in
            if going != nil { return (nil, false) }
            if askAgain { forgetKept() }
            let live = keptNow()
            let request = Request(live ?? chip.confirmation(), answer)
            going = request
            return (request, live != nil)
        }
        guard let request else { return later(answer, .failed(.own("another signature waits for the person"))) }
        work.async { [self] in
            let sign: (Data) throws -> Data
            do {
                sign = try chip.signer(reference, request.confirmation)
            } catch {
                return finish(request, .failure(Self.failure(error)))
            }
            if confirmed { return complete(request, bytes, sign) }
            request.confirmation.ask(reason) { [self] failure in
                work.async { [self] in
                    if let failure { return finish(request, .failure(failure)) }
                    guard keep(request) else { return }
                    complete(request, bytes, sign)
                }
            }
        }
    }

    /// Takes the question from the screen: the signature that waits is
    /// answered with `declined`, whatever the chip says later.
    public func cancel() {
        guard let request = lock.withLock({ going }) else { return }
        finish(request, .failure(.declined))
    }

    /// Forgets the confirmation before its time.
    public func forgetConfirmation() { lock.withLock { forgetKept() } }

    private func complete(_ request: Request, _ bytes: Data, _ sign: (Data) throws -> Data) {
        do {
            let signature = try signature(bytes, sign)
            guard signature.count == Self.signatureLength else {
                return finish(request, .failure(.unsupported(.own("a signature of \(signature.count) bytes"))))
            }
            finish(request, .success(Signed(signature: signature, confirmation: request.confirmation)))
        } catch {
            finish(request, .failure(Self.failure(error)))
        }
    }

    /// The signature. "Lost" sends the person to move the group with its
    /// recovery key, so a refusal in doubt means it only when the chip signs
    /// with a new key and refuses this one again.
    private func signature(_ bytes: Data, _ sign: (Data) throws -> Data) throws -> Data {
        do {
            return try sign(bytes)
        } catch let doubt as ChipDoubt {
            do { try chip.trial() } catch {
                throw ChipFailure.failed(doubt.cause.adding("a trial key did not sign either: \(ChipCause(error).message)"))
            }
        }
        do {
            return try sign(bytes)
        } catch let doubt as ChipDoubt {
            throw ChipFailure.lost(doubt.cause.adding("a trial key of this chip signed"))
        }
    }

    /// Answers request, unless it was answered: a late answer of the chip
    /// goes nowhere. A confirmation that did not end in a signature is
    /// not used again.
    private func finish(_ request: Request, _ result: Result<Signed, ChipFailure>) {
        let first = lock.withLock { () -> Bool in
            guard going === request else { return false }
            going = nil
            if case .failure = result, kept?.confirmation === request.confirmation { kept = nil }
            return true
        }
        guard first else { return }
        if case .failure = result { request.confirmation.forget() }
        request.answer(result)
    }

    /// Keeps the confirmation of request, which the person just gave, for
    /// its time; false when the request is over already.
    private func keep(_ request: Request) -> Bool {
        let c = request.confirmation
        let mine = lock.withLock { () -> Bool in
            guard going === request else { return false }
            forgetKept()
            kept = (c, now())
            return true
        }
        if mine { expire(c, after: lasts) }
        return mine
    }

    /// Forgets the confirmation c once its time is over; a signature that
    /// began within the time is finished first.
    private func expire(_ c: Chip.Confirmation, after time: Duration) {
        let (seconds, attoseconds) = time.components
        // The wall clock runs while the device sleeps.
        work.asyncAfter(wallDeadline: .now() + Double(seconds) + Double(attoseconds) * 1e-18) { [weak self] in
            guard let self else { return }
            let (used, mine) = self.lock.withLock { () -> (Bool, Bool) in
                guard self.kept?.confirmation === c else { return (false, false) }
                if self.going?.confirmation === c { return (true, false) }
                self.forgetKept()
                return (false, true)
            }
            if used { self.expire(c, after: .milliseconds(100)) }
            if mine { self.expired() }
        }
    }

    /// The confirmation while it lasts. With the lock held.
    private func keptNow() -> Chip.Confirmation? {
        guard let k = kept else { return nil }
        let age = k.at.duration(to: now())
        if age >= .zero, age < lasts { return k.confirmation }
        forgetKept()
        return nil
    }

    /// With the lock held.
    private func forgetKept() {
        kept?.confirmation.forget()
        kept = nil
    }

    private func later(_ answer: @escaping Answer, _ failure: ChipFailure) { work.async { answer(.failure(failure)) } }

    private static func failure(_ error: Error) -> ChipFailure { error as? ChipFailure ?? .failed(ChipCause(error)) }
}

/// A system without such keys: every call says why.
public struct NoOwnerChip: OwnerChip {
    public final class Confirmation: ChipConfirmation {
        public func ask(_ reason: String, _ answered: @escaping @Sendable (ChipFailure?) -> Void) { answered(.declined) }
        public func forget() {}
    }

    let cause: ChipCause

    public init(_ cause: ChipCause) { self.cause = cause }

    public func make() throws -> ChipKey { throw ChipFailure.unsupported(cause) }
    public func confirmation() -> Confirmation { Confirmation() }
    public func signer(_ reference: Data, _ confirmation: Confirmation) throws -> (Data) throws -> Data { throw ChipFailure.unsupported(cause) }
    public func trial() throws { throw ChipFailure.unsupported(cause) }
}

#if (os(iOS) || os(macOS)) && compiler(>=6.2)
import CryptoKit
import LocalAuthentication
import Security

/// The Secure Enclave, with keys of ML-DSA-87. Its signatures are the pure
/// form of FIPS 204 with an empty context, as the bus checks them.
@available(iOS 26.0, macOS 26.0, *)
public struct SecureEnclaveOwnerChip: OwnerChip {
    /// Face ID, Touch ID or the passcode, asked once for the context, which
    /// every key opened with it then takes.
    public final class Confirmation: ChipConfirmation, @unchecked Sendable {
        public let context: LAContext

        public init(_ context: LAContext = LAContext()) { self.context = context }

        public func ask(_ reason: String, _ answered: @escaping @Sendable (ChipFailure?) -> Void) {
            context.evaluatePolicy(.deviceOwnerAuthentication, localizedReason: reason) { confirmed, error in
                if confirmed { return answered(nil) }
                answered(error.map(SecureEnclaveOwnerChip.failure) ?? .failed(.own("no confirmation, and no reason")))
            }
        }

        public func forget() { context.invalidate() }
    }

    public init() {}

    public func make() throws -> ChipKey {
        #if targetEnvironment(simulator)
        throw ChipFailure.unsupported(.own("a simulator keeps its keys in software"))
        #else
        guard SecureEnclave.isAvailable else { throw ChipFailure.unsupported(.own("this device has no Secure Enclave")) }
        // The person each time. A face or a finger added later keeps the key,
        // as the passcode opens it too.
        let key = try Self.key([.privateKeyUsage, .userPresence])
        return ChipKey(reference: key.dataRepresentation, publicKey: key.publicKey.rawRepresentation)
        #endif
    }

    public func trial() throws { _ = try Self.key(.privateKeyUsage).signature(for: Data("cbb".utf8)) }

    /// A new key, which signs never while the device is locked.
    static func key(_ flags: SecAccessControlCreateFlags) throws -> SecureEnclave.MLDSA87.PrivateKey {
        var error: Unmanaged<CFError>?
        guard let access = SecAccessControlCreateWithFlags(nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, flags, &error) else {
            throw error!.takeRetainedValue() as Error
        }
        return try SecureEnclave.MLDSA87.PrivateKey(accessControl: access)
    }

    public func confirmation() -> Confirmation { Confirmation() }

    public func signer(_ reference: Data, _ confirmation: Confirmation) throws -> (Data) throws -> Data {
        let key: SecureEnclave.MLDSA87.PrivateKey
        do {
            key = try SecureEnclave.MLDSA87.PrivateKey(dataRepresentation: reference, authenticationContext: confirmation.context)
        } catch let e as NSError where e.domain == "CryptoTokenKit" && e.code == -3 {
            // TKError.corruptedData: what was kept is no reference any more.
            throw ChipFailure.lost(ChipCause(e))
        }
        return { bytes in
            do { return try key.signature(for: bytes) } catch {
                if let doubt = Self.doubt(error) { throw doubt }
                throw Self.failure(error)
            }
        }
    }

    /// The refusal of a reference that opens and does not sign, as macOS 27
    /// gives it for one with a changed bit. Apple describes neither code.
    static func doubt(_ error: Error) -> ChipDoubt? {
        let e = error as NSError
        guard e.domain == "CryptoTokenKit", e.code == -3, (e.userInfo["AKSError"] as? NSNumber)?.intValue == -536_362_989 else { return nil }
        return ChipDoubt(ChipCause(error))
    }

    /// What a refusal of the system means: the person's own is no fault.
    static func failure(_ error: Error) -> ChipFailure {
        let e = error as NSError
        if e.domain == LAError.errorDomain {
            let declined: [LAError.Code] = [.userCancel, .userFallback, .systemCancel, .appCancel, .authenticationFailed]
            if declined.contains(where: { $0.rawValue == e.code }) { return .declined }
        }
        if e.domain == NSOSStatusErrorDomain, e.code == Int(errSecUserCanceled) { return .declined }
        return .failed(ChipCause(error))
    }
}
#endif
