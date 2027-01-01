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
    let logic = ScreenLogic(log: { _ in }, send: { _ in throw PendingGroup.Failure.notReady })

    /// The group for the launch arguments, if they ask for it.
    static func requested(_ arguments: [String] = ProcessInfo.processInfo.arguments) -> ShowcaseGroup? {
        guard arguments.contains("-showcase") else { return nil }
        let connection = UserDefaults.standard.string(forKey: "showcaseConnection").flatMap(Connection.init) ?? .good
        return ShowcaseGroup(alerts: arguments.contains("-showcaseAlerts"), noDevices: arguments.contains("-showcaseNoDevices"), connection: connection)
    }

    init(alerts: Bool = false, noDevices: Bool = false, connection: Connection = .good) {
        internet = connection != .local
        syncOff = connection == .off ? AppModel.Hold(until: nil) : nil
        reasons = connection == .trouble ? [WhyReason(code: "clock_off", level: "warn")] : []
        notices = alerts ? Self.someNotices : []
        // Each run shows its notices from the first again.
        if alerts { UserDefaults.standard.removeObject(forKey: NoticesClosed.key) }
        self.noDevices = noDevices
        if noDevices { computers = [] }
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

    private(set) var notices: [Notice]
    func dismissNotice(_ id: String) async throws { notices.removeAll { $0.id == id } }

    var hasGroup: Bool { true }
    var isAdmin: Bool { true }
    var isRoot: Bool { true }
    var computers: [AppModel.Computer] = [
        .init(id: "mac", name: "studio-mac", online: true, os: "macos", admin: true,
              device: .init(form: "laptop", osVersion: "26.1", version: "0.6.0"), mode: "all"),
        .init(id: "thinkpad", name: "thinkpad", online: true, os: "linux",
              device: .init(form: "laptop", osVersion: "Ubuntu 26.04", version: "0.6.0"), mode: "all"),
        .init(id: "win", name: "win-desk", online: false, os: "windows", device: .init(form: "desktop", osVersion: "11")),
        .init(id: "family", name: "iphone", online: true, role: "phone", os: "ios", admin: true),
        .init(id: "deck", name: "steamdeck", online: false, os: "linux", admin: true,
              device: .init(form: "console", osVersion: "SteamOS 3.8")),
        .init(id: "pi", name: "pi4", online: true, os: "linux",
              device: .init(form: "board", osVersion: "Raspberry Pi OS 13", version: "0.6.0"), mode: "all"),
    ]
    private var syncOff: AppModel.Hold?
    private var internet: Bool
    private let reasons: [WhyReason]

    func awayStatus() async -> (on: Bool, status: ServerLink.Status, error: Error?)? { (internet, internet ? .connected : .off, nil) }
    func setInternet(_ on: Bool) async throws { internet = on }
    func why() async -> [WhyReason] { reasons }

    /// The devices in the group's order, this one first, as Home lists them
    /// without an engine, and what stops or warns.
    func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>? {
        guard op == nil, !reasons.isEmpty else { return nil }
        return .init(tiles: devices.map { .device($0.id) }, online: computers.filter(\.online).count, others: computers.count, warnings: reasons)
    }

    var devices: [AppModel.Computer] {
        noDevices ? [] : ([.init(id: "me", name: pad ? "ewok-ipad" : "ewok-iphone", online: true, role: "phone", os: "ios", isSelf: true,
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
    func remove(_ id: String) async throws { computers.removeAll { $0.id == id } }
    func makeAdmin(_ id: String) async throws {
        if let i = computers.firstIndex(where: { $0.id == id }) { computers[i].admin = true }
    }
    func takeAdmin(_ id: String) async throws {
        if let i = computers.firstIndex(where: { $0.id == id }) { computers[i].admin = false }
    }
    func rename(_ id: String, to name: String) async throws {
        if let i = computers.firstIndex(where: { $0.id == id }) { computers[i].name = name }
    }
    func setSync(_ on: Bool, forMS: Int64) throws { syncOff = on ? nil : AppModel.Hold(until: nil) }
    func setMuted(_ id: String, _ on: Bool, forMS: Int64) async throws {
        if let i = computers.firstIndex(where: { $0.id == id }) { computers[i].muted = on ? AppModel.Hold(until: nil) : nil }
    }
    func sync(board: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult { .sent(to: computers.filter(\.online).map(\.name)) }
}
#endif
