// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import Foundation

/// This Mac and its group as the window shows them, from the engine's
/// answers (engine.hello, engine.status, group.snapshot, away.status and
/// group.notices): devices are named by their IDs in hex, as the tiles
/// name them.
struct Status: Equatable {
    var device = ""
    /// The group's fingerprint; empty in no group.
    var group = ""
    /// The group removed this Mac; the service keeps its group until it
    /// leaves.
    var removed = false
    var role = Cbb_Api_V1_EngineHelloResult.Role.unspecified
    /// Sync over the internet on this Mac; nil while it is off.
    var away: Away?
    var version = ""
    /// Sync is off on this Mac, until syncUntilMS, 0 for until turned on.
    var syncOff = false
    var syncUntilMS: Int64 = 0
    var stop = Cbb_Api_V1_GroupSnapshotResult.Stop.none
    var conflicts: [Conflict] = []
    /// How many records of a later version the service keeps.
    var newer = 0
    /// An admin muted this Mac, until mutedUntilMS, 0 for until an admin
    /// unmutes it.
    var muted = false
    var mutedUntilMS: Int64 = 0
    /// The newest signed release the group passed around, when this Mac
    /// runs an older one; empty otherwise.
    var update = ""
    /// The command that installs update when a package manager installed
    /// CBB here (Homebrew), shown instead of the button; empty when the
    /// button's cbb update installs it.
    var updateCommand = ""
    /// Why this Mac does not sync, the reason that stops the most first.
    var why: [WhyReason] = []
    /// The service broke and started again, and its bug report waits.
    var bug = false
    var keyLevel = Cbb_Api_V1_KeyLevel.keyHardware
    var ttlMS: Int64 = 300_000
    var secretTTLMS: Int64 = 60_000
    var notices: [Cbb_Api_V1_Notice] = []
    /// Remote paste on this Mac (computer.paste_receive); nil in no group.
    var paste: Cbb_Api_V1_ComputerPasteReceive?
    /// The group's admins may make this Mac a hub while sync over the internet
    /// is off (computer.hub_allow).
    var hubAllow = false

    init() {}

    init(hello: Cbb_Api_V1_EngineHelloResult, status s: Cbb_Api_V1_EngineStatusResult,
         group g: Cbb_Api_V1_GroupSnapshotResult, away a: Cbb_Api_V1_Away, notices: [Cbb_Api_V1_Notice]) {
        device = s.device.id.hex
        group = s.group
        role = s.role
        version = hello.version
        syncOff = s.standing.syncOff
        syncUntilMS = Int64(clamping: s.standing.syncOffUntilMs)
        muted = s.standing.muted
        mutedUntilMS = Int64(clamping: s.standing.mutedUntilMs)
        update = s.update
        updateCommand = s.updateCommand
        bug = s.bug
        why = s.why.map(WhyReason.init)
        removed = s.why.contains { $0.code == "removed" }
        newer = s.why.first { $0.code == "newer" }.flatMap { Int($0.value) } ?? 0
        away = a.on ? Away(a) : nil
        stop = g.stop
        conflicts = g.conflicts.map(Conflict.init)
        if g.keyLevel != .unspecified { keyLevel = g.keyLevel }
        if g.copyTtlMs > 0 { ttlMS = Int64(clamping: g.copyTtlMs) }
        if g.secretTtlMs > 0 { secretTTLMS = Int64(clamping: g.secretTtlMs) }
        self.notices = notices
        paste = s.hasPaste ? s.paste : nil
        hubAllow = s.hubAllow
    }
}

/// A conflict of the records that stops the group until its main device
/// decides: admins, fork, two_histories, admits or ids, with the signers.
struct Conflict: Equatable {
    /// A signer by name, and by ID where the group's list names it.
    struct Signer: Equatable, Hashable {
        var name: String
        var id: String?
    }

    var kind: String
    var signers: [Signer]

    init(kind: String, signers: [Signer]) {
        (self.kind, self.signers) = (kind, signers)
    }

    init(_ c: Cbb_Api_V1_GroupSnapshotResult.Conflict) {
        kind = c.kind
        signers = c.devices.map { Signer(name: $0.name, id: $0.id.isEmpty ? nil : $0.id.hex) }
    }
}

/// Sync over the internet on this Mac.
struct Away: Equatable {
    /// This Mac serves as the group's hub.
    var hub = false
    /// The hub it goes through, by ID.
    var hubDevice: String?
    /// Its copies go through the tunnel to the hub now.
    var through = false
    var error: String?
    var detail: String?
    /// On the hub: its tunnel speaks AmneziaWG, and its clients may come
    /// over VLESS to its forwarder.
    var obfuscated = false
    var vless = false
    /// On the hub: its forwarder; nil without one.
    var forwarder: Forwarder?
    /// The group's blind relay this Mac meets the others at; nil without one.
    var relay: Relay?

