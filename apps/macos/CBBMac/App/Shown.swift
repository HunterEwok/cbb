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
    /// Why the last group is over for this Mac, by the reason's code
    /// (docs/apps.md): removed or group_closed; nil in a group, and when the
    /// Mac left by itself.
    var over: String?
    var role = Cbb_Api_V1_EngineHelloResult.Role.unspecified
    /// Whether the group's server answers; nil while sync over the internet is
    /// off on this Mac.
    var away: Bool?
    /// The group's server; nil in no group.
    var server: Cbb_Api_V1_Endpoint?
    var version = ""
    /// Sync is off on this Mac, until syncUntilMS, 0 for until turned on.
    var syncOff = false
    var syncUntilMS: Int64 = 0
    /// How many records of a later version the service keeps.
    var newer = 0
    /// This Mac is muted, until mutedUntilMS, 0 for until it is
    /// unmuted.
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
    var adminsAlone = AdminsAlone.asks
    var ttlMS: Int64 = 300_000
    var secretTTLMS: Int64 = 60_000
    var notices: [Cbb_Api_V1_Notice] = []
    /// Remote paste on this Mac (computer.paste_receive); nil in no group.
    var paste: Cbb_Api_V1_ComputerPasteReceive?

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
        over = s.group.isEmpty ? s.why.first?.code : nil
        newer = s.why.first { $0.code == "newer" }.flatMap { Int($0.value) } ?? 0
        away = a.on ? a.server.connected : nil
        server = s.group.isEmpty ? nil : a.server
        if g.keyLevel != .unspecified { keyLevel = g.keyLevel }
        adminsAlone = AdminsAlone(g)
        if g.copyTtlMs > 0 { ttlMS = Int64(clamping: g.copyTtlMs) }
        if g.secretTtlMs > 0 { secretTTLMS = Int64(clamping: g.secretTtlMs) }
        self.notices = notices
        paste = s.hasPaste ? s.paste : nil
    }
}

/// A device of the group as the window shows it.
struct Device: Equatable, Identifiable, Sendable {
    /// Its ID in hex.
    var id: String
    /// The name the group shows it by.
    var name: String
    /// A computer, a small device, a phone or a watch, as the group lists it.
    var role = Cbb_Api_V1_DeviceKind.computer
    var os: String?
    /// What its hello says it is; nil when it says nothing or is not
    /// connected.
    var form: String?
    var osVersion: String?
    var version: String?
    var mac: String?
    var key = Cbb_Api_V1_KeyLevel.unspecified
    var admin = false
    var root = false
    var online = false
    var lastSeenMS: Int64 = 0
    var isSelf = false
    /// Its sync mode, as its hello says; nil when it says none.
    var mode: String?
    /// Whether it keeps a copy of the group; nil when it does not say.
    var groupCopy: Bool?
    /// It is muted, until mutedUntilMS, 0 for until it is
    /// unmuted.
    var muted = false
    var mutedUntilMS: Int64 = 0
    /// What this Mac may do to it now, as the service says (the app API's
    /// Device.actions): its tile shows the mute by it.
    var actions: Set<String> = []

    init(id: String, name: String, role: Cbb_Api_V1_DeviceKind = .computer, os: String? = nil) {
        (self.id, self.name, self.role, self.os) = (id, name, role, os)
    }

    init(_ d: Cbb_Api_V1_Device) {
        func text(_ s: String) -> String? { s.isEmpty ? nil : s }
        id = d.id.hex
        name = d.displayName.isEmpty ? (d.name.isEmpty ? d.id.hex : d.name) : d.displayName
        role = d.kind
        os = text(d.os)
        form = text(d.form)
        osVersion = text(d.osVersion)
        version = text(d.version)
        mac = text(d.mac)
        key = d.key
        admin = d.admin
        root = d.root
        // The device the app runs on is always there.
        online = d.self_p || d.online
        lastSeenMS = Int64(clamping: d.lastSeenMs)
        isSelf = d.self_p
        mode = text(d.mode)
        groupCopy = d.hasGroupCopy ? d.groupCopy : nil
        muted = d.standing.muted
        mutedUntilMS = Int64(clamping: d.standing.mutedUntilMs)
        actions = Set(d.actions)
    }

    /// Whether this Mac may take the action on it now (actions).
    func may(_ action: String) -> Bool { actions.contains(action) }
}
