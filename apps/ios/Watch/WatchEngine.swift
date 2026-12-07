// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import os
import WatchConnectivity
import WatchKit

private let log = Logger(subsystem: "tools.cbb.watch", category: "engine")

/// The watch's own way to its group (D-146): the kit's engine on the
/// wrist, with the watch's member key (WatchKey.memberKey) and its XHTTP
/// through URLSession (WatchWeb). It runs only while the person turned the
/// watch's own network on and its iPhone is out of reach, and stops as
/// soon as the iPhone is back: the watch goes through its phone whenever
/// it can (the owner, 2026-12-05).
@MainActor
final class WatchEngine {
    static let shared = WatchEngine()

    /// The person's switch, off by default.
    static let ownNetworkKey = "watchOwnNetwork"

    static var ownNetwork: Bool {
        get { UserDefaults.standard.bool(forKey: ownNetworkKey) }
        set { UserDefaults.standard.set(newValue, forKey: ownNetworkKey) }
    }

    /// The group's folder on the watch, out of its backups.
    static var dir: URL {
        let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first ?? FileManager.default.temporaryDirectory
        return support.appendingPathComponent("cbb-group", isDirectory: true)
    }

    private var engine: Engine?
    private let host = Host()
    /// What the engine said last, for the screens.
    private(set) var running = false
    var changed: (() -> Void)?

    /// Starts or stops the engine for what holds now: the switch, whether
    /// the iPhone is in reach, and a member key in the group.
    func follow(reachable: Bool) {
        let want = Self.ownNetwork && !reachable && WatchKey.admission != nil
        if want, engine == nil { start() }
        if !want, engine != nil { stop() }
    }

    private func start() {
        let member: SecKeySigner
        do {
            guard let m = try WatchKey.memberKey() else {
                log.notice("no member key of its own: the watch was added before it, and reaches the group only through its iPhone")
                return
            }
            member = m
            try FileManager.default.createDirectory(at: Self.dir, withIntermediateDirectories: true)
            AppFolder.protect(Self.dir)
        } catch {
            log.error("the watch's member key: \(String(reflecting: error), privacy: .public)")
            return
        }
        host.member = member
        guard WatchWeb.shared.install(true) else {
            log.error("the core took no web: a library without the member's tunnel")
            return
        }
        var c = Cbb_Api_V1_EngineConfig()
        c.dir = Self.dir.path
        c.name = WKInterfaceDevice.current().name
        c.os = "watchos"
        c.osVersion = WKInterfaceDevice.current().systemVersion
        c.version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
        c.deviceKey = member.publicKeyDER.suffix(65)
        c.folderKey = AppFolder.key()
        let enclave = KeychainIdentity.inSecureEnclave(label: WatchKey.memberLabel)
        log.info("member key in the Secure Enclave: \(enclave.yes, privacy: .public) (\(enclave.found, privacy: .public))")
        c.keysInFile = !enclave.yes
        // No sockets but loopback on the watch (TN3135): no mDNS, nothing
        // at home; the hub through its forwarder only.
        c.noMdns = true
        do {
            let e = try Engine.open(c, host: host)
            var hello = Cbb_Api_V1_EngineHello()
            (hello.app, hello.appVersion) = ("watchos", c.version)
            let h = try e.ask(.engineHello(hello), "engine.hello") { if case let .engineHello(h) = $0 { h } else { nil } }
            engine = e
            running = h.inGroup
            if h.inGroup {
                var away = Cbb_Api_V1_AwaySet()
                // The person agreed to reach a server outside home when
                // turning the watch's own network on.
                (away.on, away.consent) = (true, true)
                _ = try e.call(.awaySet(away))
            }
            log.notice("the watch's own network is on, in a group: \(h.inGroup, privacy: .public)")
        } catch {
            log.error("the engine did not start: \(String(reflecting: error), privacy: .public)")
            WatchBugs.tell(kind: "error", name: "engine_start", details: String(reflecting: error))
            WatchWeb.shared.install(false)
        }
        changed?()
    }

    private func stop() {
        engine?.close()
        engine = nil
        running = false
        WatchWeb.shared.install(false)
        log.notice("the watch goes through its iPhone again")
        changed?()
    }

    /// Signs with the watch's member key for the engine; the watch has no
    /// card and no other key of the engine's.
    private final class Host: Engine.Host, @unchecked Sendable {
        private let lock = NSLock()
        private var _member: SecKeySigner?
        var member: SecKeySigner? {
            get { lock.withLock { _member } }
            set { lock.withLock { _member = newValue } }
        }

        func sign(key: Data, digest: Data) throws -> Data {
            guard let m = member, m.publicKeyDER.suffix(65) == key else { throw KeychainIdentity.Failure.noIdentity }
            return try m.signature(digest: digest)
        }

        /// The member broke and the engine started it again: the iPhone
        /// offers the report.
        func event(_ event: ApiEvent) {
            if case let .engineBug(b)? = event.event {
                Logger(subsystem: "tools.cbb.watch", category: "engine").error("the engine broke: \(b.code, privacy: .public): \(b.details, privacy: .public)")
                WatchBugs.tell(kind: "panic", name: b.code.isEmpty ? "panic" : b.code, details: b.details.isEmpty ? b.message : b.details)
            }
        }

        func log(_ line: String) {
            Logger(subsystem: "tools.cbb.watch", category: "engine").debug("\(line, privacy: .public)")
        }

        func transmit(_ apdu: Data, cap: Int) -> Data? { nil }
    }
}

/// Hands the watch's breaks to its iPhone, which files and offers the
/// report (WatchState.bugKey): the watch has no screen for the question.
enum WatchBugs {
    static func tell(kind: String, name: String, details: String) {
        guard WCSession.isSupported() else { return }
        var u = utsname()
        uname(&u)
        let model = withUnsafeBytes(of: &u.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
        let build = Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        WCSession.default.transferUserInfo([WatchState.bugKey: [
            "kind": kind, "name": name, "details": details, "model": model, "build": build,
        ]])
    }
}
