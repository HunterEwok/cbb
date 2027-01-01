// SPDX-License-Identifier: AGPL-3.0-only

@testable import CBB
import AppIntents
import CBBAPI
import CBBKit
import CBBScreens
import LocalAuthentication
import SwiftUI
import XCTest

@MainActor
final class AppModelTests: XCTestCase {
    /// The code of a group's main device.
    let qr = "cbb://pair?" + String(repeating: "aB3_", count: 30)

    /// Joins by qr; the fake group lets the phone in.
    private func joined(_ m: AppModel) async {
        let it = Joins(screen: Screens.JN.name, code: qr)
        m.joins = it
        let opened = await m.openJoining(it)
        XCTAssertTrue(opened)
        await until("the group") { m.phase == .home }
    }

    private func until(_ what: String, _ f: () -> Bool) async {
        for _ in 0 ..< 500 where !f() { try? await Task.sleep(for: .milliseconds(10)) }
        XCTAssertTrue(f(), what)
    }

    /// What keeps the phone out is told once the joining ends, and the
    /// person may try again until they leave the screen.
    func testAJoinThatFails() async {
        let g = FakeGroup()
        g.joinFails = "join/refused"
        let m = AppModel(group: g)
        let name = Screens.JN.name
        m.joins = Joins(screen: name, code: qr)
        _ = await m.openJoining(Joins(screen: name, code: qr))
        await until("the end") { m.screens.screens[name]?.joining.step == .over }
        XCTAssertEqual(m.screens.screens[name].flatMap(m.problem(of:)),
                       AppModel.describe(Engine.Failure(code: "join/refused", kind: .failed, message: "no"), log: false))
        XCTAssertFalse(g.hasGroup)
        g.joinFails = nil
        await m.screens.press(Screens.JN.again, on: name)
        await until("the code") { m.screens.screens[name]?.joining.step == .show }
        await m.giveCode(of: Joins(screen: name, code: qr))
        await until("the group") { m.phase == .home }
        XCTAssertEqual(g.codes, ["", qr, "", qr])
        XCTAssertNil(m.joins)
    }

    /// A phone without a group that adds a device makes the group first, and
    /// is Home once the person left the screen.
    func testAddingMakesTheGroup() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let it = Joins(screen: Screens.AD.name)
        m.joins = it
        let opens = Task { await m.openJoining(it) }
        await until("the recovery key") { m.newSheet != nil }
        _ = await m.sheetKept(true)
        let opened = await opens.value
        XCTAssertTrue(opened)
        XCTAssertTrue(g.hasGroup)
        await until("the code") { m.screens.screens[it.screen]?.joining.step == .show }
        XCTAssertEqual(m.phase, .start, "the screen is open yet")
        m.joiningLeft(it.screen)
        await until("Home") { m.phase == .home }

