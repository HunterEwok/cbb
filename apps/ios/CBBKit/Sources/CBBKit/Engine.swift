// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CCbbCore
import Foundation
import SwiftProtobuf

/// The app API's engine inside the app (docs/api.md, "The engine inside the
/// app"): encoded Requests in, encoded Responses out, through
/// cbb_engine_open, cbb_engine_call and cbb_engine_close of ffi/. Every
/// screen talks to the group through it; `call` blocks while the engine
/// waits for the network or a person, so the app calls it off its main
/// thread.
public final class Engine: @unchecked Sendable {
    /// What the platform does for the engine; each method may be called on
    /// any of its threads, also briefly after `close`.
    public protocol Host: AnyObject, Sendable {
        /// Signs the SHA-256 `digest` with the key whose public point is
        /// `key`: the DER signature, after asking the person when the key
        /// needs it.
        func sign(key: Data, digest: Data) throws -> Data
        /// Gets each event of the engine.
        func event(_ event: ApiEvent)
        /// Gets each line the engine logs.
        func log(_ line: String)
        /// Carries bytes to a YubiKey (`recovery.card`):
        /// one APDU and its answer over NFC; on USB-C's CCID interface the
        /// bytes to write (answering nothing) or, with none, one read of at
        /// most `cap` bytes. Nil without a card.
        func transmit(_ apdu: Data, cap: Int) -> Data?
    }

    /// A host that can keep the keys of the group owner, so that its device
    /// can make a group.
    public protocol OwnerHost: Host {
        /// Seals `bytes` with the key of the system's hardware that serves
        /// only after the person, or with `open` opens what it sealed;
        /// `OwnerKeyFailure` says why it did not.
        func ownerKey(open: Bool, _ bytes: Data) throws -> Data
    }

    /// An error answer (CBBModel's ApiFailure), shared with the Mac app's
    /// engine in the service.
    public typealias Failure = ApiFailure

    /// The engine's answer is not the one asked for.
    public typealias Mismatch = ApiMismatch

    /// The API version the app speaks (api/src/lib.rs).
    public static let api: UInt32 = 1

    private let handle: OpaquePointer
    private let ids = Counter()

    private init(handle: OpaquePointer) {
        self.handle = handle
    }

    /// Starts the engine `config` asks for; a refusal throws `Failure`.
    public static func open(_ config: Cbb_Api_V1_EngineConfig, host: Host) throws -> Engine {
        // The engine may call the host for the rest of the process.
        let ctx = Unmanaged.passRetained(Box(host)).toOpaque()
        var h = cbb_host(ctx: ctx, sign: engineSign, event: engineEvent, log: engineLog, transmit: engineTransmit,
                         owner: host is OwnerHost ? engineOwner : nil)
        let bytes = try config.serializedData()
        var answer: UnsafeMutablePointer<UInt8>?
        var count = 0
        let handle = bytes.withUnsafeBytes { raw in
            cbb_engine_open(raw.bindMemory(to: UInt8.self).baseAddress, raw.count, &h, &answer, &count)
        }
        let response = take(answer, count)
        if case let .error(e)? = response.result { throw Failure(e) }
        guard let handle else { throw Failure(code: "engine/unavailable", message: "The engine did not start.") }
        return Engine(handle: handle)
    }

    /// An engine of no group, opened on a folder of its own (`dir`), for
    /// the operations that need none (docs/api.md, "The engine without a
    /// key"): push registrations, bug reports, release files. It signs
    /// nothing.
    public static func tools(dir: URL, log: @escaping @Sendable (String) -> Void = { _ in }) throws -> Engine {
        var c = Cbb_Api_V1_EngineConfig()
        c.dir = dir.path
        return try open(c, host: ToolsHost(log: log))
    }

    /// The process's one engine of no group (`tools`), opened the first time
    /// on a folder of its own in the app's support files, which the system
    /// keeps: the push registrations, the bug reports (what was
    /// sent and what the person allowed) and the release files go through
    /// it. A failed open throws again on the next call, which tries again.
    @Sendable public static func shared() throws -> Engine {
        try sharedLock.withLock {
            if let e = sharedEngine { return e }
            let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first ?? FileManager.default.temporaryDirectory
            let dir = support.appendingPathComponent("cbb-tools", isDirectory: true)
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            AppFolder.protect(dir)
            let e = try tools(dir: dir)
            sharedEngine = e
            return e
        }
    }

    private static let sharedLock = NSLock()
    nonisolated(unsafe) private static var sharedEngine: Engine?

    /// Sends `request` (its operation set) and returns the answer; an error
    /// answer throws `Failure`.
    public func call(_ request: ApiRequest) throws -> ApiResponse {
        var r = request
        r.api = Engine.api
        r.id = ids.next()
        let bytes = try r.serializedData()
        var count = 0
        let answer = bytes.withUnsafeBytes { raw in
            cbb_engine_call(handle, raw.bindMemory(to: UInt8.self).baseAddress, raw.count, &count)
        }
        let response = Engine.take(answer, count)
        if case let .error(e)? = response.result { throw Failure(e) }
        return response
    }

    /// Sends the operation `op` and returns the answer's result.
    @discardableResult
    public func call(_ op: ApiRequest.OneOf_Op) throws -> ApiResponse.OneOf_Result? {
        var r = ApiRequest()
        r.op = op
        return try call(r).result
    }

