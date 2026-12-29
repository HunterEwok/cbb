// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// cbb-owner-key: the owner key of a group in the Secure Enclave of a Mac.
//
// The service runs outside the person's session and cannot ask them for a
// finger, and Rust has no open way to these keys. So cbb agent, which runs in
// the session, starts this program when the service needs it. It opens no
// file and no connection, and takes no arguments; cbb-owner-key version says
// its version and ends.
//
// Requests come on standard input, answers go to standard output. Each is a
// frame: four bytes of length, the most significant first, and that many
// bytes of JSON in UTF-8, at most 128 KiB. Bytes in the JSON are Base64.
//
//   {"id":1,"do":"make"}
//   {"id":2,"do":"sign","key":"…","bytes":"…","reason":"…","ask_again":true}
//   {"id":2,"do":"cancel"}
//
//   {"id":1,"outcome":"done","key":"…","public_key":"…"}
//   {"id":2,"outcome":"done","signature":"…"}
//   {"id":2,"outcome":"declined"}
//   {"id":2,"outcome":"failed","cause":{"type":"…","code":-1004,"message":"…"}}
//
// - make gives the reference of the new key, key, and its public key. Nobody
//   is asked. The chip keeps nothing: a key is deleted with its reference.
// - sign asks the person, who reads reason ("cbb-owner-key is trying to …"),
//   and signs up to 64 KiB as they are. One confirmation serves for 30
//   seconds; ask_again asks anew.
// - cancel takes away the question of the signature with the same id. It has
//   no answer of its own: the signature is answered with declined, unless it
//   was answered before.
// - Every make and sign has one answer, in any order. The outcomes are done,
//   declined, lost (the chip does not have this key), unsupported (it makes no
//   such keys) and failed (this time). The last three carry the system's cause.
//
// The program ends when standard input closes, which takes a question from
// the screen, and 30 seconds after the last confirmation. A request without an
// answer when it ended was not carried out: it is for the next start. What is
// no frame ends it with status 2 and a line on standard error.

import Foundation

struct OwnerKeyRequest: Codable, Equatable {
    enum Action: String, Codable { case make, sign, cancel }

    var id: UInt64
    var action: Action
    var key: Data?
    var bytes: Data?
    var reason: String?
    var askAgain: Bool?

    enum CodingKeys: String, CodingKey {
        case id, action = "do", key, bytes, reason, askAgain = "ask_again"
    }
}

struct OwnerKeyAnswer: Codable, Equatable {
    enum Outcome: String, Codable { case done, declined, lost, unsupported, failed }

    var id: UInt64
    var outcome: Outcome
    var key: Data?
    var publicKey: Data?
    var signature: Data?
    var cause: ChipCause?

    enum CodingKeys: String, CodingKey {
        case id, outcome, key, publicKey = "public_key", signature, cause
    }
}

extension OwnerKeyAnswer {
    init(id: UInt64, _ failure: ChipFailure) {
        switch failure {
        case .declined: self.init(id: id, outcome: .declined)
        case let .lost(cause): self.init(id: id, outcome: .lost, cause: cause)
        case let .unsupported(cause): self.init(id: id, outcome: .unsupported, cause: cause)
        case let .failed(cause): self.init(id: id, outcome: .failed, cause: cause)
        }
    }
}

/// Frames on a pipe.
enum OwnerKeyFrames {
    static let most = 128 << 10

    struct Broken: Error { let why: String }

    /// The next frame, or nil at the end of the pipe.
    static func read(_ from: FileHandle) throws -> Data? {
        guard let head = try exactly(4, from) else { return nil }
        let count = head.reduce(0) { $0 << 8 | Int($1) }
        guard count <= most else { throw Broken(why: "a frame of \(count) bytes") }
        guard let body = try exactly(count, from) else { throw Broken(why: "a frame without its bytes") }
        return body
    }

    static func write(_ body: Data, _ to: FileHandle) throws {
        let count = UInt32(body.count)
        try to.write(contentsOf: Data([24, 16, 8, 0].map { UInt8(truncatingIfNeeded: count >> $0) }) + body)
    }

    /// The next count bytes; nil when the pipe ended before the first.
    private static func exactly(_ count: Int, _ from: FileHandle) throws -> Data? {
        var all = Data()
        while all.count < count {
            guard let part = try from.read(upToCount: count - all.count), !part.isEmpty else {
                if all.isEmpty { return nil }
                throw Broken(why: "\(all.count) bytes of \(count)")
            }
            all += part
        }
        return all
    }
}

/// Carries out the requests of one pipe with one chip.
final class OwnerKeyProgram<Chip: OwnerChip>: @unchecked Sendable {
    private let owner: ChipOwnerKey<Chip>
    private let requests: FileHandle
    private let answers: FileHandle
    private let lock = NSLock()
    /// The signature that waits.
    private var signing: UInt64?

    /// `expired` is called once the time of a confirmation is over.
    init(_ chip: Chip, requests: FileHandle, answers: FileHandle, lasts: Duration = .seconds(30), expired: @escaping @Sendable () -> Void) {
        owner = ChipOwnerKey(chip, lasts: lasts, expired: expired)
        (self.requests, self.answers) = (requests, answers)
    }

    /// Serves until the requests end.
    func run() throws {
        defer {
            owner.cancel()
            owner.forgetConfirmation()
        }
        while let body = try OwnerKeyFrames.read(requests) {
            let request: OwnerKeyRequest
            do {
                request = try JSONDecoder().decode(OwnerKeyRequest.self, from: body)
            } catch {
                throw OwnerKeyFrames.Broken(why: "no request: \(error)")
            }
            take(request)
        }
    }

    private func take(_ r: OwnerKeyRequest) {
        switch r.action {
        case .make:
            do {
                let key = try owner.make()
                give(OwnerKeyAnswer(id: r.id, outcome: .done, key: key.reference, publicKey: key.publicKey))
            } catch {
                give(OwnerKeyAnswer(id: r.id, error as? ChipFailure ?? .failed(ChipCause(error))))
            }
        case .sign:
            guard let key = r.key, let bytes = r.bytes, let reason = r.reason, !reason.isEmpty else {
                return give(OwnerKeyAnswer(id: r.id, .failed(.own("sign needs key, bytes and reason"))))
            }
            let first = lock.withLock { () -> Bool in
                guard signing == nil else { return false }
                signing = r.id
                return true
            }
            guard first else { return give(OwnerKeyAnswer(id: r.id, .failed(.own("another signature waits for the person")))) }
            owner.sign(bytes, with: key, reason: reason, askAgain: r.askAgain ?? false) { [self] result in
                lock.withLock { signing = nil }
                switch result {
                case let .success(signed): give(OwnerKeyAnswer(id: r.id, outcome: .done, signature: signed.signature))
                case let .failure(failure): give(OwnerKeyAnswer(id: r.id, failure))
                }
            }
        case .cancel:
            if lock.withLock({ signing == r.id }) { owner.cancel() }
        }
    }

    private func give(_ answer: OwnerKeyAnswer) {
        // Without a reader the requests end too.
        lock.withLock { try? OwnerKeyFrames.write(JSONEncoder().encode(answer), answers) }
    }
}
