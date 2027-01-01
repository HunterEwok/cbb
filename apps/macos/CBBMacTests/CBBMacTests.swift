// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import CBBScreens
import Carbon.HIToolbox
import SwiftUI
import XCTest
@testable import CBB

final class CBBMacTests: XCTestCase {
    /// A message goes out as the Go service reads it: a JSON line with the
    /// payload's length, then the payload.
    /// A file fetched for a remote paste carries the quarantine mark, as
    /// cbb's own files do.
    func testFetchedFileIsQuarantined() throws {
        XCTAssertEqual(FetchedCopy.quarantine(at: Date(timeIntervalSince1970: 0x654321ab)), "0083;654321ab;CBB;")
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-mark-\(UUID().uuidString)")
        XCTAssertTrue(FileManager.default.createFile(atPath: url.path, contents: Data("x".utf8)))
        defer { try? FileManager.default.removeItem(at: url) }
        try FetchedCopy.markDownloaded(url)
        var buf = [CChar](repeating: 0, count: 64)
        let n = url.withUnsafeFileSystemRepresentation { getxattr($0!, "com.apple.quarantine", &buf, buf.count, 0, 0) }
        XCTAssertGreaterThan(n, 0)
        XCTAssertTrue(String(cString: Array(buf[0..<max(0, n)]) + [0]).hasPrefix("0083;"))
    }

    func testEncode() throws {
        let data = try Control.encode(.init(op: "copy"), payload: Data("hi".utf8))
        let text = String(decoding: data, as: UTF8.self)
        XCTAssertEqual(text, "{\"args\":{},\"len\":2,\"op\":\"copy\"}\nhi")
    }

    /// A device reads from the group's list: its display name over its
    /// name, and its ID in hex.
    func testDevice() {
        var d = Cbb_Api_V1_Device()
        d.id = Data([0xab, 0x12])
        d.name = "deck"
        d.displayName = "Deck"
        d.kind = .computer
        d.os = "linux"
        d.osVersion = "Ubuntu 24.04"
        d.online = true
        d.self_p = true
        d.lastSeenMs = 5
        d.mode = "own"
        d.standing.muted = true
        d.standing.mutedUntilMs = 1_700_000_000_000
        let dev = Device(d)
        XCTAssertEqual(dev.id, "ab12")
        XCTAssertEqual(dev.name, "Deck")
        XCTAssertTrue(dev.online && dev.isSelf)
        XCTAssertEqual(dev.lastSeenMS, 5)
        XCTAssertEqual(dev.mode, "own")
        XCTAssertTrue(dev.muted)
        XCTAssertEqual(dev.mutedUntilMS, 1_700_000_000_000)
        XCTAssertEqual(dev.systemWithVersion, "Ubuntu 24.04")
        var bare = Cbb_Api_V1_Device()
        bare.id = Data([0xcd, 0x34])
        let other = Device(bare)
        XCTAssertEqual(other.name, "cd34")
        XCTAssertNil(other.mode)
        XCTAssertFalse(other.admin || other.online || other.muted)
        XCTAssertEqual(other.kind, .desktop)
    }