    /// Sends `op` and returns what `pick` takes from the answer; an answer
    /// it takes nothing from throws `Mismatch` naming `what`.
    public func ask<T>(_ op: ApiRequest.OneOf_Op, _ what: String, _ pick: (ApiResponse.OneOf_Result) -> T?) throws -> T {
        guard let r = try call(op), let v = pick(r) else { throw Mismatch(what) }
        return v
    }

    /// Stops the engine: its threads end and it sends no more events.
    public func close() {
        cbb_engine_close(handle)
    }

    /// The answer the core gave, which this frees; none, or one that does
    /// not read, is an error answer of its own.
    static func take(_ answer: UnsafeMutablePointer<UInt8>?, _ count: Int) -> ApiResponse {
        guard let answer, count > 0 else {
            var r = ApiResponse()
            r.error = Failure(code: "engine/bug", message: "The engine gave no answer.").error
            return r
        }
        defer { cbb_free(answer, count) }
        do {
            return try ApiResponse(serializedBytes: Data(bytes: answer, count: count))
        } catch {
            var r = ApiResponse()
            r.error = Failure(code: "engine/bug", message: "The engine's answer does not read.", details: "\(error)").error
            return r
        }
    }
}

/// The host a callback reaches through its context.
final class Box {
    let host: Engine.Host
    init(_ host: Engine.Host) { self.host = host }
}

private final class Counter: @unchecked Sendable {
    private let lock = NSLock()
    private var n: UInt64 = 0

    func next() -> UInt64 {
        lock.lock()
        defer { lock.unlock() }
        n += 1
        return n
    }
}

final class ToolsHost: Engine.Host, @unchecked Sendable {
    let line: @Sendable (String) -> Void
    init(log: @escaping @Sendable (String) -> Void) { line = log }

    func sign(key _: Data, digest _: Data) throws -> Data {
        throw Engine.Failure(code: "engine/bug", message: "An engine of no group signs nothing.")
    }

    func event(_: ApiEvent) {}
    func log(_ line: String) { self.line(line) }
    func transmit(_: Data, cap _: Int) -> Data? { nil }
}

private func host(_ ctx: UnsafeMutableRawPointer?) -> Engine.Host? {
    guard let ctx else { return nil }
    return Unmanaged<Box>.fromOpaque(ctx).takeUnretainedValue().host
}

// The callbacks the core gets (cbb_host), each with the Box of its host as
// its context.

func engineSign(_ ctx: UnsafeMutableRawPointer?, _ key: UnsafePointer<UInt8>?, _ keyLen: Int,
                        _ digest: UnsafePointer<UInt8>?, _ sig: UnsafeMutablePointer<UInt8>?,
                        _ sigLen: UnsafeMutablePointer<Int>?) -> Int32 {
    guard let h = host(ctx), let key, let digest, let sig, let sigLen else { return -1 }
    do {
        let der = try h.sign(key: Data(bytes: key, count: keyLen), digest: Data(bytes: digest, count: 32))
        guard der.count <= 72 else { return -1 }
        der.copyBytes(to: sig, count: der.count)
        sigLen.pointee = der.count
        return 0
    } catch {
        h.log("engine: signing failed: \(error)")
        return -1
    }
}

func engineEvent(_ ctx: UnsafeMutableRawPointer?, _ bytes: UnsafePointer<UInt8>?, _ len: Int) {
    guard let h = host(ctx), let bytes else { return }
    do {
        h.event(try ApiEvent(serializedBytes: Data(bytes: bytes, count: len)))
    } catch {
        h.log("engine: an event that does not read: \(error)")
    }
}

func engineLog(_ ctx: UnsafeMutableRawPointer?, _ bytes: UnsafePointer<UInt8>?, _ len: Int) {
    guard let h = host(ctx), let bytes else { return }
    h.log(String(decoding: UnsafeBufferPointer(start: bytes, count: len), as: UTF8.self))
}

func engineTransmit(_ ctx: UnsafeMutableRawPointer?, _ apdu: UnsafePointer<UInt8>?, _ len: Int,
                            _ out: UnsafeMutablePointer<UInt8>?, _ cap: Int, _ outLen: UnsafeMutablePointer<Int>?) -> Int32 {
    guard let h = host(ctx), let out, let outLen else { return -1 }
    let data = len > 0 && apdu != nil ? Data(bytes: apdu!, count: len) : Data()
    guard let answer = h.transmit(data, cap: cap), answer.count <= cap else { return -1 }
    answer.copyBytes(to: out, count: answer.count)
    outLen.pointee = answer.count
    return 0
}

/// The room the core gives the answer of `engineOwner`, in bytes.
private let ownerRoom = 512

func engineOwner(_ ctx: UnsafeMutableRawPointer?, _ open: Int32, _ bytes: UnsafePointer<UInt8>?, _ len: Int,
                 _ out: UnsafeMutablePointer<UInt8>?, _ outLen: UnsafeMutablePointer<Int>?) -> Int32 {
    guard let h = host(ctx) as? Engine.OwnerHost, let bytes, let out, let outLen else { return -1 }
    do {
        let answer = try h.ownerKey(open: open == 1, Data(bytes: bytes, count: len))
        guard answer.count <= ownerRoom else { return -1 }
        answer.copyBytes(to: out, count: answer.count)
        outLen.pointee = answer.count
        return 0
    } catch {
        h.log("engine: the key of the group owner did not serve: \(error)")
        switch error as? OwnerKeyFailure {
        case .declined?: return 1
        case .lost?: return 2
        default: return -1
        }
    }
}
