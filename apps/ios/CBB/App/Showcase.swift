// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import UIKit

#if DEBUG
/// A group made up for screenshots and the UI tests of Home, in debug
/// builds only: the app starts with it when launched with -showcase
/// (docs/testing.md, "The apps' languages, accessibility and screenshots").
/// With -showcaseAlerts too, Home also shows the cards about the group
/// itself: a group from before 0.6 and the member's notices. With
/// -showcaseNoDevices the group lists no devices, so that Home shows those
/// cards with no tiles under them. Nothing leaves the app; every change
/// only changes these devices.
@MainActor
final class ShowcaseGroup: GroupController {
    /// The group for the launch arguments, if they ask for it.
    static func requested(_ arguments: [String] = ProcessInfo.processInfo.arguments) -> ShowcaseGroup? {
        arguments.contains("-showcase")
            ? ShowcaseGroup(alerts: arguments.contains("-showcaseAlerts"), noDevices: arguments.contains("-showcaseNoDevices")) : nil
    }

    init(alerts: Bool = false, noDevices: Bool = false) {
        before06 = alerts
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
        notice("silent", "admins_silent", ["device": "deck", "days_left": "12"], dismissable: false),
    ]

    private static func notice(_ id: String, _ kind: String, _ args: [String: String], dismissable: Bool) -> Notice {
        var n = Notice()
        (n.id, n.kind, n.args, n.dismissable) = (id, kind, args, dismissable)
        return n
    }

    let before06: Bool
    private(set) var notices: [Notice]
    func dismissNotice(_ id: String) async throws { notices.removeAll { $0.id == id } }

    var hasGroup: Bool { true }
    var isAdmin: Bool { true }
    var isRoot: Bool { true }
    var computers: [AppModel.Computer] = [
        .init(id: "mac", name: "studio-mac", online: true, caps: ["admin", "dials", "hub"], os: "macos", admin: true,
              device: .init(form: "laptop", osVersion: "26.1", version: "0.6.0"), mode: "all", mayHub: true, hub: true),
        .init(id: "thinkpad", name: "thinkpad", online: true, os: "linux",
              device: .init(form: "laptop", osVersion: "Ubuntu 26.04", version: "0.6.0"), mode: "all"),
        .init(id: "win", name: "win-desk", online: false, os: "windows", device: .init(form: "desktop", osVersion: "11")),
        .init(id: "family", name: "iphone", online: true, role: "phone", os: "ios", admin: true),
        .init(id: "deck", name: "steamdeck", online: false, os: "linux", admin: true, frozen: true,
              device: .init(form: "console", osVersion: "SteamOS 3.8")),
        .init(id: "pi", name: "pi4", online: true, os: "linux",
              device: .init(form: "board", osVersion: "Raspberry Pi OS 13", version: "0.6.0"), mode: "all"),
    ]
    private var syncOff: AppModel.Hold?
    var devices: [AppModel.Computer] {
        noDevices ? [] : ([.init(id: "me", name: pad ? "ewok-ipad" : "ewok-iphone", online: true, role: "phone", os: "ios", isSelf: true,
               admin: true, isRoot: true, device: .init(form: pad ? "tablet" : "phone", osVersion: "27.0"), syncOff: syncOff)] + computers)
            .map { var c = $0; c.may = Self.may(c); return c }
    }

    /// What the main device may do with a device, as the core's
    /// roster::actions lists it for the screenshots.
    private static func may(_ c: AppModel.Computer) -> Set<String> {
        var out: Set<String> = ["rename", c.muted == nil ? "mute" : "unmute"]
        guard !c.isSelf else { return out }
        out.insert("remove")
        if c.role == "member", !c.frozen {
            if c.hub { out.insert("stop_hub") } else if c.mayHub || c.caps.contains("hub") { out.insert("make_hub") }
        }
        if c.admin { out.insert("take_admin") } else if c.canMakeAdmin, !c.frozen { out.insert("make_admin") }
        if c.frozen { out.insert("thaw") } else if c.admin { out.insert("freeze") }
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
    func stopHub(_ id: String) async throws {
        if let i = computers.firstIndex(where: { $0.id == id }) { computers[i].hub = false }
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