    /// The engine's answers make one status: this Mac's ID in hex, the
    /// reasons with their parameters, the removal and the newer records
    /// among them, and the group's settings.
    func testStatus() throws {
        var hello = Cbb_Api_V1_EngineHelloResult()
        hello.version = "dev"
        var s = Cbb_Api_V1_EngineStatusResult()
        s.device.id = Data([0x0a])
        s.group = "g"
        s.update = "0.6.1"
        s.bug = true
        var blocked = Cbb_Api_V1_Why()
        blocked.code = "host_silent"
        blocked.level = .stop
        blocked.device.name = "pi"
        blocked.detail = "no answer"
        var muted = Cbb_Api_V1_Why()
        muted.code = "muted"
        muted.level = .warn
        muted.untilMs = 1_700_000_000_000
        var newer = Cbb_Api_V1_Why()
        newer.code = "newer"
        newer.level = .info
        newer.value = "4"
        s.why = [blocked, muted, newer]
        var g = Cbb_Api_V1_GroupSnapshotResult()
        g.keyLevel = .keyProven
        g.copyTtlMs = 120_000
        let st = Status(hello: hello, status: s, group: g, away: .init(), notices: [])
        XCTAssertEqual(st.device, "0a")
        XCTAssertEqual(st.version, "dev")
        XCTAssertEqual(st.update, "0.6.1")
        XCTAssertTrue(st.bug)
        XCTAssertNil(st.over)
        XCTAssertNil(st.away)
        var way = Cbb_Api_V1_Away()
        way.on = true
        (way.server.error, way.server.detail) = ("no answer", "timed out")
        let away = Status(hello: hello, status: s, group: g, away: way, notices: []).away
        XCTAssertEqual(away?.connected, false)
        XCTAssertEqual([away?.error, away?.detail], ["no answer", "timed out"])
        XCTAssertEqual(st.why.map(\.code), ["host_silent", "muted", "newer"])
        XCTAssertEqual(st.why[0].level, "stop")
        XCTAssertEqual(st.why[0].device, "pi")
        XCTAssertNotNil(st.why[1].until)
        XCTAssertEqual(st.newer, 4)
        XCTAssertEqual(st.keyLevel, .keyProven)
        XCTAssertEqual(st.ttlMS, 120_000)
        XCTAssertEqual(st.secretTTLMS, 60_000, "an unset lifetime keeps the default")
        var removed = Cbb_Api_V1_Why()
        removed.code = "removed"
        s.why = [removed]
        s.group = ""
        XCTAssertEqual(Status(hello: hello, status: s, group: .init(), away: .init(), notices: []).over, "removed")
    }

    /// Each reason a device may have (docs/apps.md, "Why it does not
    /// sync") has words of its own.
    func testWhyWords() {
        let codes = [
            "alone", "away_off", "behind", "broken", "clock_off", "damaged", "devices_muted", "devices_offline", "devices_sync_off", "disk_full", "group_closed", "group_older", "host_silent",
            "key_lost", "muted", "new_network", "newer", "no_proof", "not_in_group", "not_met", "nothing_here", "removed",
            "sync_off", "update",
        ]
        for code in codes {
            XCTAssertNotEqual(WhyList.title(WhyReason(code: code, level: "stop")), Text(verbatim: code), code)
        }
    }

    /// An admin's mute and this Mac's sync turned off read from the
    /// status; the mute shows an alert that an admin ends.
    func testMute() {
        var s = Cbb_Api_V1_EngineStatusResult()
        s.group = "g"
        s.standing.syncOff = true
        s.standing.syncOffUntilMs = 1_700_000_000_000
        s.standing.muted = true
        let st = Status(hello: .init(), status: s, group: .init(), away: .init(), notices: [])
        XCTAssertTrue(st.muted)
        XCTAssertNil(MacModel.date(ms: st.mutedUntilMS))
        XCTAssertTrue(st.syncOff)
        XCTAssertEqual(MacModel.date(ms: st.syncUntilMS)?.timeIntervalSince1970, 1_700_000_000)
        let alerts = GroupAlerts.lines(st)
        XCTAssertEqual(alerts.count, 1)
        XCTAssertTrue(alerts[0].unmute)
        XCTAssertTrue(GroupAlerts.lines(Status()).isEmpty)
        XCTAssertTrue(GroupAlerts.lines(nil).isEmpty)
    }

