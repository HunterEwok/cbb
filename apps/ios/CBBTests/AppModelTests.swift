// SPDX-License-Identifier: AGPL-3.0-only

@testable import CBB
import AppIntents
import CBBKit
import LocalAuthentication
import SwiftUI
import XCTest

@MainActor
final class AppModelTests: XCTestCase {
    /// A home window's QR code (docs/protocol.md, section 6).
    let qr = "cbb://pair?addr=192.168.1.20:8764&fp=" + String(repeating: "ab", count: 32) + "&i=" + String(repeating: "11", count: 16)
        + "&c=123456"

    /// Only a window's code or six digits are dialed; anything else says
    /// why, with nothing joined.
    func testJoinByWindowRefusesOtherCodes() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        for text in ["", "https://example.com", "cbb://join?code=246802&addr=192.168.1.20:8767&fp=x", "cbb://invite#x", "12345", "1234567",
                     "12a456", "١٢٣٤٥٦"] {
            let ok = await m.joinByWindow(text)
            XCTAssertFalse(ok, text)
            XCTAssertNotNil(m.message, text)
        }
        XCTAssertTrue(g.windows.isEmpty)
        XCTAssertFalse(g.hasGroup)
        // Pasted from a terminal, spaces and newline included.
        let ok = await m.joinByWindow(" " + qr + "\n")
        XCTAssertTrue(ok)
        XCTAssertEqual(g.windows, [qr])
    }

    /// A joining device's code (D-154) names the device for "Add …?";
    /// anything else is no such code.
    func testJoinerName() {
        let s = String(repeating: "ab", count: 32), fp = String(repeating: "cd", count: 32)
        XCTAssertEqual(AppModel.joinerName("cbb://joiner?s=\(s)&fp=\(fp)&n=Mac%20mini"), "Mac mini")
        XCTAssertEqual(AppModel.joinerName(" CBB://JOINER?s=\(s)&fp=\(fp)\n"), "")
        for text in ["", qr, "cbb://joiner?n=x", "cbb://joiner?s=\(s)&n=x", "https://cbb.tools/joiner?s=\(s)&fp=\(fp)"] {
            XCTAssertNil(AppModel.joinerName(text), text)
        }
    }

    /// A watch's code (D-155): its name and nonce read back as written,
    /// and a text with a short, long or non-hex nonce is no watch's code.
    func testWatchJoinCode() {
        let nonce = String(repeating: "0f", count: 16)
        let code = WatchState.JoinCode(name: "Ewok's Watch & co", nonce: nonce)
        XCTAssertTrue(code.text.hasPrefix(WatchState.JoinCode.prefix))
        XCTAssertEqual(WatchState.JoinCode(code.text), code)
        XCTAssertEqual(WatchState.JoinCode(" cbb://watch?c=\(nonce.uppercased())\n"), WatchState.JoinCode(name: "", nonce: nonce))
        for text in ["", "cbb://watch?n=x", "cbb://watch?c=0f", "cbb://watch?c=\(nonce)0f", "cbb://watch?c=\(String(repeating: "zz", count: 16))",
                     "cbb://joiner?c=\(nonce)"] {
            XCTAssertNil(WatchState.JoinCode(text), text)
        }
    }

    /// Links the system opens: a window's link goes to the join screen on a
    /// phone in no group, a joining device's code to Add a device.
    func testLinksOpen() {
        let g = FakeGroup()
        let m = AppModel(group: g)
        m.open(URL(string: qr)!)
        XCTAssertEqual(m.linkedWindow, qr)
        let code = "cbb://joiner?s=" + String(repeating: "ab", count: 32) + "&fp=" + String(repeating: "cd", count: 32) + "&n=Pi"
        m.open(URL(string: code)!)
        XCTAssertEqual(m.linkedJoiner, code)
        m.open(URL(string: "cbb://other?x")!)
        XCTAssertEqual(m.linkedJoiner, code)
    }

    /// Six digits typed from a window's screen, spaces aside, go to the
    /// window found on the local network.
    func testJoinByWindowTakesSixDigits() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let ok = await m.joinByWindow(" 123 456 ")
        XCTAssertTrue(ok)
        XCTAssertEqual(g.windows, [""])
        XCTAssertEqual(g.digits, ["123456"])
    }

    func testSyncFromShortcut() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.computers = [.init(id: "a", name: "pi", online: true)]
        let m = AppModel(group: g, defaults: freshDefaults())
        let said = await m.syncFromShortcut()
        XCTAssertEqual(said, String(localized: "Done.", bundle: .app))
    }

    /// The gesture never waits for a computer: with none online it swaps at
    /// once and says it is done; the copy goes behind the scenes.
    func testSyncFromShortcutDoesNotWaitForAComputer() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.computers = [.init(id: "a", name: "pi", online: false)]
        let m = AppModel(group: g, defaults: freshDefaults())
        let started = ContinuousClock.now
        let said = await m.syncFromShortcut()
        XCTAssertEqual(said, String(localized: "Done.", bundle: .app))
        XCTAssertLessThan(ContinuousClock.now - started, .seconds(2))
    }

    /// Send as a secret, from the long press on the icon: the next opening
    /// syncs as the button does, its text as a secret, and only once; the
    /// button itself sends no secret.
    func testSendAsASecretFromTheIcon() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.computers = [.init(id: "a", name: "pi", online: true)]
        let m = AppModel(group: g, defaults: freshDefaults())
        let item = UIApplicationShortcutItem(type: QuickActions.secret, localizedTitle: "")
        XCTAssertFalse(QuickActions.take(UIApplicationShortcutItem(type: "other", localizedTitle: ""), into: m))
        XCTAssertFalse(m.secretPending)
        XCTAssertTrue(QuickActions.take(item, into: m))
        await m.opened()
        XCTAssertEqual(g.syncedSecret, true)
        XCTAssertFalse(m.secretPending)
        g.syncedSecret = nil
        await m.sync()
        XCTAssertEqual(g.syncedSecret, false)
    }

    /// The Shortcuts action can run on a locked phone's lock screen, so its
    /// answer names the device a copy came from but never shows the copy.
    func testSyncFromShortcutDoesNotShowTheCopy() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.computers = [.init(id: "a", name: "pi", online: true)]
        g.syncResult = .fetched(from: "Mac.lan", preview: "hunter2")
        let m = AppModel(group: g, defaults: freshDefaults())
        let said = await m.syncFromShortcut()
        XCTAssertEqual(said, String(localized: "Done.", bundle: .app))
        XCTAssertFalse(said.contains("hunter2"))
        XCTAssertTrue(String(describing: SyncClipboardIntent.authenticationPolicy).contains("requiresAuthentication"),
                      "the shortcut runs on a locked phone")
    }

    /// The keys sign without asking only for the window after a Face ID
    /// check: then, or when the window is ended, the renewer's copy of the
    /// context stops too.
    func testFaceIDWindowEndsForEveryHolder() {
        var now = Date(timeIntervalSince1970: 1_000)
        let auth = LiveGroup.Authorization(lasts: 300, now: { now })
        XCTAssertNil(auth.context())
        let first = LAContext()
        auth.keep(first)
        XCTAssertTrue(auth.context() === first)
        now += 299
        XCTAssertTrue(auth.context() === first)
        now += 1
        XCTAssertNil(auth.context(), "the window ends after its time")
        XCTAssertNil(auth.context())
        auth.keep(LAContext())
        XCTAssertNotNil(auth.context())
        auth.end()
        XCTAssertNil(auth.context(), "going to the background ends it at once")
        auth.keep(LAContext())
        now -= 10
        XCTAssertNil(auth.context(), "a clock set back does not stretch it")
    }

    /// A notice names a device the group lists by its name, and one it
    /// does not list by its ID.
    func testNoticeNamesTheDevice() {
        var n = Notice()
        (n.id, n.kind, n.args) = ("s", "admins_silent", ["device": "deck", "days_left": "12"])
        XCTAssertEqual(NoticesCard.text(n, names: ["deck": "steamdeck"]),
                       String(localized: "No word from the admin \("steamdeck") for a long time: its admin rights end in \(12) days unless it connects.", bundle: .app))
        XCTAssertEqual(NoticesCard.text(n, names: [:]),
                       String(localized: "No word from the admin \("deck") for a long time: its admin rights end in \(12) days unless it connects.", bundle: .app))
    }

    func testSaidNamesWhereAndWhat() {
        XCTAssertEqual(AppModel.said(.sent(to: ["Mac.lan"])), String(localized: "Sent to \("Mac.lan").", bundle: .app))
        XCTAssertEqual(AppModel.said(.fetched(from: "Mac.lan", preview: "hello")),
                       String(localized: "Ready to paste: “\("hello")” from \("Mac.lan").", bundle: .app))
        XCTAssertEqual(AppModel.said(.fetched(from: nil, preview: nil)), String(localized: "Ready to paste.", bundle: .app))
        XCTAssertEqual(LiveGroup.preview("  first line  \nsecond"), "first line")
        XCTAssertEqual(LiveGroup.preview(String(repeating: "a", count: 40), max: 30), String(repeating: "a", count: 30) + "…")
    }

    /// A copy an app marked concealed, as password managers do, goes to
    /// the group as a secret; any other copy as an ordinary one.
    func testAConcealedCopyGoesAsASecret() {
        XCTAssertTrue(LiveGroup.concealed(["public.utf8-plain-text", "org.nspasteboard.ConcealedType"]))
        XCTAssertFalse(LiveGroup.concealed(["public.utf8-plain-text"]))
        XCTAssertFalse(AppModel.Board(text: "plain").secret)
    }

    /// Push stays off until the person turns it on.
    func testPushIsOffUntilTurnedOn() {
        let kept = UserDefaults.standard.object(forKey: PushSetup.onKey)
        defer { UserDefaults.standard.set(kept, forKey: PushSetup.onKey) }
        UserDefaults.standard.removeObject(forKey: PushSetup.onKey)
        XCTAssertFalse(PushSetup.shared.on)
    }

    func testSyncFromShortcutWithoutAGroupDoesNotWait() async {
        let m = AppModel(group: PendingGroup(), defaults: freshDefaults())
        let started = ContinuousClock.now
        let said = await m.syncFromShortcut()
        XCTAssertFalse(said.isEmpty)
        // Well under the five seconds it would wait; a busy simulator took 2.4 s.
        XCTAssertLessThan(ContinuousClock.now - started, .seconds(4))
    }

    func testRefreshInBackground() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.computers = [.init(id: "a", name: "pi", online: true)]
        let m = AppModel(group: g, defaults: freshDefaults())
        await m.refreshInBackground(wait: .seconds(5), records: .milliseconds(10))
        // Once when a computer is online, and again after the records' moment.
        XCTAssertEqual(g.refreshed, 2)
        XCTAssertEqual(m.computers.map(\.id), ["a"])
    }

    func testRefreshInBackgroundWithoutAGroupDoesNotWait() async {
        let g = FakeGroup()
        let m = AppModel(group: g, defaults: freshDefaults())
        let started = ContinuousClock.now
        await m.refreshInBackground(wait: .seconds(5))
        XCTAssertEqual(g.refreshed, 0)
        XCTAssertLessThan(ContinuousClock.now - started, .seconds(4))
    }

    func testIPv4AddressesFirst() {
        XCTAssertEqual(LocalAddresses.ordered(["[fd00::5]:8767", "192.168.1.20:8767", "[fe80::1]:8767", "10.0.0.2:8767"]),
                       ["192.168.1.20:8767", "10.0.0.2:8767", "[fd00::5]:8767", "[fe80::1]:8767"])
    }

    /// A group that admits and syncs as told.
    @MainActor
    final class FakeGroup: GroupController {
        var hasGroup = false
        /// The member's view, the changes sent to it, and whether it refuses them.
        var tiles: Arrangement.View<String>?
        var ops: [Arrangement.Op] = []
        var refuse = false
        struct Refused: Error {}
        func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>? {
            if let op {
                if refuse { throw Refused() }
                ops.append(op)
            }
            return tiles
        }
        var isAdmin = true
        var prepared = 0
        func prepare() throws { prepared += 1 }
        var computers: [AppModel.Computer] = []
        /// The windows' codes dialed and the digits typed: joining one puts
        /// the phone in its group, as a member.
        var windows: [String] = []
        var digits: [String] = []
        func joinByWindow(_ qr: String, digits typed: String) async throws {
            windows.append(qr)
            if !typed.isEmpty { digits.append(typed) }
            hasGroup = true
            isAdmin = false
            computers = [.init(id: "a", name: "pi", online: true)]
        }
        var syncResult: AppModel.SyncResult = .sent(to: [])
        var syncedSecret: Bool?
        func sync(board: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult {
            syncedSecret = secret
            return syncResult
        }
        var refreshed = 0
        func refresh() async { refreshed += 1 }
        var devices: [AppModel.Computer] { computers + [.init(id: "me", name: "iPhone", online: true, role: "phone", isSelf: true, syncOff: syncOff)] }
        /// Internet's switch, nil for a group that does not tell.
        var internet: Bool?
        func awayStatus() async -> (on: Bool, status: AwayFromHome.Status, error: Error?, hub: String?, hubs: [String])? {
            internet.map { ($0, .atHome, nil, nil, []) }
        }
        func setAwayFromHome(_ on: Bool) async throws { internet = on }
        var syncOff: AppModel.Hold?
        func setSync(_ on: Bool, forMS: Int64) throws {
            syncOff = on ? nil : AppModel.Hold(ms: forMS > 0 ? Int64(Date().timeIntervalSince1970 * 1000) + forMS : 0)
        }
        func setMuted(_ id: String, _ on: Bool, forMS: Int64) async throws {
            guard isAdmin else { throw LiveGroup.Failure.notAdmin }
            if let i = computers.firstIndex(where: { $0.id == id }) {
                computers[i].muted = on ? AppModel.Hold(ms: forMS > 0 ? Int64(Date().timeIntervalSince1970 * 1000) + forMS : 0) : nil
            }
        }
        func remove(_ id: String) async throws { computers.removeAll { $0.id == id } }
        func rename(_ id: String, to name: String) async throws {
            guard !name.isEmpty else { throw Engine.Failure(code: "api/args", kind: .refused, message: "a name has 1 to 64 characters") }
            if let i = computers.firstIndex(where: { $0.id == id }) { computers[i].name = name }
        }
        func makeAdmin(_ id: String) async throws {
            guard let i = computers.firstIndex(where: { $0.id == id && $0.canMakeAdmin }) else { throw LiveGroup.Failure.notRoot }
            (computers[i].admin, computers[i].canMakeAdmin) = (true, false)
        }
        var over: String?
        var isRoot = false
        /// What the person did with the recovery key of a group being made,
        /// and why making it fails.
        var kept: [Bool] = []
        var makingFails: Error?
        func newGroup() async throws -> RecoverySheet {
            if let makingFails { throw makingFails }
            return RecoverySheet(qr: "CBBR", text: "ABCD")
        }
        func sheetKept(_ k: Bool) async throws {
            if let makingFails { throw makingFails }
            kept.append(k)
            (hasGroup, isRoot) = (true, true)
        }
        /// The group is closed and this phone still in it.
        var closed = false
        /// What the next close fails with.
        var unclosed: Error?
        /// How the phone was asked to leave.
        var leaves: [Leaving] = []
        func leave(_ how: Leaving) async throws -> Bool {
            leaves.append(how)
            guard hasGroup else { throw LiveGroup.Failure.noGroup }
            if isRoot, !computers.isEmpty, !closed, how != .withoutClosing {
                guard how == .close else { throw LiveGroup.Failure.rootLeaves(computers.map(\.name)) }
                if let e = unclosed { throw e }
                closed = true
                tiles = .init(warnings: [WhyReason(code: "group_closed", level: "stop")])
                return true
            }
            (hasGroup, computers, isAdmin, closed) = (false, [], true, false)
            return false
        }
    }

    /// Home refreshes every two seconds; a refresh that finds the group as
    /// it was tells the views nothing, so the screen is not drawn again,
    /// and one that finds a change tells them.
    func testRefreshWithoutChangeChangesNothing() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let ok = await m.joinByWindow(qr)
        XCTAssertTrue(ok)
        await m.refresh()
        var changes = 0
        let watch = m.objectWillChange.sink { changes += 1 }
        defer { watch.cancel() }
        await m.refresh()
        await m.refresh()
        XCTAssertEqual(changes, 0, "a refresh without a change told the views of one")
        g.computers[0].name = "pi4"
        await m.refresh()
        XCTAssertGreaterThan(changes, 0)
        XCTAssertEqual(m.devices.first { $0.id == "a" }?.name, "pi4")
    }

    /// The admin's buttons follow the role the group's state tells after
    /// the start, as when the engine answers after the first screen.
    func testRefreshTakesTheRole() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.isAdmin = false
        let m = AppModel(group: g)
        XCTAssertFalse(m.isAdmin)
        g.isAdmin = true
        g.isRoot = true
        await m.refresh()
        XCTAssertTrue(m.isAdmin, "the root phone shows Add a device")
        XCTAssertTrue(m.isRoot)
        g.isAdmin = false
        g.isRoot = false
        await m.refresh()
        XCTAssertFalse(m.isAdmin)
    }

    /// Create a group: the phone is in the group and goes Home once the
    /// person kept the recovery key or went on without it. An error at that
    /// step leaves the key on the screen, since there is no group yet.
    func testCreatingAGroup() async {
        for keep in [true, false] {
            let g = FakeGroup()
            let m = AppModel(group: g)
            let making = Task { await m.createGroup() }
            while m.newSheet == nil { await Task.yield() }
            XCTAssertEqual(m.phase, .start)
            g.makingFails = Engine.Failure(code: "records/files", kind: .failed, message: "no room")
            await m.sheetKept(keep)
            XCTAssertNotNil(m.newSheet)
            XCTAssertNotNil(m.message)
            XCTAssertFalse(g.hasGroup)
            g.makingFails = nil
            await m.sheetKept(keep)
            await making.value
            XCTAssertNil(m.newSheet)
            XCTAssertNil(m.message)
            XCTAssertEqual(g.kept, [keep])
            XCTAssertEqual(m.phase, .home)
            XCTAssertTrue(m.isRoot)
            XCTAssertTrue(m.highlightAdd)
        }
    }

    /// The engine that made the group started again while the key showed: the
    /// key is no group's, so it goes, and Start says so.
    func testCreationThatIsGoneTakesTheSheetAway() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let making = Task { await m.createGroup() }
        while m.newSheet == nil { await Task.yield() }
        g.makingFails = Engine.Failure(code: "process/unknown", kind: .refused, message: "no such process")
        await m.sheetKept(true)
        await making.value
        XCTAssertNil(m.newSheet)
        XCTAssertFalse(g.hasGroup)
        XCTAssertEqual(m.phase, .start)
        let said = String(localized: "This was not finished. Start it again.", bundle: .app)
        XCTAssertTrue(m.message?.hasPrefix(said) ?? false, m.message ?? "")
    }

    /// A person who does not confirm is back on Start and reads that nothing
    /// changed, whoever noticed it: iOS or the engine.
    func testNotConfirmingMakesNoGroup() async {
        let errors: [Error] = [LAError(.userCancel), Engine.Failure(code: "owner/declined", kind: .refused, message: "no")]
        for error in errors {
            let g = FakeGroup()
            g.makingFails = error
            let m = AppModel(group: g)
            await m.createGroup()
            XCTAssertNil(m.newSheet)
            XCTAssertFalse(m.busy)
            XCTAssertEqual(m.phase, .start)
            let said = String(localized: "You did not confirm it, so nothing changed.", bundle: .app)
            XCTAssertTrue(m.message?.hasPrefix(said) ?? false, m.message ?? "")
        }
    }

    /// A phone that leaves is back on Start with a new key; the root leaves
    /// only alone; a phone in no group has nothing to leave.
    func testLeave() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let ok = await m.joinByWindow(qr)
        XCTAssertTrue(ok)
        g.isRoot = true
        var left = await m.leave()
        XCTAssertFalse(left)
        XCTAssertEqual(m.phase, .home)
        XCTAssertTrue(m.message?.contains("pi") ?? false, m.message ?? "")
        g.isRoot = false
        let prepared = g.prepared
        left = await m.leave()
        XCTAssertTrue(left)
        XCTAssertEqual(m.phase, .start)
        XCTAssertNil(m.over)
        XCTAssertEqual(g.prepared, prepared + 1)
        XCTAssertNil(m.message)
        left = await m.leave()
        XCTAssertFalse(left)
        XCTAssertEqual(m.message, AppModel.describe(LiveGroup.Failure.noGroup, log: false))
    }

    /// Once the engine erased a group that is over, the phone is back on
    /// Start, which says why, also after a restart and until the next group.
    func testAGroupThatIsOver() async {
        for why in ["removed", "group_closed"] {
            let g = FakeGroup()
            let m = AppModel(group: g)
            let ok = await m.joinByWindow(qr)
            XCTAssertTrue(ok)
            XCTAssertNil(m.over)
            (g.hasGroup, g.computers, g.over) = (false, [], why)
            await m.refresh()
            XCTAssertEqual(m.phase, .start)
            XCTAssertEqual(m.over, why)
            let next = AppModel(group: g)
            XCTAssertEqual(next.phase, .start)
            XCTAssertEqual(next.over, why)
            g.over = nil
            let again = await m.joinByWindow(qr)
            XCTAssertTrue(again)
            XCTAssertNil(m.over)
            XCTAssertEqual(m.phase, .home)
        }
    }

    /// The main device of a group with other devices closes it after the
    /// person saw them, and stays in it; what goes wrong leaves everything as
    /// it was, to be tried again. It leaves the closed group as any device.
    func testRootClosesTheGroupThenLeaves() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let ok = await m.joinByWindow(qr)
        XCTAssertTrue(ok)
        g.isRoot = true
        g.computers = [.init(id: "a", name: "pi", online: true), .init(id: "b", name: "tv", online: false)]
        await m.refresh()
        var left = await m.leave()
        XCTAssertFalse(left)
        XCTAssertEqual(m.closesFor, ["pi", "tv"])
        g.unclosed = Engine.Failure(code: "group/unfinished", kind: .unavailable, message: "")
        left = await m.leave(.close)
        XCTAssertFalse(left)
        XCTAssertEqual(m.message, String(localized: "The change is not saved yet. CBB will finish it by itself.", bundle: .app))
        g.unclosed = nil
        XCTAssertTrue(m.closes)
        left = await m.leave(.close)
        XCTAssertTrue(left)
        XCTAssertEqual(m.phase, .home)
        XCTAssertTrue(m.groupClosed)
        XCTAssertFalse(m.closes, "it only leaves from now on")
        XCTAssertTrue(m.closesFor.isEmpty)
        XCTAssertEqual(m.message, String(localized: "The group is closed. Keep this device on until the others have all been on, then leave the group.", bundle: .app))
        left = await m.leave()
        XCTAssertTrue(left)
        XCTAssertEqual(m.phase, .start)
        XCTAssertNil(m.message)
    }

    /// The main device whose key for closing is gone is asked once more, and
    /// leaves the group to the others only after that; another failure to
    /// close asks nothing.
    func testRootWithoutItsKeyLeavesTheGroupToTheOthers() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let ok = await m.joinByWindow(qr)
        XCTAssertTrue(ok)
        g.isRoot = true
        g.computers = [.init(id: "a", name: "pi", online: true)]
        await m.refresh()
        g.unclosed = Engine.Failure(code: "records/key", kind: .unavailable, message: "")
        var left = await m.leave(.close)
        XCTAssertFalse(left)
        XCTAssertFalse(m.keysGone, "the key may open later")
        g.unclosed = Engine.Failure(code: "records/key_lost", kind: .unavailable, message: "")
        left = await m.leave(.close)
        XCTAssertFalse(left)
        XCTAssertTrue(m.keysGone)
        XCTAssertEqual(m.phase, .home)
        left = await m.leave(.withoutClosing)
        XCTAssertTrue(left)
        XCTAssertFalse(m.keysGone)
        XCTAssertEqual(m.phase, .start)
        XCTAssertEqual(g.leaves, [.close, .close, .withoutClosing])
    }

    func testRename() async {
        let g = FakeGroup()
        g.computers = [.init(id: "a", name: "pi", online: true)]
        let m = AppModel(group: g)
        await m.rename("a", to: "living room")
        XCTAssertEqual(m.devices.first { $0.id == "a" }?.name, "living room")
        XCTAssertNotNil(m.message)
        await m.rename("a", to: "")
        XCTAssertEqual(m.devices.first { $0.id == "a" }?.name, "living room")
    }

    /// The house turns sync off for a time or until it is turned on again,
    /// and on, and the control in Control Center shows it; an admin mutes a
    /// device and unmutes it; a mute that ended holds no more.
    func testPauseAndMute() async {
        let g = FakeGroup()
        g.computers = [.init(id: "a", name: "pi", online: true)]
        g.hasGroup = true
        let m = AppModel(group: g)
        XCTAssertNil(m.syncOff)
        m.turnSync(false, forMS: MuteTime.hour.ms())
        XCTAssertEqual(m.syncOff?.until?.timeIntervalSinceNow ?? 0, 3600, accuracy: 60)
        m.turnSync(false, forMS: MuteTime.ever.ms())
        XCTAssertNotNil(m.syncOff)
        XCTAssertNil(m.syncOff?.until)
        // The house in Control Center follows it.
        XCTAssertEqual(SyncSwitch.isOn, false)
        m.turnSync(true)
        XCTAssertNil(m.syncOff)
        XCTAssertEqual(SyncSwitch.isOn, true)
        await m.setMuted("a", true, forMS: MuteTime.hour.ms())
        XCTAssertNotNil(m.devices.first { $0.id == "a" }?.muted?.until)
        await m.setMuted("a", false)
        XCTAssertNil(m.devices.first { $0.id == "a" }?.muted)
        g.isAdmin = false
        await m.setMuted("a", true)
        XCTAssertNil(m.devices.first { $0.id == "a" }?.muted)
        XCTAssertNotNil(m.message)
        XCTAssertNil(AppModel.Hold(ms: 1_000))
        XCTAssertNil(AppModel.Hold(ms: nil))
        XCTAssertEqual(AppModel.Hold(ms: 0), AppModel.Hold(until: nil))
        XCTAssertEqual(AppModel.describe(LiveGroup.Failure.muted, details: false, log: false), String(localized: "This device is muted: its copies do not reach the group.", bundle: .app))
    }

    func testMakeAdmin() async {
        let g = FakeGroup()
        g.computers = [.init(id: "a", name: "pi", online: true, canMakeAdmin: true), .init(id: "b", name: "deck", online: true)]
        let m = AppModel(group: g)
        await m.makeAdmin("a")
        XCTAssertEqual(m.devices.first { $0.id == "a" }?.admin, true)
        XCTAssertEqual(m.devices.first { $0.id == "a" }?.canMakeAdmin, false)
        XCTAssertNotNil(m.message)
        m.message = nil
        await m.makeAdmin("b")
        XCTAssertEqual(m.devices.first { $0.id == "b" }?.admin, false)
        XCTAssertNotNil(m.message)
    }

    /// Home draws the member's tiles, each device as the group lists it,
    /// and sends the user's changes; one the member refuses says why.
    func testArrangement() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.computers = [.init(id: "a", name: "pi", online: true), .init(id: "b", name: "deck", online: false),
                       .init(id: "c", name: "mac", online: true)]
        let m = AppModel(group: g)
        // No member yet: the group's order, this phone first.
        XCTAssertEqual(m.arranged.map(\.id), ["d:me", "d:a", "d:b", "d:c"])
        XCTAssertFalse(m.customOrder)

        g.tiles = .init(tiles: [.device("me"), .collection(id: "c1", name: "Office", devices: ["a", "c"]), .device("b")],
                        online: 2, others: 3, custom: true)
        XCTAssertEqual(m.newCollection("Office", devices: ["a", "c"]), "c1")
        XCTAssertEqual(g.ops, [.new(name: "Office", devices: ["a", "c"])])
        XCTAssertEqual(m.arranged.map(\.id), ["d:me", "c:c1", "d:b"])
        XCTAssertTrue(m.customOrder)
        XCTAssertEqual(m.collection("c1")?.1.map(\.name), ["pi", "mac"])
        XCTAssertEqual(m.collection(holding: "c")?.id, "c1")
        XCTAssertEqual(m.collections(apartFrom: "b").map(\.id), ["c1"])
        XCTAssertTrue(m.collections(apartFrom: "a").isEmpty)

        // A change the member refuses leaves the tiles as they were and says why.
        g.refuse = true
        XCTAssertFalse(m.arrange(.rename(collection: "c9", name: "Kids")))
        XCTAssertNotNil(m.message)
        XCTAssertEqual(m.arranged.map(\.id), ["d:me", "c:c1", "d:b"])
    }

    func testJoinByWindowGoesHome() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        XCTAssertEqual(m.phase, .start)
        let bad = await m.joinByWindow("not a code")
        XCTAssertFalse(bad)
        XCTAssertNotNil(m.message)
        let ok = await m.joinByWindow(qr)
        XCTAssertTrue(ok)
        XCTAssertEqual(m.phase, .home)
        XCTAssertEqual(m.computers.map(\.name), ["pi"])
        XCTAssertNil(m.message)
        await m.sync()
        XCTAssertNotNil(m.message)
        XCTAssertEqual(m.devices.count, 2)
        await m.remove("a")
        XCTAssertEqual(m.devices.map(\.id), ["me"])
        XCTAssertTrue(m.computers.isEmpty)
    }

    func testJoin() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        m.startJoining()
        XCTAssertEqual(m.phase, .joining)
        _ = await m.joinByWindow(qr)
        XCTAssertEqual(g.windows, [qr])
        XCTAssertEqual(m.phase, .home)
        XCTAssertFalse(m.isAdmin)

        let pending = AppModel()
        pending.startJoining()
        _ = await pending.joinByWindow(qr)
        XCTAssertEqual(pending.phase, .joining, "the screen stays, with the error")
        XCTAssertNotNil(pending.message)
        pending.cancelJoin()
        XCTAssertEqual(pending.phase, .start)
        XCTAssertNil(pending.message)
    }

    func testPendingGroup() async {
        let m = AppModel()
        XCTAssertEqual(m.phase, .start)
        let ok = await m.joinByWindow(qr)
        XCTAssertFalse(ok)
        XCTAssertEqual(m.message, AppModel.describe(PendingGroup.Failure.notReady))
    }

    func testSplit() {
        XCTAssertEqual(LocalAddresses.split("192.168.1.20:8767")?.0, "192.168.1.20")
        XCTAssertEqual(LocalAddresses.split("192.168.1.20:8767")?.1, 8767)
        XCTAssertEqual(LocalAddresses.split("[fd00::5]:8767")?.0, "fd00::5")
        XCTAssertNil(LocalAddresses.split("host"))
        XCTAssertNil(LocalAddresses.split(":80"))
    }

    func testDescribe() {
        XCTAssertNotEqual(AppModel.describe(LiveGroup.Failure.noNetwork, details: false),
                          AppModel.describe(LiveGroup.Failure.timedOut, details: false))
        XCTAssertTrue(AppModel.describe(LiveGroup.Failure.unreachable, details: true).contains("unreachable"))
    }

    /// What CBB does not do yet is said as such, by the engine's code, and
    /// the code stands in the details; any other refusal has the general
    /// text.
    func testDescribeNotYet() {
        for code in ["bus/not_built", "engine/not_written"] {
            let e = Engine.Failure(code: code, kind: .refused, message: "CBB cannot do this yet.", details: "x")
            XCTAssertEqual(AppModel.describe(e, details: false), String(localized: "CBB cannot do this yet.", bundle: .app))
            XCTAssertTrue(AppModel.describe(e, details: true).contains(code))
        }
        let own = [
            "clip/too_long": String(localized: "This text is too long.", bundle: .app),
            "records/newer": String(localized: "A newer version of CBB saved this group. Update CBB on this device.", bundle: .app),
            "commands/not_done": String(localized: "The device is not connected. Try again when it shows as connected.", bundle: .app),
            "records/key_lost": String(localized: "This device's security chip does not have the key to its group.", bundle: .app),
            "group/already": String(localized: "This device is already in a group.", bundle: .app),
            "group/closed": String(localized: "The group is closed.", bundle: .app),
            "group/unfinished": String(localized: "The change is not saved yet. CBB will finish it by itself.", bundle: .app),
            "group/none": String(localized: "This device is in no group.", bundle: .app),
            "away/consent": String(localized: "Allow sync over the internet first.", bundle: .app),
        ]
        for (code, text) in own {
            XCTAssertEqual(AppModel.describe(Engine.Failure(code: code, kind: .refused, message: "no"), details: false), text, code)
        }
        let other = Engine.Failure(code: "group/unheard", kind: .refused, message: "no")
        XCTAssertEqual(AppModel.describe(other, details: false), String(localized: "Something went wrong. Try again.", bundle: .app))
    }

    /// The arrow keys go through the devices by one and stop at the ends.
    func testArrowSteps() {
        let ids = ["a", "b", "c"]
        XCTAssertEqual(ArrowKeys.step(1, from: "a", in: ids), "b")
        XCTAssertEqual(ArrowKeys.step(-1, from: "b", in: ids), "a")
        XCTAssertEqual(ArrowKeys.step(1, from: "c", in: ids), "c")
        XCTAssertEqual(ArrowKeys.step(-1, from: "a", in: ids), "a")
        XCTAssertEqual(ArrowKeys.step(1, from: nil, in: ids), "a")
        XCTAssertEqual(ArrowKeys.step(-1, from: "gone", in: ids), "c")
        XCTAssertNil(ArrowKeys.step(1, from: nil, in: [String]()))
    }

    /// Each key has one command, before the system's own, and a command is
    /// one step; from right to left the arrows change sides.
    @MainActor func testArrowKeys() throws {
        let view = ArrowKeys.KeysView()
        XCTAssertEqual(view.keyCommands, [])
        (view.arrows, view.escape) = (true, true)
        let keys = try XCTUnwrap(view.keyCommands)
        XCTAssertEqual(Set(keys.map(\.input)).count, 5)
        XCTAssertEqual(keys.count, 5)
        XCTAssertTrue(keys.allSatisfy(\.wantsPriorityOverSystemBehavior))
        var steps: [Int] = [], closed = 0
        view.move = { steps.append($0) }
        view.close = { closed += 1 }
        for key in keys.dropLast() { view.arrow(key) }
        XCTAssertEqual(steps, [-1, -1, 1, 1])
        view.mirrored = true
        steps = []
        for key in keys.dropLast() { view.arrow(key) }
        XCTAssertEqual(steps, [1, -1, -1, 1])
        view.escaped(keys[4])
        XCTAssertEqual(closed, 1)
    }

    /// CBB off and on again leaves Internet where it was (HM5, HM7), and
    /// the symbol at the bottom of Home follows both (HM22).
    func testConnection() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.internet = true
        let m = AppModel(group: g, defaults: freshDefaults())
        await m.setAway(true)
        XCTAssertEqual(m.connection, .good)
        m.turnSync(false)
        XCTAssertEqual(m.connection, .off)
        XCTAssertEqual(g.internet, true)
        m.turnSync(true)
        XCTAssertEqual(m.connection, .good)
        await m.setAway(false)
        XCTAssertEqual(m.connection, .local)
    }

    func testThemes() {
        XCTAssertEqual(Tokens.themes.count, 12)
        XCTAssertEqual(Tokens.themes[0].name, "board")
        let first = Tokens.themes[0]
        XCTAssertEqual(Appearance.system.palette(first.name, for: .dark), first.dark)
        XCTAssertEqual(Appearance.system.palette(first.name, for: .light), first.light)
        XCTAssertEqual(Appearance.dark.palette("swiss", for: .light), ThemeChoice.theme("swiss").dark)
        XCTAssertEqual(Appearance.light.palette("unknown", for: .dark), first.light)
        XCTAssertEqual(Set(Appearance.allCases.map { $0.palette("precise", for: .dark).dark }), [true, false])
        XCTAssertTrue(ThemeChoice.theme("glass").style.material.isGlass)
        XCTAssertEqual(ThemeChoice.theme("swiss").style.radius(.card), 0)
        XCTAssertEqual(ThemeChoice.theme("swiss").style.radius(.fixed(20)), 20)
    }

    /// The colour of the first versions, kept under the same key, is no
    /// theme's name: the default theme shows.
    func testThemeMigration() {
        let d = freshDefaults()
        d.set("midnight", forKey: ThemeChoice.key)
        XCTAssertEqual(ThemeChoice.theme(d.string(forKey: ThemeChoice.key) ?? "").name, Tokens.themes[0].name)
        XCTAssertNil(d.string(forKey: Appearance.key))
    }

    /// A fresh defaults domain per test, removed after it.
    private func freshDefaults() -> UserDefaults {
        let name = "cbb-tests-\(UUID().uuidString)"
        addTeardownBlock { UserDefaults().removePersistentDomain(forName: name) }
        return UserDefaults(suiteName: name)!
    }

    /// The phone's own key is made once, at the first launch without a
    /// group.
    func testWelcomeOnce() {
        let defaults = freshDefaults()
        let g = FakeGroup()
        AppModel(group: g, defaults: defaults).prepare()
        XCTAssertEqual(g.prepared, 1)
        AppModel(group: g, defaults: defaults).prepare()
        XCTAssertEqual(g.prepared, 1, "the key is made only at the first launch")
    }

    func testNoWelcomeWithAGroup() {
        let g = FakeGroup()
        g.hasGroup = true
        AppModel(group: g, defaults: freshDefaults()).prepare()
        XCTAssertEqual(g.prepared, 0)
    }

    /// Joining from Start keeps the key the first launch made; it is not made again.
    func testJoiningEndsTheWelcome() {
        let defaults = freshDefaults()
        let g = FakeGroup()
        let m = AppModel(group: g, defaults: defaults)
        m.prepare()
        m.startJoining()
        XCTAssertEqual(m.phase, .joining)
        AppModel(group: g, defaults: defaults).prepare()
        XCTAssertEqual(g.prepared, 1)
    }

    /// Start's language menu offers the system's language first and every translation.
    func testLanguageOfferedOnStart() {
        XCTAssertEqual(LanguageChoice.allCases.first, .system)
        XCTAssertEqual(Set(LanguageChoice.translations), Set(LanguageChoice.allCases.filter { $0 != .system }))
        XCTAssertTrue(LanguageChoice.translations.contains(.en))
        XCTAssertTrue(LanguageChoice.translations.contains(.ru))
    }

    func testLanguageChoice() {
        let defaults = freshDefaults()
        XCTAssertEqual(LanguageChoice.current(defaults), .system)
        defaults.set("ru", forKey: LanguageChoice.key)
        XCTAssertEqual(LanguageChoice.current(defaults), .ru)
        defaults.set("xx", forKey: LanguageChoice.key)
        XCTAssertEqual(LanguageChoice.current(defaults), .system)
        XCTAssertNil(LanguageChoice.system.locale)
        XCTAssertEqual(LanguageChoice.ru.locale?.identifier, "ru")
        XCTAssertEqual(String(localized: "Theme", bundle: LanguageChoice.ru.bundle), "\u{0422}\u{0435}\u{043C}\u{0430}")
        XCTAssertEqual(String(localized: "Theme", bundle: LanguageChoice.en.bundle), "Theme")
    }

    /// The group's events between two looks at its devices.
    func testGroupEvents() {
        typealias S = GroupEvent.Seen
        let old = ["a": S(name: "deck"), "b": S(name: "mac"), "c": S(name: "pi", admin: true), "d": S(name: "phone2", admin: true)]
        let new = ["a": S(name: "deck", admin: true), "b": S(name: "mac", frozen: true), "d": S(name: "phone2", admin: true, root: true), "e": S(name: "zero")]
        XCTAssertEqual(GroupEvent.between(old, new), [.madeAdmin("deck"), .frozen("mac"), .takenOver("phone2"), .added("zero"), .removed("pi")])
        XCTAssertEqual(GroupEvent.between(new, new), [])
        XCTAssertEqual(GroupEvent.between(["b": S(name: "mac", frozen: true)], ["b": S(name: "mac")]), [.unfrozen("mac")])
        // This phone is never news to itself.
        let me = AppModel.Computer(id: "me", name: "iphone", online: true, isSelf: true)
        XCTAssertEqual(GroupEvent.seen([me, AppModel.Computer(id: "a", name: "deck", online: false)]), ["a": S(name: "deck")])
    }

    /// What the watch hears survives the trip.
    func testWatchState() {
        var s = WatchState()
        s.hasGroup = true
        s.devices = [.init(id: "a", name: "deck", symbol: "gamecontroller", online: true)]
        s.away = .connected
        s.sync = false
        s.group = "tag"
        s.dark = false
        s.why = [WhyReason(code: "muted", level: "warn", untilMS: 1, device: "mac", devices: ["pi"], value: "2", detail: "x")]
        XCTAssertEqual(WatchState(s.data), s)
        XCTAssertNil(WatchState([:]))
    }

    /// The watch is online to itself whatever the iPhone last said, and the
    /// iPhone while the two reach each other; the others are as it said.
    func testWatchMarksOnline() {
        var s = WatchState()
        s.devices = [
            .init(id: "phone", name: "iphone", symbol: "iphone", online: true, phone: true),
            .init(id: "watch", name: "watch", symbol: "applewatch", online: false),
            .init(id: "mac", name: "mac", symbol: "laptopcomputer", online: true),
            .init(id: "pi", name: "pi", symbol: "cpu", online: false),
        ]
        s.mark(own: "watch", reachable: false)
        XCTAssertEqual(s.devices.map(\.online), [false, true, true, false])
        s.mark(own: "watch", reachable: true)
        XCTAssertEqual(s.devices.map(\.online), [true, true, true, false])
        s.mark(own: nil, reachable: true)
        XCTAssertEqual(s.devices.map(\.online), [true, true, true, false])
    }

    /// The watch shows the symbol of the iPhone's Home (HM22).
    func testWatchConnection() {
        var s = WatchState()
        (s.sync, s.away) = (true, .connected)
        XCTAssertEqual(s.connection, .good)
        s.away = .off
        XCTAssertEqual(s.connection, .local)
        s.why = [WhyReason(code: "muted", level: "warn")]
        XCTAssertEqual(s.connection, .trouble)
        s.sync = false
        XCTAssertEqual(s.connection, .off)
    }

    /// The watch lists the devices in no collection first, then each
    /// collection in the phone's order.
    func testWatchSections() {
        func d(_ id: String, _ c: String? = nil) -> WatchState.Device {
            .init(id: id, name: id, symbol: "desktopcomputer", online: true, collection: c)
        }
        var s = WatchState()
        s.devices = [d("a"), d("b", "Office"), d("c", "Office"), d("e"), d("f", "Home")]
        XCTAssertEqual(s.sections.map(\.name), [nil, "Office", "Home"])
        XCTAssertEqual(s.sections.map { $0.devices.map(\.id) }, [["a", "e"], ["b", "c"], ["f"]])
        XCTAssertEqual(WatchState(s.data), s)
    }

    /// A phone stays upright, a foldable's inner screen turns but not upside
    /// down, an iPad turns every way, split view and Stage Manager included.
    func testOrientations() {
        XCTAssertEqual(AppDelegate.mask(idiom: .phone, regular: false), .portrait)
        XCTAssertEqual(AppDelegate.mask(idiom: .phone, regular: true), .allButUpsideDown)
        XCTAssertEqual(AppDelegate.mask(idiom: .pad, regular: false), .all)
        XCTAssertEqual(AppDelegate.mask(idiom: .pad, regular: true), .all)
    }
}