    init() {}

    init(_ a: Cbb_Api_V1_Away) {
        hub = a.serving
        hubDevice = a.hasHub && !a.hub.id.isEmpty ? a.hub.id.hex : nil
        through = a.hasThrough
        error = a.error.isEmpty ? nil : a.error
        detail = a.detail.isEmpty ? nil : a.detail
        obfuscated = a.obfuscated
        vless = a.vless
        forwarder = a.hasForwarder ? Forwarder(endpoint: a.forwarder.endpoint, registered: a.forwarder.registered, entriesStale: a.forwarder.entriesStale, project: a.forwarder.project) : nil
        relay = a.hasRelay && !a.relay.endpoint.isEmpty
            ? Relay(endpoint: a.relay.endpoint, connected: a.relay.connected, online: Int(a.relay.online), project: a.relay.project)
            : nil
    }
}

/// The group's blind relay as this Mac meets the others there.
struct Relay: Equatable {
    var endpoint: String
    var connected = false
    /// The other devices of the group at the relay now.
    var online = 0
    /// The project's own relay, which the window names.
    var project = false
}

/// A hub's registration on its forwarder.
struct Forwarder: Equatable {
    var endpoint: String
    var registered = false
    /// The project's forwarder does not answer and this Mac holds no signed
    /// entry points that have not expired.
    var entriesStale = false
    /// The project's own forwarder, which the window names.
    var project = false
}

/// A device of the group as the window shows it.
struct Device: Equatable, Identifiable, Sendable {
    /// Its ID in hex.
    var id: String
    /// The name the group shows it by.
    var name: String
    /// A computer, a small device, a phone or a watch, as the group lists it.
    var role = Cbb_Api_V1_DeviceKind.computer
    /// What its record lets it be: "admin", "dials" and "hub".
    var caps: [String] = []
    var os: String?
    /// What its hello says it is; nil when it says nothing or is not
    /// connected.
    var form: String?
    var osVersion: String?
    var version: String?
    var mac: String?
    var key = Cbb_Api_V1_KeyLevel.unspecified
    /// Installed without the system's rights: never an admin or a hub.
    var rootless = false
    var admin = false
    var root = false
    var frozen = false
    var online = false
    var lastSeenMS: Int64 = 0
    var isSelf = false
    /// The records let it be a hub: the root's own device, an admin with
    /// the hub power, or a hub that only passes copies on.
    var mayHub = false
    /// A hub that only passes the copies on: none is sealed to it.
    var forwardOnly = false
    /// One of the group's hubs, as the service knows.
    var hub = false
    /// It offered an admin key when it joined and is no admin yet.
    var offersAdmin = false
    /// Its sync mode, as its hello says; nil when it says none.
    var mode: String?
    /// An admin muted it, until mutedUntilMS, 0 for until an admin
    /// unmutes it.
    var muted = false
    var mutedUntilMS: Int64 = 0
    /// What this Mac may do to it now, as the service says (the app API's
    /// Device.actions: "rename", "remove", "mute", "unmute", "make_hub",
    /// "stop_hub", "make_admin", "take_admin", "freeze", "thaw"): the card
    /// shows these buttons and no others.
    var actions: Set<String> = []

    init(id: String, name: String, role: Cbb_Api_V1_DeviceKind = .computer, caps: [String] = [], os: String? = nil) {
        (self.id, self.name, self.role, self.caps, self.os) = (id, name, role, caps, os)
    }

    init(_ d: Cbb_Api_V1_Device) {
        func text(_ s: String) -> String? { s.isEmpty ? nil : s }
        id = d.id.hex
        name = d.displayName.isEmpty ? (d.name.isEmpty ? d.id.hex : d.name) : d.displayName
        role = d.kind
        caps = d.caps
        os = text(d.os)
        form = text(d.form)
        osVersion = text(d.osVersion)
        version = text(d.version)
        mac = text(d.mac)
        key = d.key
        rootless = d.rootless
        admin = d.admin
        root = d.root
        frozen = d.frozen
        // The device the app runs on is always there.
        online = d.self_p || d.online
        lastSeenMS = Int64(clamping: d.lastSeenMs)
        isSelf = d.self_p
        mayHub = d.mayHub
        forwardOnly = d.forwardOnly
        hub = d.relay
        offersAdmin = d.offersAdmin
        mode = text(d.mode)
        muted = d.standing.muted
        mutedUntilMS = Int64(clamping: d.standing.mutedUntilMs)
        actions = Set(d.actions)
    }

    /// A computer or small device, which runs cbb, as opposed to a phone or
    /// a watch.
    var isMember: Bool { role == .computer || role == .small }

    /// Whether it is a member with the capability c.
    func can(_ c: String) -> Bool { isMember && caps.contains(c) }

    /// Whether this Mac may take the action on it now (actions).
    func may(_ action: String) -> Bool { actions.contains(action) }
}