    /// The symbol at the bottom of the window (HM22), and this Mac's own
    /// tile, which is online whatever the service's list says.
    @MainActor
    func testConnection() throws {
        let model = MacModel(defaults: try XCTUnwrap(UserDefaults(suiteName: "cbb-mac-connection-test")))
        var s = Cbb_Api_V1_EngineStatusResult()
        s.group = "g"
        func shown(internet: Bool) -> Connection {
            var away = Cbb_Api_V1_Away()
            away.on = internet
            model.show(status: Status(hello: .init(), status: s, group: .init(), away: away, notices: []), devices: [], view: .init())
            return model.connection
        }
        XCTAssertEqual(shown(internet: true), .good)
        XCTAssertEqual(shown(internet: false), .local)
        s.standing.syncOff = true
        XCTAssertEqual(shown(internet: true), .off)
        var me = Cbb_Api_V1_Device()
        me.self_p = true
        XCTAssertTrue(Device(me).online)
        XCTAssertFalse(Device(Cbb_Api_V1_Device()).online)
    }

    /// The member's notices read in a sentence each, with the devices by
    /// name, and a kind of a later version not at all.
    func testNotices() throws {
        func notice(_ kind: String, _ args: [String: String] = [:]) -> Cbb_Api_V1_Notice {
            var n = Cbb_Api_V1_Notice()
            n.id = kind
            n.kind = kind
            n.args = args
            return n
        }
        let names = ["ab12": "Studio"]
        // In whatever language the Mac speaks: the names in their
        // sentences.
        XCTAssertTrue(try XCTUnwrap(GroupNotices.text(notice("action_refused", ["device": "ab12"]), names: names)).contains("Studio"))
        XCTAssertTrue(try XCTUnwrap(GroupNotices.text(notice("action_no_answer", ["device": "cd34"]), names: names)).contains("cd34"))
        XCTAssertNil(GroupNotices.text(notice("later"), names: names))
        for kind in ["change_arriving", "recovery_not_saved", "admins_chip_key", "last_recovery_key", "former_recovery_key"] {
            XCTAssertNotNil(GroupNotices.text(notice(kind), names: [:]), kind)
        }
        let used = try XCTUnwrap(GroupNotices.text(notice("former_recovery_key", ["name": "Studio", "yubikey": "1234567"]), names: [:]))
        XCTAssertTrue(used.contains("Studio") && used.contains("1234567"), used)
        // A refusal names its sender; Allow only where the app turns the
        // switch on.
        XCTAssertTrue(try XCTUnwrap(GroupNotices.text(notice("refused", ["why": "paste_off", "by": "iPhone"]), names: names)).contains("iPhone"))
        XCTAssertEqual(Refusals.lift("paste_off"), .paste)
        XCTAssertNil(Refusals.lift("action_off"))
    }

    /// A refused command shows the advice for its word with the device's
    /// name, the device's own words only in the details.
    func testRefusalAdvice() {
        let r = MacModel.CommandRefused(why: "paste_off", reason: "remote paste is off here", device: "Desk")
        let (text, detail) = MacModel.summary(r)
        XCTAssertTrue(text.contains("Desk"), text)
        XCTAssertFalse(text.contains("remote paste is off here"), text)
        XCTAssertTrue(detail.contains("remote paste is off here"), detail)
        XCTAssertTrue(MacModel.refusal("a later word", on: "").contains(String(localized: "The device")))
    }

