// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CBBScreens
import Foundation
import UIKit

#if DEBUG
/// A group made up for screenshots and the UI tests of Home, in debug
/// builds only: the app starts with it when launched with -showcase
/// (docs/testing.md, "The apps' languages, accessibility and screenshots").
/// With -showcaseAlerts too, Home also shows the member's notices. With
/// -showcaseNoDevices the group lists no devices, so that Home shows those
/// cards with no tiles under them. -showcaseConnection with local, off or
/// trouble shows that state of the connection mark (Connection). Nothing
/// leaves the app; every change only changes these devices.
@MainActor
final class ShowcaseGroup: GroupController {
    /// The engine of the shared logic is this made-up group.
    private(set) lazy var logic = ScreenLogic(log: { _ in }, send: { [weak self] op in try await self?.answer(op) })
    private var changed: (@MainActor () -> Void)?
    private var revision: UInt64 = 0

    /// The group for the launch arguments, if they ask for it.
    static func requested(_ arguments: [String] = ProcessInfo.processInfo.arguments) -> ShowcaseGroup? {
        guard arguments.contains("-showcase") else { return nil }
        let connection = UserDefaults.standard.string(forKey: "showcaseConnection").flatMap(Connection.init) ?? .good
        return ShowcaseGroup(alerts: arguments.contains("-showcaseAlerts"), noDevices: arguments.contains("-showcaseNoDevices"), connection: connection)
    }

    init(alerts: Bool = false, noDevices: Bool = false, connection: Connection = .good) {
        internet = connection != .local
        syncOff = connection == .off ? AppModel.Hold(until: nil) : nil
        trouble = connection == .trouble
        notices = alerts ? Self.someNotices : []
        // Each run shows its notices from the first again.
        if alerts { UserDefaults.standard.removeObject(forKey: ScreenStore.closedKey) }
        self.noDevices = noDevices
        if noDevices { computers = [] }
        tell()
    }

    /// The group lists no devices, this one included.
    private let noDevices: Bool

    /// A notice the member lets hide and one it does not; Home shows the
    /// first, then the second once the first is closed.
    private static let someNotices: [Notice] = [
        notice("recovery", "recovery_not_saved", [:], dismissable: true),
        notice("change", "change_arriving", [:], dismissable: false),
    ]

    private static func notice(_ id: String, _ kind: String, _ args: [String: String], dismissable: Bool) -> Notice {
        var n = Notice()
        (n.id, n.kind, n.args, n.dismissable) = (id, kind, args, dismissable)
        return n
    }

    private var notices: [Notice]

    var hasGroup: Bool { true }
    var isAdmin: Bool { true }
    var isRoot: Bool { true }
    /// The ID of a device in hex, made of a word.
    private static func id(_ word: String) -> String { Data(word.utf8).hex }

    var computers: [AppModel.Computer] = [
        .init(id: ShowcaseGroup.id("mac"), name: "studio-mac", online: true, os: "macos", admin: true,
              device: .init(form: "laptop", osVersion: "26.1", version: "0.6.0"), mode: "all"),
        .init(id: ShowcaseGroup.id("thinkpad"), name: "thinkpad", online: true, os: "linux",
              device: .init(form: "laptop", osVersion: "Ubuntu 26.04", version: "0.6.0"), mode: "all"),
        .init(id: ShowcaseGroup.id("win"), name: "win-desk", online: false, os: "windows", device: .init(form: "desktop", osVersion: "11")),
        .init(id: ShowcaseGroup.id("family"), name: "iphone", online: true, role: "phone", os: "ios", admin: true),
        .init(id: ShowcaseGroup.id("deck"), name: "steamdeck", online: false, os: "linux", admin: true,
              device: .init(form: "console", osVersion: "SteamOS 3.8")),
        .init(id: ShowcaseGroup.id("pi"), name: "pi4", online: true, os: "linux",
              device: .init(form: "board", osVersion: "Raspberry Pi OS 13", version: "0.6.0"), mode: "all"),
    ]
    private var syncOff: AppModel.Hold?
    private var internet: Bool
    private let trouble: Bool
    private var reasons: [Cbb_Api_V1_Why] {
        var out: [Cbb_Api_V1_Why] = []
        func add(_ code: String, _ level: Cbb_Api_V1_Why.Level) {
            var w = Cbb_Api_V1_Why()
            (w.code, w.level) = (code, level)
            out.append(w)
        }
        if syncOff != nil { add("sync_off", .stop) }
        if trouble { add("clock_off", .warn) }
        return out
    }

