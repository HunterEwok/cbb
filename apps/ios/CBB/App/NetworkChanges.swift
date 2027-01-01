// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import Foundation
import Network

/// Calls `told` when the phone is on another network (docs/mailbox-client.md,
/// "Another network"), for as long as it lives: the engine then looks whether
/// its connections still live.
final class NetworkChanges: @unchecked Sendable {
    private let monitor = NWPathMonitor()
    private let queue = DispatchQueue(label: "tools.cbb.network")
    /// Only on the queue.
    private var ways = NetworkWays()

    init(_ told: @escaping @Sendable () -> Void) {
        monitor.pathUpdateHandler = { [weak self] path in
            guard let self, ways.changed(Self.way(path)) else { return }
            told()
        }
        monitor.start(queue: queue)
    }

    deinit { monitor.cancel() }

    private static func way(_ path: NWPath) -> NetworkWay {
        guard path.status == .satisfied else { return NetworkWay() }
        let interfaces = path.availableInterfaces.map(\.name)
        return NetworkWay(interfaces: interfaces, addresses: addresses(of: Set(interfaces)),
                          gateways: Set(path.gateways.map { "\($0)" }))
    }

    /// The addresses of the interfaces, as the system lists them.
    private static func addresses(of interfaces: Set<String>) -> Set<String> {
        var first: UnsafeMutablePointer<ifaddrs>?
        guard getifaddrs(&first) == 0 else { return [] }
        defer { freeifaddrs(first) }
        var out: Set<String> = []
        var next = first
        while let i = next {
            next = i.pointee.ifa_next
            guard let address = i.pointee.ifa_addr, [AF_INET, AF_INET6].contains(Int32(address.pointee.sa_family)) else { continue }
            let name = String(cString: i.pointee.ifa_name)
            var host = [CChar](repeating: 0, count: Int(NI_MAXHOST))
            guard interfaces.contains(name),
                  getnameinfo(address, socklen_t(address.pointee.sa_len), &host, socklen_t(host.count), nil, 0, NI_NUMERICHOST) == 0
            else { continue }
            let text = host.withUnsafeBufferPointer { String(cString: $0.baseAddress!) }
            if NetworkWay.far(text) { out.insert("\(name) \(text)") }
        }
        return out
    }
}