    /// An engine's error shows in the app's own words by its code, its
    /// English only in the details.
    func testEngineErrorsInOwnWords() {
        let root = ApiFailure(code: "rights/not_root", kind: .refused, message: "only the main device does this")
        XCTAssertEqual(MacModel.ownText(root), String(localized: "Only the group's main device can do this."))
        let rights = ApiFailure(code: "rights/admin", kind: .refused, message: "only an admin does this")
        let (text, detail) = MacModel.summary(rights)
        XCTAssertEqual(text, String(localized: "Only the main device or an admin can do this."))
        XCTAssertTrue(detail.contains("only an admin does this"), detail)
        for code in ["bus/not_built", "engine/not_written"] {
            let (text, detail) = MacModel.summary(ApiFailure(code: code, kind: .refused, message: "CBB cannot do this yet."))
            XCTAssertEqual(text, String(localized: "CBB cannot do this yet."))
            XCTAssertTrue(detail.contains(code), detail)
        }
        let own = [
            "screens/panic": String(localized: "Something in CBB broke, and the screen closed. Open it again."),
            "screens/bytes": String(localized: "Something in CBB broke, and the screen closed. Open it again."),
            "commands/not_done": String(localized: "The device is not connected. Try again when it shows as connected."),
            "clip/too_long": String(localized: "This text is too long."),
            "clip/over_limit": String(localized: "Not sent: this text is too large for the free server. More goes through a server of your own."),
            "clip/no_files": String(localized: "Not sent: images and files do not go through the free server. They go inside one network or through a server of your own."),
            "records/newer": String(localized: "A newer version of CBB saved this group. Update CBB on this device."),
            "admins/chip_key": String(localized: "The owner key is in the security chip of this device, so you confirm each device yourself."),
            "owner/asking": String(localized: "Another change of the group waits for your confirmation."),
            "owner/chip": String(localized: "This device's security chip did not answer. Try again."),
            "owner/nobody": String(localized: "CBB could not ask you to confirm it. Try again in a minute."),
            "owner/other_person": String(localized: "Another user of this device made the group, so only they can confirm this here."),
            "records/older": String(localized: "An earlier version of CBB made this group."),
            "group/settings_full": String(localized: "The group has no room for another device."),
            "rights/admins": String(localized: "The group has 16 admins, and it can have no more."),
            "records/key_lost": String(localized: "This device's security chip does not have the key to its group."),
            "records/damaged": String(localized: "The saved group of this device is damaged. Leave the group here, then join again."),
            "bus/broken_record": String(localized: "The saved group of this device is damaged. Leave the group here, then join again."),
            "records/full": String(localized: "This device's storage is full. Free up some space, then try again. If that does not help, restart this device."),
            "group/already": String(localized: "This device is already in a group."),
            "group/closed": String(localized: "The group is closed."),
            "group/unfinished": String(localized: "The change is not saved yet. CBB will finish it by itself."),
            "group/none": String(localized: "This device is in no group."),
            "away/consent": String(localized: "Allow sync over the internet first."),
        ]
        for (code, text) in own {
            XCTAssertEqual(MacModel.summary(ApiFailure(code: code, kind: .refused, message: "no")).0, text, code)
        }
        XCTAssertEqual(MacModel.summary(ApiFailure(code: "core/failed", kind: .failed, message: "something")).0,
                       String(localized: "The service could not do it. Try again."))
    }

    /// Every error of a device that joins has the app's own words, and only
    /// those (docs/reference/errors.md).
    func testJoiningErrors() {
        for code in ["join/not_code", "join/newer", "join/digits", "join/own_code", "join/group_code", "join/digits_wrong", "join/digits_late",
                     "join/digits_tried", "join/wrong_digits", "join/refused", "join/lost", "join/late", "join/tried", "join/not_saved",
                     "join/unfinished", "join/no_network", "join/main_away", "join/main_late", "join/file", "join/not_invite", "process/closed"] {
            let failure = ApiFailure(code: code, kind: .failed, message: "no")
            XCTAssertNotEqual(MacModel.summary(failure).0, MacModel.summary(ApiFailure(code: "join/other", kind: .failed, message: "no")).0, code)
        }
        XCTAssertNil(joiningText(ApiFailure(code: "process/unknown", kind: .failed, message: "no"), .main))
    }

    /// The code of a device that joins draws.
    func testCodeDraws() throws {
        let image = try XCTUnwrap(CodeImage.make("cbb://joiner?" + String(repeating: "aB3_", count: 60)))
        XCTAssertGreaterThan(image.width, 20)
    }

