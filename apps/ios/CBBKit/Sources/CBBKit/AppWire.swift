// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation

/// A connection of the engine that the app carries over a link of its own
/// (docs/bus.md, "Over the app"): the iPhone and its watch both have one
/// over WatchConnectivity. It hands the other end what this engine says, and
/// this engine what comes from there; it reads none of it.
///
/// There is one connection at a time: a new one ends the one before.
public final class AppWire: @unchecked Sendable {
    /// What one end tells the other.
    public struct Message: Equatable, Sendable {
        public enum Says: Equatable, Sendable {
            /// The other end opened the connection and dials.
            case open
            case bytes(Data)
            case over
        }

        public var wire: String
        public var says: Says

        public init(wire: String, says: Says) {
            (self.wire, self.says) = (wire, says)
        }

        private static let wireKey = "wire", bytesKey = "wire-bytes", overKey = "wire-over"

        /// As the link takes it.
        public var dictionary: [String: Any] {
            switch says {
            case .open: [Self.wireKey: wire]
            case let .bytes(b): [Self.wireKey: wire, Self.bytesKey: b]
            case .over: [Self.wireKey: wire, Self.overKey: true]
            }
        }

        /// Nil for a message about something else.
        public init?(_ d: [String: Any]) {
            guard let wire = d[Self.wireKey] as? String else { return nil }
            if let b = d[Self.bytesKey] as? Data {
                self.init(wire: wire, says: .bytes(b))
            } else {
                self.init(wire: wire, says: d[Self.overKey] == nil ? .open : .over)
            }
        }
    }

    /// The other end did not take the connection.
    public struct Refused: Error { public init() {} }

    /// Asks this device's engine.
    public typealias Call = @Sendable (ApiRequest.OneOf_Op) throws -> Void
    /// Brings a message to the other end and says whether that end took it;
    /// throws when it was not reached.
    public typealias Send = @Sendable (Message) async throws -> Bool

    private struct Open {
        let name: String
        /// What the engine has for the other end, in its order.
        let out: AsyncStream<Message.Says>.Continuation
        /// Goes on for as long as the connection does.
        let runs: Task<Void, Never>
    }

    private let call: Call, send: Send, log: @Sendable (String) -> Void
    private let lock = NSLock()
    private var open: Open?

    public init(call: @escaping Call, send: @escaping Send, log: @escaping @Sendable (String) -> Void) {
        (self.call, self.send, self.log) = (call, send, log)
    }

    /// Whether a connection is open now.
    public var isOpen: Bool { lock.withLock { open != nil } }

    /// Opens a connection to the other end and waits until it is over. Throws
    /// when it did not begin.
    public func run(_ dials: Cbb_Api_V1_HostWireOpen.Dials) async throws {
        let name = UUID().uuidString
        guard try await send(Message(wire: name, says: .open)) else { throw Refused() }
        let runs: Task<Void, Never>
        do {
            runs = try await begin(name, dials)
        } catch {
            _ = try? await send(Message(wire: name, says: .over))
            throw error
        }
        await runs.value
    }

    /// Takes what came from the other end, and says whether this end did.
    public func came(_ m: Message) async -> Bool {
        do {
            switch m.says {
            case .open:
                _ = try await begin(m.wire, .no)
            case let .bytes(b):
                var c = Cbb_Api_V1_HostWireCame()
                (c.wire, c.bytes) = (m.wire, b)
                try await ask(.hostWireCame(c))
            case .over:
                end(m.wire)
            }
            return true
        } catch {
            log("the connection that the app carries: \(error)")
            return false
        }
    }

    /// Takes the engine's event `host_wire`.
    public func event(_ e: Cbb_Api_V1_HostWire) {
        let out = lock.withLock { open?.name == e.wire ? open?.out : nil }
        switch e.says {
        case let .bytes(b)?: out?.yield(.bytes(b))
        case .over?: out?.yield(.over)
        case nil: break
        }
    }

    /// The link is gone: whatever is open ends here.
    public func lost() {
        if let name = lock.withLock({ open?.name }) { end(name) }
    }

    private func begin(_ name: String, _ dials: Cbb_Api_V1_HostWireOpen.Dials) async throws -> Task<Void, Never> {
        lost()
        // The engine may speak before its answer is here.
        let (said, out) = AsyncStream.makeStream(of: Message.Says.self)
        let runs = Task { await self.carry(name, said) }
        lock.withLock { open = Open(name: name, out: out, runs: runs) }
        var o = Cbb_Api_V1_HostWireOpen()
        (o.wire, o.dials) = (name, dials)
        do {
            try await ask(.hostWireOpen(o))
        } catch {
            end(name)
            throw error
        }
        return runs
    }

    /// Brings the other end what the engine says, one after another, until
    /// one of the two ends it.
    private func carry(_ name: String, _ said: AsyncStream<Message.Says>) async {
        for await says in said {
            var goes = false
            do {
                goes = try await send(Message(wire: name, says: says))
                if case .bytes = says, goes {
                    var t = Cbb_Api_V1_HostWireTook()
                    t.wire = name
                    try await ask(.hostWireTook(t))
                }
            } catch {
                log("the connection that the app carries broke off: \(error)")
                goes = false
            }
            if case .over = says { break }
            if !goes {
                _ = try? await send(Message(wire: name, says: .over))
                break
            }
        }
        end(name)
    }

    /// Ends the connection in the engine, which may have ended it already,
    /// and lets `carry` end.
    private func end(_ name: String) {
        let gone: Open? = lock.withLock {
            guard open?.name == name else { return nil }
            defer { open = nil }
            return open
        }
        guard let gone else { return }
        gone.out.finish()
        var c = Cbb_Api_V1_HostWireClose()
        c.wire = name
        Task { [c] in try? await ask(.hostWireClose(c)) }
    }

    /// Asks the engine on a thread that may wait: it takes up to 2 seconds
    /// for bytes that nobody reads.
    private func ask(_ op: ApiRequest.OneOf_Op) async throws {
        try await withCheckedThrowingContinuation { (c: CheckedContinuation<Void, Error>) in
            DispatchQueue.global(qos: .userInitiated).async { [call] in
                c.resume(with: Result { try call(op) })
            }
        }
    }
}
