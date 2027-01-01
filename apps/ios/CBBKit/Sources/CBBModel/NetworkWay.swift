// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

/// Where this device's connections go out: what makes another network of
/// one (docs/mailbox-client.md, "Another network").
public struct NetworkWay: Equatable, Sendable {
    /// The interfaces of the path, the one in use first.
    public var interfaces: [String]
    /// The addresses that others can answer to, each with its interface.
    public var addresses: Set<String>
    public var gateways: Set<String>

    public init(interfaces: [String] = [], addresses: Set<String> = [], gateways: Set<String> = []) {
        (self.interfaces, self.addresses, self.gateways) = (interfaces, addresses, gateways)
    }

    /// Whether an address, as the system writes it, is of use to others: not
    /// of this device alone, nor of one link, which it has on every network.
    public static func far(_ address: String) -> Bool {
        let a = address.lowercased()
        return !(a.isEmpty || a.hasPrefix("127.") || a == "::1" || a.hasPrefix("169.254.")
            || ["fe8", "fe9", "fea", "feb"].contains { a.hasPrefix($0) })
    }
}

/// Says when a way is another one. The system tells of a path at the start
/// and at every change of it, a cheaper or a weaker one too.
public struct NetworkWays: Sendable {
    private var last: NetworkWay?

    public init() {}

    /// Whether the way now is another one than before; the first is none.
    public mutating func changed(_ now: NetworkWay) -> Bool {
        defer { last = now }
        return last.map { $0 != now } ?? false
    }
}