    /// Links the system opens: a Mac in no group joins by the code of a main
    /// device or an invitation, and an admin's takes the code of a new device.
    @MainActor
    func testLinksOpen() throws {
        let model = MacModel(defaults: try XCTUnwrap(UserDefaults(suiteName: "cbb-mac-links-test")))
        let code = "cbb://joiner?aB3_", main = "cbb://pair?aB3_", invitation = "cbb://join#aB3_"
        func opens(_ link: String) throws -> String? {
            (model.linked, model.message) = (nil, nil)
            model.open(try XCTUnwrap(URL(string: link)))
            XCTAssertEqual(model.linked == nil, model.message != nil, link)
            return model.linked?.screen
        }
        XCTAssertEqual(try opens(main), Screens.JN.name)
        XCTAssertEqual(try opens(invitation), Screens.JI.name)
        XCTAssertNil(try opens(code))
        var st = Status()
        (st.device, st.group) = ("01", "g1")
        var me = Cbb_Api_V1_Device()
        (me.id, me.self_p, me.admin) = (Data([1]), true, true)
        var (view, tile) = (Cbb_Api_V1_DevicesViewResult(), Cbb_Api_V1_Tile())
        tile.device = me.id
        view.tiles = [tile]
        model.show(status: st, devices: [me], view: view)
        XCTAssertEqual(try opens(code), Screens.AD.name)
        XCTAssertNil(try opens(main))
        XCTAssertNil(try opens(invitation))
    }

    /// What the app asks without changing anything goes without macOS's
    /// prompt and gives up after a while; a change asks first, and the
    /// wait for a process's next step has no time limit.
    func testEngineReads() {
        XCTAssertTrue(ServiceEngine.reads(.engineStatus(.init())))
        XCTAssertTrue(ServiceEngine.reads(.devicesView(.init())))
        XCTAssertFalse(ServiceEngine.reads(.membersRemove(.init())))
        XCTAssertFalse(ServiceEngine.reads(.processOpen(.init())))
        XCTAssertEqual(ServiceEngine.patience(.engineStatus(.init())), 10)
        XCTAssertEqual(ServiceEngine.patience(.processNext(.init())), 0)
        XCTAssertEqual(ServiceEngine.patience(.membersRemove(.init())), 0)
    }

    /// A request goes out in a frame: its length in four bytes, then it;
    /// a frame too large or empty is refused.
    func testFrames() throws {
        var req = ApiRequest()
        req.op = .engineStatus(.init())
        let body = try req.serializedData()
        var buffer = try ApiFrames.frame(body)
        XCTAssertEqual(buffer.count, body.count + 4)
        var part = buffer.prefix(3)
        XCTAssertNil(try ApiFrames.take(&part))
        XCTAssertEqual(try ApiFrames.take(&buffer), body)
        XCTAssertTrue(buffer.isEmpty)
        XCTAssertThrowsError(try ApiFrames.frame(Data()))
        XCTAssertThrowsError(try ApiFrames.frame(Data(count: ApiFrames.max + 1)))
    }

    func testBadHeader() {
        XCTAssertThrowsError(try Control.decode(Data("not json\n".utf8)))
        XCTAssertThrowsError(try Control.decode(Data(repeating: 0x41, count: Control.maxHeader + 1)))
    }