    func awayStatus() async -> (on: Bool, status: ServerLink.Status, error: Error?)? { (internet, internet ? .connected : .off, nil) }
    func setInternet(_ on: Bool) async throws { internet = on; tell() }
    var server: Cbb_Api_V1_Endpoint? { var e = Cbb_Api_V1_Endpoint(); (e.project, e.connected) = (true, internet); return e }
    func observe(_ changed: @escaping @MainActor () -> Void) { self.changed = changed }

    /// The devices in the group's order, this one first, as Home lists them
    /// without an engine, and what stops or warns.
    func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>? {
        guard op == nil, !reasons.isEmpty else { return nil }
        return .init(tiles: devices.map { .device($0.id) }, online: computers.filter(\.online).count, others: computers.count, warnings: reasons.map(WhyReason.init))
    }

    var devices: [AppModel.Computer] {
        noDevices ? [] : ([.init(id: Self.id("me"), name: pad ? "ewok-ipad" : "ewok-iphone", online: true, role: "phone", os: "ios", isSelf: true,
               admin: true, isRoot: true, device: .init(form: pad ? "tablet" : "phone", osVersion: "27.0"), syncOff: syncOff)] + computers)
            .map { var c = $0; c.may = Self.may(c); return c }
    }

    /// What the main device may do with a device, as the engine lists it.
    private static func may(_ c: AppModel.Computer) -> Set<String> {
        guard !c.isSelf else { return c.muted == nil ? [] : ["unmute"] }
        var out: Set<String> = ["remove", c.admin ? "take_admin" : "make_admin"]
        guard c.online else { return out }
        out.formUnion([c.muted == nil ? "mute" : "unmute", "send_files"])
        if c.role == "member" { out.formUnion(["paste", "actions"]) }
        return out
    }

    /// This device is named for what it is: an iPad or an iPhone.
    private var pad: Bool { UIDevice.current.userInterfaceIdiom == .pad }

    func prepare() throws {}
    func refresh() async {}
    func remove(_ id: String) async throws { change { $0.removeAll { $0.id == id } } }
    func makeAdmin(_ id: String) async throws { change(id) { $0.admin = true } }
    func takeAdmin(_ id: String) async throws { change(id) { $0.admin = false } }
    func setSync(_ on: Bool, forMS: Int64) throws { syncOff = on ? nil : AppModel.Hold(until: nil); tell() }
    func setMuted(_ id: String, _ on: Bool, forMS: Int64) async throws { change(id) { $0.muted = on ? AppModel.Hold(until: nil) : nil } }

    private func change(_ devices: (inout [AppModel.Computer]) -> Void) {
        devices(&computers)
        tell()
    }

    private func change(_ id: String, _ device: (inout AppModel.Computer) -> Void) {
        change { all in if let i = all.firstIndex(where: { $0.id == id }) { device(&all[i]) } }
    }

    // MARK: The engine of the shared logic

    /// Does what the screens ask for; what this group does not know fails.
    private func answer(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? {
        switch op {
        case .clipFiles: return .clipFiles(.init())
        case let .clipSync(s): try setSync(s.on, forMS: 0)
        case let .awaySet(a): try await setInternet(a.on)
        case let .groupDismiss(d):
            notices.removeAll { $0.id == d.id }
            tell()
        case let .membersRemove(r): try await remove(r.device.hex)
        case let .adminsMake(m): try await makeAdmin(m.device.hex)
        case let .adminsTake(t): try await takeAdmin(t.device.hex)
        case let .devicesDisplayName(d): change(d.device.hex) { $0.name = d.name }
        case let .commandSend(c):
            switch c.command {
            case .mute?: try await setMuted(c.device.hex, true, forMS: 0)
            case .unmute?: try await setMuted(c.device.hex, false, forMS: 0)
            default: break
            }
        default: throw PendingGroup.Failure.notReady
        }
        return .done(.init())
    }

    /// Tells the shared logic and the app how the group stands.
    private func tell() {
        revision += 1
        var s = Cbb_Api_V1_AppState()
        (s.epoch, s.revision, s.group) = (1, revision, .init())
        s.devices = devices.map { c in
            var d = Cbb_Api_V1_Device()
            (d.id, d.name, d.online, d.root, d.admin, d.self_p) = (Data(hex: c.id) ?? Data(), c.name, c.online, c.isRoot, c.admin, c.isSelf)
            (d.kind, d.os, d.actions) = (c.role == "phone" ? .phone : .computer, c.os ?? "", c.may.sorted())
            d.standing.muted = c.muted != nil
            return d
        }
        s.standing.syncOff = syncOff != nil
        s.internet.on = internet
        if let server { s.internet.server = server }
        (s.why, s.notices) = (reasons, notices)
        var e = ApiEvent()
        e.stateChanged = s
        logic.event(e)
        changed?()
    }

    func sync(board: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult { .sent(to: computers.filter(\.online).map(\.name)) }
}
#endif