        // Without the group there is no screen.
        let none = FakeGroup()
        none.makingFails = LiveGroup.Failure.unreachable
        let other = AppModel(group: none)
        let began = await other.openJoining(it)
        XCTAssertFalse(began)
        XCTAssertNotNil(other.message)
    }

    /// The camera reads the same code many times a second: it counts once, and
    /// again only when it was away.
    func testACodeInSightCountsOnce() {
        var seen = SeenCode()
        let start = Date(timeIntervalSince1970: 1000)
        XCTAssertTrue(seen.takes("a", at: start))
        for i in 1 ... 50 { XCTAssertFalse(seen.takes(" a\n", at: start + Double(i) / 10)) }
        XCTAssertTrue(seen.takes("b", at: start + 5.1))
        XCTAssertFalse(seen.takes("b", at: start + 7))
        XCTAssertTrue(seen.takes("b", at: start + 9.1))
        // The camera was closed meanwhile; the code is before it yet.
        seen.again(at: start + 60)
        XCTAssertFalse(seen.takes("b", at: start + 60.1))
    }

    /// The digits of a new device show as two groups of four, to be read aloud.
    func testDigitsInTwoGroups() {
        XCTAssertEqual(JoiningView.grouped("12345678"), "1234 5678")
        XCTAssertEqual(JoiningView.grouped(""), "")
    }

    /// An invitation goes out as a file and comes back as it was.
    func testInvitationFile() throws {
        let text = "cbb://join#aB3_"
        let url = try XCTUnwrap(InvitationFile.write(text))
        XCTAssertEqual(url.pathExtension, "cbbinvite")
        XCTAssertEqual(try InvitationFile.read(url), text)
        InvitationFile.remove()
        XCTAssertFalse(FileManager.default.fileExists(atPath: url.path))
        XCTAssertThrowsError(try InvitationFile.read(url)) { XCTAssertEqual(($0 as? ApiFailure)?.code, "join/file") }
        let other = FileManager.default.temporaryDirectory.appendingPathComponent("other.cbbinvite")
        defer { try? FileManager.default.removeItem(at: other) }
        for bad in [Data(repeating: 0xff, count: 100), Data(repeating: 0x61, count: 2_000_000)] {
            try bad.write(to: other)
            XCTAssertThrowsError(try InvitationFile.read(other)) { XCTAssertEqual(($0 as? ApiFailure)?.code, "join/not_invite") }
        }
    }

    /// Every error of a device that joins has the app's own words.
    func testJoiningErrors() {
        let text = { AppModel.describe(Engine.Failure(code: $0, kind: .failed, message: "no"), details: false, log: false) }
        for code in ["not_code", "newer", "digits", "own_code", "group_code", "digits_wrong", "digits_late", "digits_tried", "wrong_digits",
                     "refused", "lost", "late", "tried", "not_saved", "unfinished", "no_network", "main_away", "main_late", "file", "not_invite",
                     "interrupted", "carrying", "request_over", "watch", "watch_main"] {
            XCTAssertNotEqual(text("join/" + code), text("join/other"), code)
        }
    }

    /// A watch's code as its engine gives it, without what a copied text
    /// has around it, and the eight digits that name it; another device's
    /// code is no watch's.
    func testWatchJoinCode() {
        let code = WatchState.JoinCode("cbb://watch?aB3_")
        XCTAssertEqual(WatchState.JoinCode(" cbb://watch?aB3_\n"), code)
        XCTAssertEqual(code?.digits, "49082273")
        XCTAssertNotEqual(WatchState.JoinCode("cbb://watch?aB3-")?.digits, code?.digits)
        // Typed as the watch shows them, or with the digits of another script.
        for typed in ["49082273", "4908 2273", "٤٩٠٨ ٢٢٧٣", "۴۹۰۸-۲۲۷۳", "४९०८२२७३"] {
            XCTAssertEqual(code?.isNamed(by: typed), true, typed)
        }
        for typed in ["", "49082274", "4908", "cbb://watch?aB3_"] { XCTAssertEqual(code?.isNamed(by: typed), false, typed) }
        for text in ["", "cbb://watch?", "cbb://joiner?aB3_", "cbb://watch/aB3_", "12345678"] {
            XCTAssertNil(WatchState.JoinCode(text), text)
        }
    }

    /// Links the system opens: the code of a main device and an invitation
    /// join a phone in no group, and the code of a new device adds it.
    func testLinksOpen() {
        let g = FakeGroup()
        let m = AppModel(group: g, defaults: freshDefaults())
        let code = "cbb://joiner?aB3_", watch = "cbb://watch?aB3_", invitation = "cbb://join#aB3_"
        for (link, screen) in [(qr, Screens.JN.name), (code, Screens.AD.name), (watch, Screens.AD.name), (invitation, Screens.JI.name)] {
            m.open(URL(string: link)!)
            XCTAssertEqual(m.linked, Joins(screen: screen, code: link))
            m.linked = nil
        }
        m.open(URL(string: "cbb://other?x")!)
        XCTAssertNil(m.linked)
        XCTAssertNil(m.message)
        // In a group an admin adds a device, whose code goes to the main one.
        g.hasGroup = true
        let home = AppModel(group: g, defaults: freshDefaults())
        home.open(URL(string: code)!)
        XCTAssertEqual(home.linked?.screen, Screens.AD.name)
        for (link, admin) in [(qr, true), (invitation, true), (code, false)] {
            (home.linked, home.message, g.isAdmin) = (nil, nil, admin)
            home.open(URL(string: link)!)
            XCTAssertNil(home.linked, link)
            XCTAssertNotNil(home.message, link)
        }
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

    /// A notice names its device as the shared logic does, and the one whose
    /// command this device refused by its name, or else by its ID.
    func testNoticeNamesTheDevice() {
        var row = Cbb_Api_V1_NoticesScreen.Row()
        row.device = "steamdeck"
        (row.notice.id, row.notice.kind, row.notice.args) = ("s", "action_refused", ["device": "deck", "code": "command/locked"])
        XCTAssertEqual(noticeText(row, names: [:], .app), commandText("locked", on: "steamdeck", .app))
        XCTAssertTrue(noticeText(row, names: [:], .app).contains("steamdeck"))
        (row.notice.kind, row.notice.args) = ("refused", ["by": "deck", "why": "paste_off"])
        XCTAssertTrue(noticeText(row, names: ["deck": "steamdeck"], .app).hasPrefix("steamdeck "))
        XCTAssertTrue(noticeText(row, names: [:], .app).hasPrefix("deck "))
    }

    /// After a move: whether the recovery key that was used is needed, and
    /// where it is.
    func testNoticesOfTheUsedRecoveryKey() {
        func text(_ kind: String, _ args: [String: String] = [:]) -> String {
            var row = Cbb_Api_V1_NoticesScreen.Row()
            (row.notice.id, row.notice.kind, row.notice.args) = ("k", kind, args)
            let text = noticeText(row, names: [:], .app)
            XCTAssertNotEqual(text, kind, "it has no words")
            return text
        }
        XCTAssertFalse(text("last_recovery_key").isEmpty)
        let sheet = text("former_recovery_key", ["name": "Studio"])
        XCTAssertTrue(sheet.contains("Studio"), sheet)
        let card = text("former_recovery_key", ["name": "Studio", "yubikey": "1234567", "slot": "95"])
        XCTAssertTrue(card.contains("Studio") && card.contains("1234567"), card)
        XCTAssertNotEqual(sheet, card)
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

    /// A group that admits and syncs as told.
    @MainActor
    final class FakeGroup: GroupController {
        lazy var logic: ScreenLogic = {
            let library = ScreenLogic.library()
            let logic = ScreenLogic(log: { _ in }, take: { [weak self] input in
                guard let defect = self?.defect else { return library(input) }
                var output = Cbb_Api_V1_ScreenOutput()
                output.bug = defect.error
                return output
            }, send: { [weak self] op in try await self?.engine(op) })
            // The screens wait for the first state.
            var e = ApiEvent()
            e.stateChanged.revision = 1
            e.stateChanged.group.role = .root
            logic.event(e)
            return logic
        }()
        /// Why the person's face, finger or code does not confirm a button.
        var declined: Error?
        func confirming(_ button: String, _ work: () async -> Void) async throws {
            if let declined { throw declined }
            await work()
        }
        /// What the screens' logic runs into at every input.
        var defect: Engine.Failure?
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
        /// The codes the phone joined by, empty for its own, and the error
        /// that keeps it out; without one a code lets it in at once, as a
        /// member. Its own code only shows.
        var codes: [String] = []
        var joinFails: String?
        private var process = Cbb_Api_V1_ProcessState()
        private var makes = false
        private func engine(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? {
            switch op {
            case let .processOpen(o) where o.kind == .createGroup(.init()):
                if let makingFails { throw makingFails }
                process = .init()
                (process.process, process.version, makes) = ("made", 1, true)
                process.showRecovery.qr = "CBBR"
                process.showRecovery.text = ["ABCD"]
                var r = Cbb_Api_V1_ProcessOpenResult()
                (r.process, r.state) = (process.process, process)
                return .processOpen(r)
            case let .processAnswer(a) where makes:
                if let makingFails { throw makingFails }
                (makes, isRoot) = (false, true)
                kept.append(a.saved ? "saved" : a.skip ? "skip" : "card")
                return .done(.init())
            case let .groupLeave(l):
                leaves.append(l)
                guard hasGroup else { throw Engine.Failure(code: "group/none", kind: .refused, message: "This device is in no group.") }
                var r = Cbb_Api_V1_GroupLeaveResult()
                if isRoot, !computers.isEmpty, !closed, !l.withoutClosing {
                    guard l.close else {
                        throw Engine.Failure(code: "group/root_leaves", kind: .refused, message: "", details: computers.map(\.name).joined(separator: "\n"))
                    }
                    if let e = unclosed { throw e }
                    (closed, r.closed) = (true, true)
                    tiles = .init(warnings: [WhyReason(code: "group_closed", level: "stop")])
                }
                return .groupLeave(r)
            case let .processOpen(o):
                let code = o.join.qr
                codes.append(code)
                process = .init()
                (process.process, process.version) = ("p\(codes.count)", 1)
                if code.isEmpty {
                    (process.showCode.qr, process.showCode.digits) = ("cbb://joiner?own", "12345678")
                } else if let joinFails {
                    process.failed.error = Engine.Failure(code: joinFails, kind: .failed, message: "no").error
                } else {
                    process.done.device.name = "pi"
                }
                var r = Cbb_Api_V1_ProcessOpenResult()
                (r.process, r.state) = (process.process, process)
                return .processOpen(r)
            case .processNext: return .processState(process)
            case .processClose, .processAnswer: return .done(.init())
            case .devicesDisplayName, .commandSend, .membersRemove, .clipSync, .awaySet, .groupDismiss:
                asked.append(op)
                if let refuses { throw Engine.Failure(code: refuses, kind: .refused, message: "no") }
                return .done(.init())
            default: throw Refused()
            }
        }
        func joinedHere() {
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
        func awayStatus() async -> (on: Bool, status: ServerLink.Status, error: Error?)? {
            internet.map { ($0, $0 ? .connected : .off, nil) }
        }
        func setInternet(_ on: Bool) async throws { internet = on }
        var syncOff: AppModel.Hold?
        func setSync(_ on: Bool, forMS: Int64) throws {
            syncOff = on ? nil : AppModel.Hold(ms: forMS > 0 ? Int64(Date().timeIntervalSince1970 * 1000) + forMS : 0)
        }
        /// What the screens of a device and of Home asked for, and why the
        /// device did not do it.
        var asked: [ApiRequest.OneOf_Op] = []
        var refuses: String?
        var over: String?
        var isRoot = false
        /// What the person did with the recovery key of a group being made,
        /// and why making it fails.
        var kept: [String] = []
        var makingFails: Error?
        /// The group is closed and this phone still in it.
        var closed = false
        /// What the next close fails with.
        var unclosed: Error?
        /// How the phone was asked to leave.
        var leaves: [Cbb_Api_V1_GroupLeave] = []
        func left() { (hasGroup, computers, isAdmin, closed) = (false, [], true, false) }

        var notices: [Cbb_Api_V1_Notice] = []

        /// The screens hear how the group stands, as the engine says it.
        func tell() {
            var e = ApiEvent()
            e.stateChanged.revision = 2
            if hasGroup { e.stateChanged.group.role = isRoot ? .root : .member }
            e.stateChanged.devices = computers.map { c in
                var d = Cbb_Api_V1_Device()
                (d.id, d.name, d.online) = (Data(hex: c.id) ?? Data(c.id.utf8), c.name, c.online)
                return d
            }
            e.stateChanged.can.devices = computers.map { c in
                var can = Cbb_Api_V1_DeviceCan()
                can.device = Data(hex: c.id) ?? Data(c.id.utf8)
                can.actions = c.may.map { a in
                    var allowed = Cbb_Api_V1_Allowed()
                    (allowed.action, allowed.allowed) = (a, true)
                    return allowed
                }
                return can
            }
            e.stateChanged.notices = notices
            if closed {
                var why = Cbb_Api_V1_Why()
                why.code = "group_closed"
                e.stateChanged.why = [why]
            }
            logic.event(e)
        }
    }

    /// Home refreshes every two seconds; a refresh that finds the group as
    /// it was tells the views nothing, so the screen is not drawn again,
    /// and one that finds a change tells them.
    func testRefreshWithoutChangeChangesNothing() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        await joined(m)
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
            await until("the recovery key") { m.newSheet != nil }
            XCTAssertEqual(m.phase, .start)
            g.makingFails = Engine.Failure(code: "records/files", kind: .failed, message: "no room")
            _ = await m.sheetKept(keep)
            XCTAssertNotNil(m.newSheet)
            XCTAssertNotNil(m.screens.screens[Screens.CR.name].flatMap(m.problem(of:)))
            XCTAssertFalse(g.hasGroup)
            g.makingFails = nil
            _ = await m.sheetKept(keep)
            await making.value
            XCTAssertNil(m.newSheet)
            XCTAssertFalse(m.creates)
            XCTAssertNil(m.message)
            XCTAssertEqual(g.kept, [keep ? "saved" : "skip"])
            XCTAssertEqual(m.phase, .home)
            XCTAssertTrue(m.isRoot)
            XCTAssertTrue(m.highlightAdd)
        }
    }

    /// A YubiKey that takes the recovery key makes the group; the sheet stays to
    /// be printed too, until the person is done with it.
    func testTheKeyOnAYubiKeyMakesTheGroup() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        let making = Task { await m.createGroup() }
        await until("the recovery key") { m.newSheet != nil }
        let sealed = await m.sealNewKey(pin: "123456")
        XCTAssertTrue(sealed)
        XCTAssertTrue(g.hasGroup)
        XCTAssertNotNil(m.newSheet)
        XCTAssertEqual(m.phase, .start)
        let gone = await m.sheetKept(true)
        XCTAssertTrue(gone)
        await making.value
        XCTAssertEqual(g.kept, ["card"])
        XCTAssertEqual(m.phase, .home)
    }

    /// The engine that made the group started again while the key showed: the
    /// key is no group's, so it goes, and Start says so.
    func testCreationThatIsGoneTakesTheSheetAway() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        g.tell()
        let making = Task { await m.createGroup() }
        await until("the recovery key") { m.newSheet != nil }
        g.makingFails = Engine.Failure(code: "process/unknown", kind: .refused, message: "no such process")
        _ = await m.sheetKept(true)
        await making.value
        XCTAssertNil(m.newSheet)
        XCTAssertFalse(g.hasGroup)
        XCTAssertEqual(m.phase, .start)
        let said = String(localized: "This was interrupted, and no group was made. Destroy the recovery key, and begin again.", bundle: .app)
        XCTAssertTrue(m.message?.hasPrefix(said) ?? false, m.message ?? "")
    }

    /// A defect of the screens' logic takes its screen away, and the person reads
    /// so: with the cause where the details are on, without it where they are
    /// off.
    func testADefectOfTheScreensIsSaid() async {
        let details = UserDefaults.standard.object(forKey: "ShowErrorDetails")
        defer { UserDefaults.standard.set(details, forKey: "ShowErrorDetails") }
        let said = String(localized: "Something in CBB broke, and the screen closed. Open it again.", bundle: .app)
        for shows in [true, false] {
            UserDefaults.standard.set(shows, forKey: "ShowErrorDetails")
            let g = FakeGroup()
            let m = AppModel(group: g)
            let making = Task { await m.createGroup() }
            await until("the recovery key") { m.newSheet != nil }
            g.defect = Engine.Failure(code: "screens/panic", message: "closed", details: "the line of the defect")
            _ = await m.sheetKept(true)
            await making.value
            XCTAssertNil(m.newSheet)
            XCTAssertFalse(m.creates)
            XCTAssertFalse(m.busy)
            XCTAssertEqual(m.phase, .start)
            XCTAssertEqual(m.screens.defects > 0, true)
            XCTAssertTrue(m.message?.hasPrefix(said) ?? false, m.message ?? "")
            XCTAssertEqual(m.message?.contains("screens/panic"), shows, m.message ?? "")
            XCTAssertEqual(m.message?.contains("the line of the defect"), shows, m.message ?? "")
        }
    }

    /// A person who does not confirm is back on Start and reads that nothing
    /// changed, whoever noticed it: iOS or the engine.
    func testNotConfirmingMakesNoGroup() async {
        for byEngine in [false, true] {
            let g = FakeGroup()
            if byEngine {
                g.makingFails = Engine.Failure(code: "owner/declined", kind: .refused, message: "no")
            } else {
                g.declined = LAError(.userCancel)
            }
            let m = AppModel(group: g)
            await m.createGroup()
            XCTAssertNil(m.newSheet)
            XCTAssertFalse(m.creates)
            XCTAssertFalse(m.busy)
            XCTAssertEqual(m.phase, .start)
            let said = String(localized: "You did not confirm it, so nothing changed.", bundle: .app)
            XCTAssertTrue(m.message?.hasPrefix(said) ?? false, m.message ?? "")
        }
    }

    /// Opens LV on what the engine said of the group, and gives its step.
    private func asks(_ g: FakeGroup, _ m: AppModel) async -> Cbb_Api_V1_LeaveScreen? {
        await m.refresh()
        g.tell()
        await m.screens.open(Screens.LV.name)
        return m.screens.screens[Screens.LV.name]?.leave
    }

    private func leave(_ m: AppModel) -> SharedScreen { m.screens.screens[Screens.LV.name] ?? SharedScreen() }

    /// A phone that leaves is back on Start with a new key; a phone in no group
    /// has nothing to leave.
    func testLeave() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        await joined(m)
        let prepared = g.prepared
        let asked = await asks(g, m)
        XCTAssertEqual(asked?.step, .leave)
        XCTAssertEqual(m.phase, .home, "only the question is there")
        await m.leave(Screens.LV.leave)
        XCTAssertEqual(m.phase, .start)
        XCTAssertNil(m.over)
        XCTAssertNil(m.covering)
        XCTAssertEqual(g.prepared, prepared + 1)
        XCTAssertNil(m.message)
        _ = await asks(g, m)
        await m.leave(Screens.LV.leave)
        XCTAssertEqual(leave(m).problem.code, "group/none")
        XCTAssertEqual(g.prepared, prepared + 1)
    }

    /// Once the engine erased a group that is over, the phone is back on
    /// Start, which says why, also after a restart and until the next group.
    func testAGroupThatIsOver() async {
        for why in ["removed", "group_closed"] {
            let g = FakeGroup()
            let m = AppModel(group: g)
            await joined(m)
            XCTAssertNil(m.over)
            (g.hasGroup, g.computers, g.over) = (false, [], why)
            await m.refresh()
            XCTAssertEqual(m.phase, .start)
            XCTAssertEqual(m.over, why)
            let next = AppModel(group: g)
            XCTAssertEqual(next.phase, .start)
            XCTAssertEqual(next.over, why)
            g.over = nil
            await joined(next)
            XCTAssertNil(next.over)
            XCTAssertEqual(next.phase, .home)
        }
    }

    /// The main device of a group with other devices closes it after the
    /// person saw them, and stays in it; what goes wrong leaves everything as
    /// it was, to be tried again. It leaves the closed group as any device.
    func testRootClosesTheGroupThenLeaves() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        await joined(m)
        g.isRoot = true
        g.computers = [.init(id: "a", name: "pi", online: true), .init(id: "b", name: "tv", online: false)]
        await m.refresh()
        let asked = await asks(g, m)
        XCTAssertEqual(asked?.step, .close)
        XCTAssertEqual(asked?.others, ["pi", "tv"])
        let unfinished = Engine.Failure(code: "group/unfinished", kind: .unavailable, message: "")
        g.unclosed = unfinished
        await m.leave(Screens.LV.close)
        XCTAssertEqual(m.problem(of: leave(m)), AppModel.describe(unfinished, log: false))
        XCTAssertEqual(AppModel.describe(unfinished, details: false, log: false),
                       String(localized: "The change is not saved yet. CBB will finish it by itself.", bundle: .app))
        XCTAssertNil(m.covering)
        g.unclosed = nil
        XCTAssertTrue(m.closes)
        await m.leave(Screens.LV.close)
        XCTAssertEqual(m.phase, .home)
        XCTAssertTrue(m.groupClosed)
        XCTAssertFalse(m.closes, "it only leaves from now on")
        XCTAssertEqual(m.message, String(localized: "The group is closed. Keep this device on until the others have all been on, then leave the group.", bundle: .app))
        let last = await asks(g, m)
        XCTAssertEqual(last?.step, .leave)
        XCTAssertEqual(last?.closed, true)
        await m.leave(Screens.LV.leave)
        XCTAssertEqual(m.phase, .start)
        XCTAssertNil(m.message)
    }

    /// A device that joined since the last state: the engine names the others,
    /// and the next question is about them.
    func testAMainDeviceWithANewDeviceIsAskedAgain() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        await joined(m)
        (g.isRoot, g.computers) = (true, [])
        let asked = await asks(g, m)
        XCTAssertEqual(asked?.step, .leave)
        g.computers = [.init(id: "a", name: "pi", online: true)]
        await m.leave(Screens.LV.leave)
        XCTAssertEqual(leave(m).leave.step, .close)
        XCTAssertEqual(leave(m).leave.others, ["pi"])
        XCTAssertEqual(m.phase, .home)
    }

    /// The main device whose key for closing is gone is asked once more, and
    /// leaves the group to the others only after that; another failure to
    /// close asks nothing.
    func testRootWithoutItsKeyLeavesTheGroupToTheOthers() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        await joined(m)
        g.isRoot = true
        g.computers = [.init(id: "a", name: "pi", online: true)]
        await m.refresh()
        _ = await asks(g, m)
        g.unclosed = Engine.Failure(code: "records/key", kind: .unavailable, message: "")
        await m.leave(Screens.LV.close)
        XCTAssertEqual(leave(m).leave.step, .close, "the key may open later")
        g.unclosed = Engine.Failure(code: "records/key_lost", kind: .unavailable, message: "")
        await m.leave(Screens.LV.close)
        XCTAssertEqual(leave(m).leave.step, .behind)
        XCTAssertNil(m.problem(of: leave(m)))
        XCTAssertEqual(m.phase, .home)
        await m.leave(Screens.LV.leaveOpen)
        XCTAssertEqual(m.phase, .start)
        XCTAssertEqual(g.leaves.map(\.close), [true, true, false])
        XCTAssertEqual(g.leaves.map(\.withoutClosing), [false, false, true])
    }

    /// The card of a device (DC) asks the engine, once the person confirmed it,
    /// and says in the app's words why the device did not do it.
    func testTheCardOfADevice() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.computers = [.init(id: "0a", name: "pi", online: true, may: ["rename", "remove"])]
        let m = AppModel(group: g, defaults: freshDefaults())
        g.tell()
        var open = Cbb_Api_V1_ScreenOpen()
        (open.screen, open.device) = (Screens.DC.name, Data([10]))
        await m.screens.open(open)
        func card() -> SharedScreen { m.screens.screens[Screens.DC.name] ?? SharedScreen() }
        XCTAssertTrue(card().can(Screens.DC.rename))
        XCTAssertFalse(card().can(Screens.DC.makeAdmin))

        g.declined = CancellationError()
        await m.screens.press(Screens.DC.rename, on: Screens.DC.name, with: .name("living room"))
        XCTAssertEqual(g.asked, [])
        g.declined = nil
        await m.screens.press(Screens.DC.rename, on: Screens.DC.name, with: .name("living room"))
        var rename = Cbb_Api_V1_DevicesDisplayName()
        (rename.device, rename.name) = (Data([10]), "living room")
        XCTAssertEqual(g.asked, [.devicesDisplayName(rename)])
        XCTAssertNil(m.problem(of: card()))

        g.refuses = "command/locked"
        await m.screens.press(Screens.DC.remove, on: Screens.DC.name)
        let said = m.problem(of: card()) ?? ""
        XCTAssertTrue(said.hasPrefix(commandText("locked", on: "pi", .app)), said)
    }

    /// Home's screens are open while the phone is in a group, and the app keeps
    /// what the person said in them once.
    func testHomeKeepsWhatWasSaidOnce() async {
        let g = FakeGroup()
        g.hasGroup = true
        var notice = Cbb_Api_V1_Notice()
        (notice.id, notice.kind, notice.dismissable) = ("recovery_not_saved/01", "recovery_not_saved", true)
        g.notices = [notice]
        g.tell()
        let defaults = freshDefaults()
        let m = AppModel(group: g, defaults: defaults)
        await m.refresh()
        await until("Home's screens") { m.screens.screens[Screens.HM.name] != nil && m.screens.screens[Screens.NT.name] != nil }
        await m.screens.press(Screens.HM.internetOn, on: Screens.HM.name)
        XCTAssertEqual(m.screens.screens[Screens.HM.name]?.home.asks, true)
        XCTAssertEqual(g.asked, [])
        await m.screens.press(Screens.HM.agree, on: Screens.HM.name)
        var away = Cbb_Api_V1_AwaySet()
        (away.on, away.consent) = (true, true)
        XCTAssertEqual(g.asked, [.awaySet(away)])
        XCTAssertTrue(defaults.bool(forKey: ScreenStore.agreedKey))

        XCTAssertEqual(m.screens.screens[Screens.NT.name]?.notices.notices.count, 1)
        var of = Cbb_Api_V1_ScreenPress.OfNotice()
        of.id = notice.id
        await m.screens.press(Screens.NT.close, on: Screens.NT.name, with: .notice(of))
        XCTAssertEqual(m.screens.screens[Screens.NT.name]?.notices.notices.count, 0)
        XCTAssertEqual(defaults.string(forKey: ScreenStore.closedKey), notice.id)

        // Out of the group both close, and the app remembers.
        g.hasGroup = false
        await m.refresh()
        await until("no screens of Home") { m.screens.screens[Screens.HM.name] == nil && m.screens.screens[Screens.NT.name] == nil }
        XCTAssertTrue(defaults.bool(forKey: ScreenStore.agreedKey))
    }

    /// The house turns sync off for a time or until it is turned on again,
    /// and on, and the control in Control Center shows it; a mute that ended
    /// holds no more.
    func testPause() async {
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
        XCTAssertNil(AppModel.Hold(ms: 1_000))
        XCTAssertNil(AppModel.Hold(ms: nil))
        XCTAssertEqual(AppModel.Hold(ms: 0), AppModel.Hold(until: nil))
        XCTAssertEqual(AppModel.describe(LiveGroup.Failure.muted, details: false, log: false), String(localized: "This device is muted: its copies do not reach the group.", bundle: .app))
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

    func testJoinGoesHome() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        XCTAssertEqual(m.phase, .start)
        await joined(m)
        XCTAssertEqual(m.phase, .home)
        XCTAssertEqual(m.computers.map(\.name), ["pi"])
        XCTAssertNil(m.message)
        await m.sync()
        XCTAssertNotNil(m.message)
        XCTAssertEqual(m.devices.count, 2)
        g.computers = []
        await m.refresh()
        XCTAssertEqual(m.devices.map(\.id), ["me"])
        XCTAssertTrue(m.computers.isEmpty)
    }

    func testJoin() async {
        let g = FakeGroup()
        let m = AppModel(group: g)
        await joined(m)
        XCTAssertEqual(g.codes, ["", qr])
        XCTAssertEqual(m.phase, .home)
        XCTAssertNil(m.joins)
        XCTAssertFalse(m.isAdmin)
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
            "clip/over_limit": String(localized: "Not sent: this text is too large for the free server. More goes through a server of your own.", bundle: .app),
            "clip/no_files": String(localized: "Not sent: images and files do not go through the free server. They go inside one network or through a server of your own.", bundle: .app),
            "records/newer": String(localized: "A newer version of CBB saved this group. Update CBB on this device.", bundle: .app),
            "commands/not_done": String(localized: "The device is not connected. Try again when it shows as connected.", bundle: .app),
            "records/older": String(localized: "An earlier version of CBB made this group.", bundle: .app),
            "group/settings_full": String(localized: "The group has no room for another device.", bundle: .app),
            "rights/admins": String(localized: "The group has 16 admins, and it can have no more.", bundle: .app),
            "records/key_lost": String(localized: "This device's security chip does not have the key to its group.", bundle: .app),
            "records/damaged": String(localized: "The saved group of this device is damaged. Leave the group here, then join again.", bundle: .app),
            "bus/broken_record": String(localized: "The saved group of this device is damaged. Leave the group here, then join again.", bundle: .app),
            "records/full": String(localized: "This device's storage is full. Free up some space, then try again. If that does not help, restart this device.", bundle: .app),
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

    /// CBB off and on again leaves Internet where it was (HM5, HM7).
    func testSyncLeavesTheInternet() async {
        let g = FakeGroup()
        g.hasGroup = true
        g.internet = true
        let m = AppModel(group: g, defaults: freshDefaults())
        m.turnSync(false)
        XCTAssertEqual(g.internet, true)
        m.turnSync(true)
        XCTAssertEqual(g.internet, true)
        await m.setAway(false)
        XCTAssertEqual(g.internet, false)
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
        m.joins = Joins(screen: Screens.JN.name)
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
        let new = ["a": S(name: "deck", admin: true), "b": S(name: "mac"), "d": S(name: "phone2", admin: true, root: true), "e": S(name: "zero")]
        XCTAssertEqual(GroupEvent.between(old, new), [.madeAdmin("deck"), .takenOver("phone2"), .added("zero"), .removed("pi")])
        XCTAssertEqual(GroupEvent.between(new, new), [])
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