    /// Every argument reaches cbb as one word, whatever it holds.
    func testShellCommand() {
        let line = Admin.shellCommand("/usr/local/bin/cbb", ["update", "Bob's \"Mac\" $(x)"], details: true)
        XCTAssertEqual(line, #"CBB_DEBUG=1 '/usr/local/bin/cbb' 'update' 'Bob'\''s "Mac" $(x)'"#)
        XCTAssertEqual(Admin.shellCommand("/usr/local/bin/cbb", ["update"], details: false), "'/usr/local/bin/cbb' 'update'")
        XCTAssertEqual(Admin.appleScript(shell: #"a "b" \c"#), #"do shell script "a \"b\" \\c" with administrator privileges"#)
    }

    /// The app opens anew only when its bundle on disk names another
    /// version or build; a bundle half replaced says nothing.
    func testReplacedApp() throws {
        let app = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-app-\(UUID().uuidString)")
        let contents = app.appendingPathComponent("Contents")
        try FileManager.default.createDirectory(at: contents, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: app) }
        func put(_ info: [String: Any]) throws {
            try PropertyListSerialization.data(fromPropertyList: info, format: .xml, options: 0)
                .write(to: contents.appendingPathComponent("Info.plist"))
        }
        let running = AppUpdate.version(["CFBundleShortVersionString": "0.7.0", "CFBundleVersion": "70"])
        XCTAssertEqual(running, "0.7.0 (70)")
        XCTAssertFalse(AppUpdate.replaced(running, at: app))
        try put(["CFBundleShortVersionString": "0.7.0", "CFBundleVersion": "70"])
        XCTAssertFalse(AppUpdate.replaced(running, at: app))
        XCTAssertFalse(AppUpdate.replaced(nil, at: app))
        try put(["CFBundleShortVersionString": "0.7.0", "CFBundleVersion": "71"])
        XCTAssertTrue(AppUpdate.replaced(running, at: app))
        try put(["CFBundleShortVersionString": "0.7.1", "CFBundleVersion": "70"])
        XCTAssertTrue(AppUpdate.replaced(running, at: app))
        try put(["CFBundleName": "CBB"])
        XCTAssertFalse(AppUpdate.replaced(running, at: app))
    }

    func testAdminFailure() {
        XCTAssertEqual(Admin.failure("0:80: execution error: User canceled. (-128)"), .cancelled)
        XCTAssertEqual(
            Admin.failure("0:120: execution error: cbb: no device named nope in the group (1)"),
            .failed("no device named nope in the group", detail: "0:120: execution error: cbb: no device named nope in the group (1)")
        )
    }

    func testKind() {
        var phone = Device(id: "1", name: "phone", role: .phone, os: "ios")
        XCTAssertEqual(phone.kind, .phone)
        phone.form = "tablet"
        XCTAssertEqual(phone.kind, .tablet)
        XCTAssertEqual(Device(id: "2", name: "mac", os: "macos").kind, .laptop)
        XCTAssertEqual(Device(id: "3", name: "board", role: .small, os: "none").kind, .board)
    }

    func testOrbitSpots() {
        let spots = OrbitView.spots(count: 8, radii: [10, 20], center: .zero)
        XCTAssertEqual(spots.count, 8)
        XCTAssertEqual(spots[0].x, 0, accuracy: 1e-9)
        XCTAssertEqual(spots[0].y, -10, accuracy: 1e-9)
    }

    /// A refusal keeps its word of the catalogue beside its error, as the
    /// service sends it (docs/protocol.md, "Framing").
    func testRefusalWord() throws {
        let line = #"{"done":true,"error":"paste is off","why":"paste_off"}"#
        let (m, _, _) = try XCTUnwrap(try Control.decode(Data((line + "\n").utf8)))
        XCTAssertEqual(m.error, "paste is off")
        XCTAssertEqual(m.why, "paste_off")
    }

    /// The watch request of the paste target names its target and that it
    /// holds no clipboard, as the service reads them.
    func testWatchRequest() throws {
        var h = Control.Header(op: "watch")
        h.inject = "desktop"
        h.pasteOnly = true
        let text = String(decoding: try Control.encode(h), as: UTF8.self)
        XCTAssertEqual(text, "{\"args\":{\"inject\":\"desktop\",\"paste_only\":true},\"len\":0,\"op\":\"watch\"}\n")
        let line = #"{"op":"inject","seq":7,"args":{"method":"type","enter":true,"kind":"secret","name":"pi"}}"#
        let (m, _, _) = try XCTUnwrap(try Control.decode(Data((line + "\n").utf8)))
        XCTAssertEqual(m.seq, 7)
        XCTAssertEqual(m.method, "type")
        XCTAssertEqual(m.enter, true)
        XCTAssertEqual(m.name, "pi")
    }

    /// Typing makes Return and Tab keys, and Unicode events of at most 20
    /// units that never split a surrogate pair.
    func testStrokes() {
        let strokes = Injector.strokes(for: "ab\n\tc")
        XCTAssertEqual(strokes, [.text(Array("ab".utf16)), .key(CGKeyCode(kVK_Return)), .key(CGKeyCode(kVK_Tab)), .text(Array("c".utf16))])
        let long = String(repeating: "x", count: 19) + "\u{1F600}"
        let split = Injector.strokes(for: long)
        XCTAssertEqual(split, [.text(Array(String(repeating: "x", count: 19).utf16)), .text(Array("\u{1F600}".utf16))])
        XCTAssertTrue(Injector.strokes(for: "").isEmpty)
    }

    /// The window draws the member's view: its tiles in order, the
    /// devices in them as the list gives them, and whether the user
    /// changed the order.
    @MainActor
    func testView() throws {
        func tile(_ id: UInt8) -> Cbb_Api_V1_Tile {
            var t = Cbb_Api_V1_Tile()
            t.device = Data([id])
            return t
        }
        var office = Cbb_Api_V1_Collection()
        office.id = "c1"
        office.name = "Office"
        office.devices = [Data([0x0b]), Data([0x0c])]
        var c = Cbb_Api_V1_Tile()
        c.collection = office
        var view = Cbb_Api_V1_DevicesViewResult()
        view.tiles = [tile(0x01), tile(0x0a), c]
        view.custom = true
        let list: [Cbb_Api_V1_Device] = ([0x01, 0x0a, 0x0b, 0x0c] as [UInt8]).map { id in
            var d = Cbb_Api_V1_Device()
            d.id = Data([id])
            d.self_p = id == 0x01
            d.online = id == 0x0a
            return d
        }
        let model = MacModel(defaults: try XCTUnwrap(UserDefaults(suiteName: "cbb-mac-view-test")))
        var st = Status()
        st.device = "01"
        st.group = "g1"
        model.show(status: st, devices: list, view: view)
        XCTAssertEqual(model.arranged.map(\.id), ["d:01", "d:0a", "c:c1"])
        XCTAssertEqual(model.devices.map(\.id), ["01", "0a", "0b", "0c"])
        XCTAssertEqual(model.collection(holding: "0c")?.name, "Office")
        XCTAssertTrue(model.customOrder)
        XCTAssertEqual(model.others.count, 3)
        XCTAssertEqual(model.others.filter(\.online).map(\.id), ["0a"])
    }

    /// Settings fit their sheet: no row reaches past its edges (the language
    /// menu, sized to fit with its label, once widened every row to 608
    /// points and cut the rows' ends off). Laid out with a build's long
    /// version in a window that is never shown.
    @MainActor
    func testSettingsFit() throws {
        let model = MacModel(defaults: try XCTUnwrap(UserDefaults(suiteName: "cbb-mac-settings-test")))
        let version = "cbb v0.5.1-0.20261109114050-97499ee40fb3 darwin/arm64 with a longer tail"
        var st = Status()
        st.device = "01"
        st.group = "g1"
        st.version = version
        model.show(status: st, devices: [], view: .init())
        let host = NSHostingView(rootView: SettingsView().environmentObject(model).modifier(Themed()))
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 800, height: 900), styleMask: [.titled], backing: .buffered, defer: false)
        window.isReleasedWhenClosed = false
        window.contentView = host
        host.frame = NSRect(origin: .zero, size: host.fittingSize)
        host.layoutSubtreeIfNeeded()
        // Lists lay their rows out a turn later.
        RunLoop.main.run(until: Date().addingTimeInterval(0.3))
        host.layoutSubtreeIfNeeded()
        XCTAssertLessThanOrEqual(host.fittingSize.width, 460.5)
        var views: [NSView] = [host]
        var checked = 0
        while let v = views.popLast() {
            views += v.subviews
            guard !v.isHidden, v !== host, v.frame.width > 0 else { continue }
            let f = v.convert(v.bounds, to: host)
            XCTAssertGreaterThanOrEqual(f.minX, -0.5, "\(type(of: v)) starts left of Settings at \(f)")
            XCTAssertLessThanOrEqual(f.maxX, host.bounds.width + 0.5, "\(type(of: v)) ends right of Settings at \(f)")
            checked += 1
        }
        XCTAssertGreaterThan(checked, 3, "Settings laid out no views")
        window.contentView = nil
        window.close()
    }

    /// A received image of more pixels than the Mac decodes stays out of
    /// the TIFF; a small one goes in.
    func testReceivedImageBound() throws {
        func crc(_ bytes: [UInt8]) -> UInt32 {
            var c: UInt32 = 0xffff_ffff
            for b in bytes {
                c ^= UInt32(b)
                for _ in 0..<8 { c = c & 1 == 1 ? (c >> 1) ^ 0xedb8_8320 : c >> 1 }
            }
            return ~c
        }
        func be(_ v: UInt32) -> [UInt8] { [UInt8(v >> 24), UInt8(v >> 16 & 0xff), UInt8(v >> 8 & 0xff), UInt8(v & 0xff)] }
        func chunk(_ type: String, _ data: [UInt8]) -> [UInt8] {
            let body = Array(type.utf8) + data
            return be(UInt32(data.count)) + body + be(crc(body))
        }
        // The header of a PNG of 16384 by 16384 pixels: refused by its
        // header, whatever follows.
        let signature: [UInt8] = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]
        let ihdr: [UInt8] = be(16384) + be(16384) + [8, 6, 0, 0, 0]
        let idat: [UInt8] = [0x78, 0x9c, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01]
        var huge = signature
        huge += chunk("IHDR", ihdr)
        huge += chunk("IDAT", idat)
        huge += chunk("IEND", [])
        XCTAssertNil(PasteTarget.tiff(of: Data(huge)))
        let rep = try XCTUnwrap(NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 4, pixelsHigh: 4, bitsPerSample: 8, samplesPerPixel: 4,
                                                 hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0))
        let png = try XCTUnwrap(rep.representation(using: .png, properties: [:]))
        XCTAssertNotNil(PasteTarget.tiff(of: png))
    }

    /// Return, after a paste or for a typed line break, needs the consent
    /// the user wrote as that user; none is no consent.
    func testPasteConsent() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("cbb-consent-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("paste-consent.json")
        XCTAssertEqual(Injector.consent(at: file), Injector.PasteConsent())
        let none = Injector.PasteConsent()
        XCTAssertNotNil(Injector.consented(enter: true, typed: false, text: "a", consent: none))
        // The sender says it in its language by the catalogue's word.
        XCTAssertEqual(Injector.consented(enter: true, typed: false, text: "a", consent: none)?.why, "enter_off")
        XCTAssertNotNil(Injector.consented(enter: false, typed: true, text: "a\nrm -rf ~", consent: none))
        XCTAssertNil(Injector.consented(enter: false, typed: false, text: "a\nb", consent: none))
        XCTAssertNotNil(Injector.consented(enter: false, typed: false, text: "a", consent: nil))
        try Data(#"{"enter": true, "no_lock_check": false}"#.utf8).write(to: file)
        let yes = try XCTUnwrap(Injector.consent(at: file))
        XCTAssertTrue(yes.enter)
        XCTAssertNil(Injector.consented(enter: true, typed: true, text: "a\nb", consent: yes))
        try Data("{".utf8).write(to: file)
        XCTAssertNil(Injector.consent(at: file))
    }
}
