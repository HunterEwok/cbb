// SPDX-License-Identifier: AGPL-3.0-only

import AppKit
import CBBAPI
import CBBModel
import CBBScreens
import os
import SwiftUI
import UserNotifications

private let log = MacModel.log

/// What the app knows of the service on this Mac: the app's state the
/// engine in the service (ServiceEngine) keeps, with each new revision as
/// the service sends it (docs/api.md, "The app's state"). The clipboard
/// itself syncs without the app, through the pasteboard agent.
@MainActor
final class MacModel: ObservableObject {
    @Published private(set) var status: Status?
    @Published private(set) var devices: [Device] = []
    /// Whether a device's card waits: an action waits for it, as the app's
    /// state says.
    func isWaiting(_ d: Device) -> Bool { waiting.contains(d.id) }
    /// The devices and collections, this Mac among them, in the user's
    /// order as the service keeps it (docs/apps.md, "What the member
    /// shows"), and whether the user changed it.
    @Published private(set) var arranged: [Arranged] = []
    @Published private(set) var customOrder = false
    /// Why the service cannot be reached; nil while it answers.
    @Published private(set) var problem: String?
    /// The outcome of the last action, for a line under it.
    @Published var message: String?
    /// The devices an action waits for, as the app's state says: their card
    /// says "Waiting for … to confirm" and sends nothing again meanwhile
    /// (docs/apps.md, "Waiting for a device"); the service refuses a second
    /// action too.
    @Published private(set) var waiting: Set<String> = []
    /// The action that waits for each device, by hex ID: its intent, and
    /// whether it may be cancelled or its cancel runs (DC15, DC20).
    struct Waiting: Equatable {
        let id: String
        let canCancel: Bool
        let cancelling: Bool
    }
    @Published private(set) var waitingFor: [String: Waiting] = [:]
    @Published private(set) var busy = false
    /// The screen of a device that joins that is open, a sheet on the window
    /// (docs/scenario.md, AD, IN, JN and JI).
    @Published var joins: Joins? {
        didSet { if joins?.screen == Screens.AD.name || joins?.screen == Screens.IN.name { highlightAdd = false } }
    }
    /// The one that a link opens; out of a group its notice shows first.
    @Published var linked: Joins?
    /// The window asks before Internet turns on; the menu bar's item sets it
    /// and opens the window.
    @Published var askingAway = false
    /// The person said yes to Internet once on this Mac (HM8): later it
    /// turns on without the question.
    @AppStorage("InternetConsented") var internetConsented = false
    /// Settings, a sheet on the window, which the menu bar item opens too.
    @Published var settingsShown = false
    /// The group was just made here: "+" is highlighted until its first
    /// press or until the app closes, and never again (CR6).
    @Published var highlightAdd = false
    /// A click on a refusal's notification asks for the window, which the
    /// menu bar item opens.
    @Published var windowAsked = false

    nonisolated static let log = Logger(subsystem: "tools.cbb.mac", category: "app")
    /// Edit, Find (Command-F) asks the window to put the cursor in its
    /// search; the window sets it back.
    @Published var findAsked = false
    /// The bug report the window asks about (BugSheet), in release mode.
    @Published private(set) var bug: BugOffer?
    private var askingBug = false
    /// The screen CR is open: the window shows CreateSheet.
    @Published private(set) var creates = false
    /// The recovery key of the group being made, shown once until the user
    /// says it is kept.
    @Published private(set) var newSheet: NewSheet?
    /// Whether macOS lets the app press keys for remote paste.
    @Published private(set) var pasteAllowed = Injector.allowed

    private let defaults: UserDefaults
    private let engine = ServiceEngine()
    /// The shared logic of the screens (docs/screens.md), which talks to the
    /// service through this app, and its screens.
    private let logic: ScreenLogic
    let screens: ScreenStore
    private let pasteTarget = PasteTarget()
    private var started = false
    /// What engine.hello said last; the state's revisions come without it.
    private var hello: Cbb_Api_V1_EngineHelloResult?
    /// The revision of the app's state shown now.
    private var shown: (epoch: UInt64, revision: UInt64)?

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        let engine = engine
        logic = ScreenLogic(log: { Self.log.error("\($0, privacy: .public)") }, send: { op in
            // The service opens no file that a program names.
            if case let .clipSendMedia(files) = op { return try await FileSender().send(files) }
            do { return try await engine.call(op) } catch is ServiceEngine.Cancelled {
                throw ApiFailure(code: "owner/declined", kind: .refused, message: "You did not confirm it, so nothing changed.")
            }
        })
        screens = ScreenStore(logic)
        screens.changed = { [weak self] screen in
            if screen.joining.step == .done { Task { await self?.joiningDone(screen) } }
            if screen.name == Screens.CR.name { self?.changedCreate(screen) }
            if screen.name == Screens.LV.name { self?.changedLeave(screen) }
        }
        screens.broke = { [weak self] in self?.screensBroke($0) }
    }

    var inGroup: Bool { status?.group.isEmpty == false }
    var this: Device? { devices.first { $0.isSelf } }
    var others: [Device] { devices.filter { !$0.isSelf } }
    var isAdmin: Bool { this?.admin == true || this?.root == true }
    var isRoot: Bool { this?.root == true }
    var awayOn: Bool { status?.away != nil }

    /// The menu bar's image, a template from the asset catalog (drawn by
    /// tools/icon): the plain glyph without a group or with a problem, the
    /// group's mark in one, filled while another device is online.
    var trayImage: String {
        if problem != nil || !inGroup { return "Tray" }
        return others.contains { $0.online } ? "TrayOnline" : "TrayGroup"
    }

    func start() {
        guard !started else { return }
        started = true
        pasteTarget.start()
        Refusals.register()
        RefusalAnswers.shared.model = self
        UNUserNotificationCenter.current().delegate = RefusalAnswers.shared
        Task { await refresh() }
        // Each revision of the app's state comes as the service sends it;
        // nothing asks on a timer. A stream that begins again reads the
        // whole state, which may have changed meanwhile.
        // The main queue keeps their order, which tasks do not.
        let here = { (work: @escaping @MainActor () -> Void) in DispatchQueue.main.async { MainActor.assumeIsolated(work) } }
        engine.events(connected: { [weak self] in
            here {
                Task {
                    // The screens go on with the state of now.
                    await self?.refresh()
                    self?.logic.engineBack()
                    await self?.openFiles()
                }
            }
        }, lost: { [weak self] in
            here { self?.logic.engineGone() }
        }, take: { [weak self] e in
            here {
                switch e.event {
                case let .stateChanged(s)?: self?.take(s)
                case .process?, .clipFilesArrived?, .clipFilesMoving?: self?.logic.event(e)
                default: break
                }
            }
        })
        // Back from System Settings: show the leave to press keys at once.
        NotificationCenter.default.addObserver(forName: NSApplication.didBecomeActiveNotification, object: nil, queue: .main) { [weak self] _ in
            Task { @MainActor in self?.pasteAllowed = Injector.allowed }
        }
    }

    /// Reads engine.hello and the app's state now (state.get): at the
    /// start, when the event stream begins again, after an action.
    func refresh() async {
        pasteAllowed = Injector.allowed
        do {
            hello = try await engine.ask(.engineHello(.init()), "engine.hello") { if case let .engineHello(h) = $0 { h } else { nil } }
            let s = try await engine.ask(.stateGet(.init()), "state.get") { if case let .state(s) = $0 { s } else { nil } }
            shown = nil
            take(s)
            problem = nil
        } catch {
            problem = Self.describe(error)
        }
    }

    /// Shows a revision of the app's state; an older one than shown is
    /// dropped.
    private func take(_ s: Cbb_Api_V1_AppState) {
        if let at = shown, at.epoch == s.epoch, at.revision >= s.revision { return }
        guard let hello else { return }
        shown = (s.epoch, s.revision)
        var event = ApiEvent()
        event.stateChanged = s
        logic.event(event)
        var st = s.engine
        st.why = s.why
        st.standing = s.standing
        let inGroup = !st.group.isEmpty
        let list = inGroup ? s.devices : []
        let notices = inGroup ? s.notices : []
        show(status: Status(hello: hello, status: st, group: inGroup ? s.group : .init(), away: inGroup ? s.internet : .init(), notices: notices),
             devices: list, view: inGroup ? s.view : .init())
        waiting = Set(s.pending.map(\.device.hex))
        waitingFor = Dictionary(s.pending.map {
            ($0.device.hex, Waiting(id: $0.id, canCancel: $0.canCancel, cancelling: $0.stage == .cancelling))
        }, uniquingKeysWith: { a, _ in a })
        Refusals.notify(notices, names: Dictionary(list.map { ($0.id.hex, $0.displayName.isEmpty ? $0.name : $0.displayName) }, uniquingKeysWith: { a, _ in a }))
        if st.bug, bug == nil, !askingBug { Task { await askBug() } }
    }

    /// The service's bug report as the window shows it: the report as
    /// "Technical details" shows it, whether to offer "Always allow", and
    /// the version that fixes this break.
    struct BugOffer: Identifiable, Equatable {
        var report: String
        var offerAlways: Bool
        var fixedIn: String
        var id: String { report }
    }

    /// Reads the bug report of the service's panic before its last start
    /// (docs/core-api.md, "Bug reports"): in debug mode the message shows
    /// what broke and nothing is asked; in release mode the window asks,
    /// unless the core says to send or skip it.
    func askBug() async {
        askingBug = true
        defer { askingBug = false }
        guard let b = try? await engine.ask(.engineBug(.init()), "engine.bug", { if case let .engineBug(b) = $0 { b } else { nil } }),
              !b.report.isEmpty else { return }
        Self.log.error("the service broke and started again: \(b.details, privacy: .public)")
        if Self.showsErrorDetails || b.action != "ask" {
            if Self.showsErrorDetails {
                message = String(localized: "Something in CBB broke. It started again.") + "\n\n" + b.details
            }
            await cancelBug()
            return
        }
        bug = BugOffer(report: b.report, offerAlways: b.offerAlways, fixedIn: b.fixedIn)
    }

    /// The user allowed the report, and maybe always: the service sends it.
    func allowBug(always: Bool) async {
        bug = nil
        await answerBug(allow: true, always: always)
    }

    /// The user did not allow the report: the service forgets it.
    func cancelBug() async {
        bug = nil
        await answerBug(allow: false, always: false)
    }

    private func answerBug(allow: Bool, always: Bool) async {
        var a = Cbb_Api_V1_EngineBugAnswer()
        (a.allow, a.always) = (allow, always)
        do {
            try await engine.call(.engineBugAnswer(a))
        } catch {
            message = Self.describe(error)
        }
    }

    /// Shows what the service said: its status, then the group's tiles.
    func show(status: Status?, devices list: [Cbb_Api_V1_Device], view: Cbb_Api_V1_DevicesViewResult) {
        self.status = status
        show(devices: list, view: view)
        // A refusal says how things stood: once they stand otherwise, as
        // when Internet was turned on, it goes from the screen.
        if let then = failedIn, then != situation {
            message = nil
            failedIn = nil
        }
    }

    /// How things stood when the last action failed, while its message
    /// shows; nil otherwise.
    private var failedIn: String?

    /// What a failed action's message may depend on: why it does not sync,
    /// and sync over the internet here.
    private var situation: String {
        "\(status?.why.map(\.code) ?? [])|\(status?.away?.connected as Bool?)"
    }

    /// Shows the member's tiles, and the devices in them: each as the list
    /// gives it, with what its tile says beside.
    func show(devices list: [Cbb_Api_V1_Device], view: Cbb_Api_V1_DevicesViewResult) {
        let byID = Dictionary(list.map { ($0.id.hex, Device($0)) }, uniquingKeysWith: { a, _ in a })
        show(view: Arrangement.View(view) { byID[$0] })
    }

    /// Shows tiles already made.
    func show(view: Arrangement.View<Device>) {
        arranged = view.tiles.map { t in
            switch t {
            case .device(let d): .device(d)
            case let .collection(id, name, ds): .collection(Arrangement.Collection(id: id, name: name, devices: ds.map(\.id)), ds)
            }
        }
        devices = view.devices
        customOrder = view.custom
    }

    /// A tile below this Mac's: a device, or a collection with its devices
    /// as the group lists them.
    enum Arranged: Identifiable, Equatable {
        case device(Device)
        case collection(Arrangement.Collection, [Device])

        var id: String {
            switch self {
            case .device(let d): "d:" + d.id
            case .collection(let c, _): "c:" + c.id
            }
        }

        var ref: Arrangement.Ref {
            switch self {
            case .device(let d): .device(d.id)
            case .collection(let c, _): .collection(c.id)
            }
        }
    }

    /// The collection with the ID, as the window shows it.
    func collection(_ id: String) -> (Arrangement.Collection, [Device])? {
        for case let .collection(c, ds) in arranged where c.id == id { return (c, ds) }
        return nil
    }

    /// The collections that a device can go into: every one but its own.
    func collections(apartFrom device: String) -> [Arrangement.Collection] {
        arranged.compactMap {
            guard case let .collection(c, _) = $0, !c.devices.contains(device) else { return nil }
            return c
        }
    }

    /// The collection a device is in, if any.
    func collection(holding device: String) -> Arrangement.Collection? {
        for case let .collection(c, _) in arranged where c.devices.contains(device) { return c }
        return nil
    }

    /// Sends a change of the tiles to the service, which keeps it; one
    /// that does not fit leaves them as they were and says so.
    func arrange(_ op: Arrangement.Op) {
        Task {
            do {
                let view = try await engine.ask(.devicesArrange(op.request), "devices.arrange") { if case let .devicesView(v) = $0 { v } else { nil } }
                let byID = Dictionary(devices.map { ($0.id, $0) }, uniquingKeysWith: { a, _ in a })
                show(view: Arrangement.View(view) { byID[$0] })
            } catch {
                let (_, detail) = Self.summary(error)
                Self.log.error("arrange: \(detail, privacy: .public)")
                let text = String(localized: "The tiles stay as they were: that change does not fit.")
                message = Self.showsErrorDetails ? text + "\n\n" + detail : text
            }
        }
    }

    /// Asks macOS to let the app press keys for remote paste.
    func allowPaste() {
        Injector.askLeave()
        pasteAllowed = Injector.allowed
    }

    /// The recovery sheet of a group being made here, which the user keeps
    /// on paper before the window goes on.
    struct NewSheet: Equatable, Identifiable {
        var lines: [String]
        var qr: String
        var id: String { qr }
    }

    // MARK: Making a group (docs/scenario.md, CR)

    /// Opens CR: the window shows CreateSheet until the group is made, or none
    /// is.
    func createGroup() {
        guard !creates, !busy else { return }
        (creates, message) = (true, nil)
        Task { await screens.open(Screens.CR.name) }
    }

    /// The key goes to a YubiKey: its sheet stays to be printed too.
    private var seals = false

    private func changedCreate(_ screen: SharedScreen) {
        if screen.create.hasKey { newSheet = NewSheet(lines: screen.create.key.text, qr: screen.create.key.qr) }
        switch screen.create.step {
        case .done: if !seals { created() }
        case .over: createEnded(problem(of: screen))
        default: break
        }
    }

    private func created() {
        highlightAdd = true
        createEnded(String(localized: "The group is made: this device is its main device. Add a device with the + button."))
    }

    /// The screen goes, and with it the recovery key; `text` says how it ended.
    private func createEnded(_ text: String?) {
        (creates, newSheet, message) = (false, nil, text)
        Task {
            await screens.close(Screens.CR.name)
            await refresh()
        }
    }

    /// The user left CR before there was a recovery key.
    func createLeft() { createEnded(nil) }

    /// The user kept the recovery sheet, or with kept false goes on without
    /// one, and the group is made. The sheet stays after an error, since
    /// there is no group yet and the answer can be given again.
    func sheetKept(_ kept: Bool) async {
        guard !busy else { return }
        if screens.screens[Screens.CR.name]?.create.step == .done { return created() }
        (busy, message) = (true, nil)
        defer { busy = false }
        await screens.press(kept ? Screens.CR.keySaved : Screens.CR.keySkip, on: Screens.CR.name)
    }

    /// Writes the recovery key of the group being made to a YubiKey, which
    /// makes the group; true once it did.
    func sealNewKey(pin: String) async -> Bool {
        guard !busy else { return false }
        (busy, seals, message) = (true, true, nil)
        defer { (busy, seals) = (false, false) }
        var card = Cbb_Api_V1_ProcessAnswer.Card()
        card.pin = pin
        await screens.press(Screens.CR.keyCard, on: Screens.CR.name, with: .card(card))
        guard screens.screens[Screens.CR.name]?.create.step == .done else { return false }
        message = String(localized: "The recovery key is on the YubiKey. The YubiKey and the sheet hold the same key: keep both, in different places.")
        return true
    }

    /// Installs the newest signed release the group passed around, as cbb
    /// update does as the administrator: the installer needs the
    /// administrator, which the service never is for the app. The update
    /// brings the app too, which then opens anew.
    func update() async {
        let details = Self.showsErrorDetails
        let updated = await act {
            _ = try await Admin.run(["update"], details: details)
            return String(localized: "CBB is updated.")
        }
        if updated { AppUpdate.openAnew(quietly: false) }
    }

    // MARK: Moving the group here (docs/scenario.md, MV)

    /// Why the last step of a screen of the shared logic did not work. The
    /// cause is in the log already.
    func problem(of screen: SharedScreen) -> String? {
        screen.hasProblem ? Self.told(screen.failure) : nil
    }

    // MARK: Files for another device (docs/scenario.md, FL)

    /// FL is open for as long as the app runs.
    private func openFiles() async {
        if screens.screens[Screens.FL.name] == nil { await screens.open(Screens.FL.name) }
    }

    /// Sends the files and folders at urls to a device (FL10).
    func send(_ urls: [URL], to id: String) async {
        message = nil
        do {
            var files = Cbb_Api_V1_ScreenFiles()
            files.parts = try await Task.detached(priority: .userInitiated) { try FileTree(urls).parts }.value
            files.device = Data(hex: id) ?? Data()
            await screens.press(Screens.FL.send, on: Screens.FL.name, with: .files(files))
        } catch {
            message = Self.describe(error)
        }
    }

    /// Why files did not go to this device.
    func problem(of error: Cbb_Api_V1_Error, on device: String) -> String {
        guard error.code.hasPrefix("command/") else { return Self.told(ApiFailure(error)) }
        let (text, detail) = Self.summary(CommandRefused(why: String(error.code.dropFirst("command/".count)), reason: error.details, device: device))
        return Self.showsErrorDetails ? text + "\n\n" + detail : text
    }

    /// The service's settings, after it took the change.
    func settings(_ change: Cbb_Api_V1_SettingsSet?) async throws -> Cbb_Api_V1_Settings {
        try await engine.ask(change.map { .settingsSet($0) } ?? .settingsGet(.init()), "settings") { if case let .settings(s) = $0 { s } else { nil } }
    }

    /// The same for an error of the shared logic, which logs it itself.
    private static func told(_ why: ApiFailure) -> String {
        let (text, detail) = summary(why)
        return showsErrorDetails ? text + "\n\n" + detail : text
    }

    /// A defect of the shared logic closed its screens: what shows them goes,
    /// and the person reads why.
    private func screensBroke(_ why: ApiFailure) {
        (joins, covering) = (nil, nil)
        if creates { createEnded(nil) }
        message = Self.told(why)
        Task { await openFiles() }
    }

    /// Presses a button under the new recovery key.
    func pressMove(_ button: String, with: Cbb_Api_V1_ScreenPress.OneOf_With? = nil) async {
        guard !busy else { return }
        (busy, message) = (true, nil)
        defer { busy = false }
        await screens.press(button, on: Screens.MV.name, with: with)
    }

    /// Writes the new recovery key to a YubiKey, which moves the group; true
    /// once it did.
    func sealMovedKey(pin: String) async -> Bool {
        var card = Cbb_Api_V1_ProcessAnswer.Card()
        card.pin = pin
        await pressMove(Screens.MV.newKeyCard, with: .card(card))
        guard screens.screens[Screens.MV.name]?.move.step == .done else { return false }
        message = String(localized: "The recovery key is on the YubiKey. The YubiKey and the sheet hold the same key: keep both, in different places.")
        return true
    }

    /// The group is on this Mac, and the user is done with the new key.
    func moveEnded(restored: Bool) async {
        await refresh()
        message = restored
            ? String(localized: "The group is restored: this device is its main device. Check the list of devices. Keep the recovery key you used until another phone or computer of the group has the new copy, then destroy it.")
            : String(localized: "This device is the group's main device now. Check the list of devices. Keep the recovery key you used until another phone or computer of the group has the new copy, then destroy it.")
    }

    /// Sets how long a copy and a secret live in the group, in
    /// milliseconds; nil keeps one as it is.
    func setTTL(copyMS: Int64?, secretMS: Int64?) async {
        var l = Cbb_Api_V1_GroupLifetimes()
        if let copyMS { l.copyMs = UInt64(max(0, copyMS)) }
        if let secretMS { l.secretMs = UInt64(max(0, secretMS)) }
        await change(.groupLifetimes(l), done: String(localized: "Saved. Every device of the group follows it."))
    }

    /// Requires attestation of the main device's and admins' keys, or not,
    /// on the main device.
    func setKeyLevel(_ level: Cbb_Api_V1_KeyLevel) async {
        var k = Cbb_Api_V1_GroupKeyLevel()
        k.level = level
        await change(.groupKeyLevel(k), done: String(localized: "Saved. Every device of the group follows it."))
    }

    /// Lets the devices that admins bring in without the question here, or not.
    func setAdminsAlone(_ on: Bool) async {
        var a = Cbb_Api_V1_AdminsAlone()
        a.on = on
        await change(.adminsAlone(a), done: String(localized: "Saved. Every device of the group follows it."))
    }

    /// Renames a device in its record, as the root or an admin.
    func rename(_ id: String, to name: String) async {
        guard !waiting.contains(id) else { return }
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty, let device = Data(hex: id) else { return }
        var r = Cbb_Api_V1_DevicesDisplayName()
        (r.device, r.name) = (device, name)
        await change(.devicesDisplayName(r), done: String(localized: "Renamed."))
    }

    func remove(_ id: String) async {
        guard let device = Data(hex: id) else { return }
        var r = Cbb_Api_V1_MembersRemove()
        r.device = device
        await change(.membersRemove(r), done: String(localized: "Removed from the group."))
    }

    /// Makes a device an admin, on the main device.
    func makeAdmin(_ id: String) async {
        guard !waiting.contains(id) else { return }
        guard let device = Data(hex: id) else { return }
        var a = Cbb_Api_V1_AdminsMake()
        a.device = device
        await change(.adminsMake(a), done: String(localized: "It is an admin now."))
    }

    /// On the main device: takes an admin's rights back; the device stays
    /// in the group as a member (cbb admin -revoke).
    func takeAdmin(_ id: String) async {
        guard !waiting.contains(id) else { return }
        guard let device = Data(hex: id) else { return }
        var a = Cbb_Api_V1_AdminsTake()
        a.device = device
        await change(.adminsTake(a), done: String(localized: "It is no admin any more: it stays in the group."))
    }

    /// The group is closed and this Mac still in it, so that the devices that
    /// were off learn it.
    var groupClosed: Bool { inGroup && status?.why.contains { $0.code == "group_closed" } == true }

    /// Leaving means closing the group: this Mac is the main device of a group
    /// with other devices.
    var closes: Bool { isRoot && !groupClosed && !others.isEmpty }

    /// What runs while a change of the whole window runs, as "Leaving the
    /// group…": the window shows it over everything instead of the old
    /// screen; nil otherwise.
    @Published private(set) var covering: String?

    /// Presses the button of a question of LV (docs/scenario.md); returns once
    /// the service answered. Out of the group the window shows Start. The main
    /// device that closed the group stays in it.
    func leave(_ button: String) async {
        guard !busy else { return }
        busy = true
        defer { busy = false }
        await screens.press(button, on: Screens.LV.name)
        await leaving?.value
    }

    /// What follows once the service did it.
    private var leaving: Task<Void, Never>?

    private func changedLeave(_ screen: SharedScreen) {
        let text: String
        switch screen.leave.step {
        case .left: text = String(localized: "Left the group. This device can join a group again.")
        case .closed: text = String(localized: "The group is closed. Keep this device on until the others have all been on, then leave the group.")
        default:
            if let text = LeaveQuestion.covering(screen, .main) { covering = text } else if !screen.hasWait { covering = nil }
            return
        }
        leaving = Task {
            await refresh()
            // Out of the group, Settings close and the window shows Start. With
            // the group closed they close too: the window says it.
            (message, settingsShown, covering) = (text, false, nil)
            await screens.close(screen.name)
        }
    }

    /// Takes the networks this Mac is on now as ones where the group is.
    /// True once it did.
    @discardableResult
    func homeNetwork() async -> Bool {
        await change(.networkHome(.init()), done: String(localized: "This network is trusted now."))
    }

    /// Turns sync on or off: this Mac's with id nil, or on an admin another
    /// device's, which the service sends it as a signed command.
    func setSync(_ on: Bool, on id: String? = nil) async {
        guard let id, let device = Data(hex: id) else { return await turnSync(on) }
        var c = Cbb_Api_V1_CommandSend()
        c.device = device
        c.command = on ? .syncOn(.init()) : .syncOff(.init())
        await send(c, done: String(localized: "Sync is set."))
    }

    /// Turns sync over the internet on or off; on comes after the user's yes
    /// to the warning the app showed.
    func setAway(_ on: Bool) async {
        var a = Cbb_Api_V1_AwaySet()
        (a.on, a.consent) = (on, on)
        await change(.awaySet(a), done: on ? String(localized: "Sync over the internet is on.") : String(localized: "Sync over the internet is off."))
    }

    /// Whether sync is off on this Mac now, and until when, nil for until
    /// it is turned on again.
    var syncOff: Bool { status?.syncOff == true }
    var syncOffUntil: Date? { Self.date(ms: status?.syncUntilMS) }
    /// How this Mac's exchange stands, in one symbol.
    var connection: Connection { Connection(syncOff: syncOff, reasons: status?.why ?? [], internet: awayOn) }
    /// Whether another device muted this Mac, and until when.
    var muted: Bool { status?.muted == true }
    var mutedUntil: Date? { Self.date(ms: status?.mutedUntilMS) }

    /// Whether a device's tile shows it muted, as the app's state shows it
    /// at once; for this Mac, its sync turned off.
    func shownMuted(_ d: Device) -> Bool { d.isSelf ? syncOff : d.muted }

    /// Whether the device's tile has the mute button: another device that
    /// the service lets this Mac mute or unmute now. Its own has none: its
    /// sync is the window's CBB switch.
    func mayMute(_ d: Device) -> Bool { !d.isSelf && (d.may("mute") || d.may("unmute")) }

    /// Cancels the action that waits for d (DC20): the waiting ends at
    /// once, the card says Cancelling… and the engine sends the reverse
    /// once the device's outcome is known.
    func cancelWaiting(_ d: Device) async {
        guard let w = waitingFor[d.id], w.canCancel, !w.cancelling else { return }
        var c = Cbb_Api_V1_IntentCancel()
        c.id = w.id
        do { try await engine.call(.intentCancel(c)) } catch { message = Self.describe(error) }
    }

    nonisolated static func date(ms: Int64?) -> Date? {
        guard let ms, ms > 0 else { return nil }
        return Date(timeIntervalSince1970: TimeInterval(ms) / 1000)
    }

    /// Turns this Mac's sync on, or off for forMS milliseconds, 0 for until
    /// turned on again: the clipboard is then this Mac's own. Any user of
    /// the Mac may. Off stops sync over the internet too, whose own switch
    /// keeps its position.
    func turnSync(_ on: Bool, forMS: Int64 = 0) async {
        var s = Cbb_Api_V1_ClipSync()
        s.on = on
        if !on, forMS > 0 { s.forMs = UInt64(forMS) }
        await change(.clipSync(s), done: on
            ? String(localized: "Sync is on here: copies go to the group and come from it.")
            : String(localized: "Sync is off here: the clipboard is this device's own."))
    }

    /// On an admin: mutes a device for the whole group, for forMS
    /// milliseconds, 0 for until it is unmuted; its copies then stay
    /// its own. An admin mutes this Mac itself without the system's prompt.
    func mute(_ id: String, forMS: Int64 = 0) async {
        guard let device = Data(hex: id) else { return }
        var m = Cbb_Api_V1_CommandSend.Mute()
        m.forMs = UInt64(max(0, forMS))
        var c = Cbb_Api_V1_CommandSend()
        c.device = device
        c.command = .mute(m)
        await send(c, done: String(localized: "Muted: its copies do not reach the group."))
    }

    func unmute(_ id: String) async {
        guard let device = Data(hex: id) else { return }
        var c = Cbb_Api_V1_CommandSend()
        c.device = device
        c.command = .unmute(.init())
        await send(c, done: String(localized: "Unmuted: its copies reach the group again."))
    }

    /// Opens the screen in the shared logic, and gives it the code of a link.
    /// The service asks for the person's yes itself.
    func openJoining(_ it: Joins) async {
        message = nil
        var open = Cbb_Api_V1_ScreenOpen()
        (open.screen, open.request) = (it.screen, it.request)
        open.camera = QRScanner.available ? .there : .unspecified
        await screens.open(open)
        await giveCode(of: it)
    }

    /// Hands the code of a link to the open screen.
    func giveCode(of it: Joins) async {
        if let code = it.code { await screens.press(it.codeButton, on: it.screen, with: .code(code)) }
    }

    /// The device is in the group: this Mac, or one that it let in.
    private func joiningDone(_ screen: SharedScreen) async {
        let name = screen.joining.name
        joins = nil
        await refresh()
        message = switch screen.name {
        case Screens.AD.name where !name.isEmpty: String(localized: "\(name) joined the group.")
        case Screens.AD.name, Screens.IN.name: String(localized: "The device joined the group; it appears in the list once it connects.")
        default: String(localized: "Joined the group.")
        }
    }

    /// A cbb:// link the system opened in the app (docs/apps.md, "Links").
    func open(_ url: URL) {
        let text = url.absoluteString.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let screen = JoiningLink.screen(text) else {
            Self.log.notice("a link this app does not open: \(url.scheme ?? "", privacy: .public)")
            return
        }
        showWindow()
        if screen == Screens.AD.name {
            guard inGroup, isAdmin else {
                message = String(localized: "Add the device on the group's main device.")
                return
            }
        } else if inGroup {
            message = String(localized: "This device is in a group already. Leave it first to join another.")
            return
        }
        linked = Joins(screen: screen, code: text)
    }

    func showWindow() { windowAsked = true }

    /// Remote paste on this Mac (computer.paste_receive), which the service
    /// asks the user to confirm; enter and console keep what they were
    /// unless given.
    func setPaste(_ on: Bool, enter: Bool? = nil, console: Bool? = nil) async {
        let now = status?.paste ?? Cbb_Api_V1_ComputerPasteReceive()
        var p = now
        p.on = on
        if let enter { p.enter = enter }
        if let console { p.console = console }
        await change(.computerPasteReceive(p), done: "")
    }

    /// Allow on a refusal, in the window or its notification: turns its
    /// switch on (the service then forgets the refusal), or opens the
    /// Accessibility settings for app_closed.
    func lift(why: String, notice id: String) async {
        switch Refusals.lift(why) {
        case .paste?: await setPaste(true)
        case .enter?: await setPaste(true, enter: true)
        case .console?: await setPaste(true, console: true)
        case .accessibility?:
            allowPaste()
            var d = Cbb_Api_V1_GroupDismiss()
            d.id = id
            await change(.groupDismiss(d), done: "")
        case nil: showWindow()
        }
    }

    /// Hides the group's notice on this Mac, as a phone's user hides it.
    func dismiss(_ notice: Cbb_Api_V1_Notice) async {
        var d = Cbb_Api_V1_GroupDismiss()
        d.id = notice.id
        await change(.groupDismiss(d), done: "")
    }

    // MARK: Processes

    // MARK: Actions

    /// Sends op, which changes something, and says done.
    /// A device refused a command (docs/protocol.md, section 15): why is
    /// the catalogue's word the app gives advice for (docs/reference/errors.md,
    /// "Refused commands"), "refused" when the device gave none; reason is
    /// the device's own text, for the log; device is its name.
    struct CommandRefused: Error {
        let why: String
        let reason: String
        let device: String
    }

    /// Sends a command to another device; one it refused or that did not
    /// reach it is the message.
    private func send(_ c: Cbb_Api_V1_CommandSend, done: String) async {
        let name = devices.first { $0.id == c.device.hex }?.name ?? ""
        await act { [self] in
            _ = try await refusing(name) { try await engine.call(.commandSend(c)) }
            return done
        }
    }

    /// Runs work, with the service's refusal of a command for device
    /// (the error code command/<word>) as CommandRefused.
    @discardableResult
    private func refusing<T>(_ device: String, _ work: () async throws -> T) async throws -> T {
        do {
            return try await work()
        } catch let f as ApiFailure where f.code.hasPrefix("command/") {
            throw CommandRefused(why: String(f.code.dropFirst("command/".count)), reason: f.error.details, device: device)
        }
    }

    /// True once the service took the change.
    @discardableResult
    private func change(_ op: ApiRequest.OneOf_Op, done: String) async -> Bool {
        await act { [self] in
            try await engine.call(op)
            return done
        }
    }

    /// True once the work is done.
    @discardableResult
    private func act(_ work: @escaping () async throws -> String) async -> Bool {
        busy = true
        defer { busy = false }
        failedIn = nil
        var ok = false
        do {
            let done = try await work()
            message = done.isEmpty ? nil : done
            ok = true
        } catch is ServiceEngine.Cancelled {
            message = nil
        } catch Admin.Failure.cancelled {
            message = nil
        } catch {
            message = Self.describe(error)
            failedIn = situation
        }
        await refresh()
        return ok
    }

    /// Whether a message names the error underneath, to find out what
    /// failed: on in debug builds, off in release ones, and either way the
    /// ShowErrorDetails default when it is set (Settings, or
    /// defaults write tools.cbb.mac ShowErrorDetails -bool YES).
    nonisolated static var showsErrorDetails: Bool {
        // bool(forKey:) reads YES and NO given as text too, as a launch
        // argument (-ShowErrorDetails NO) gives them.
        if UserDefaults.standard.object(forKey: "ShowErrorDetails") != nil { return UserDefaults.standard.bool(forKey: "ShowErrorDetails") }
        #if DEBUG
        return true
        #else
        return false
        #endif
    }

    /// The message for an error, with the error itself below it when
    /// details is set. The error is logged either way.
    nonisolated static func describe(_ error: Error, details: Bool = showsErrorDetails) -> String {
        let (text, detail) = summary(error)
        log.error("\(text, privacy: .public) \(detail, privacy: .public)")
        return details ? text + "\n\n" + detail : text
    }

    /// What to do about a command a device refused, by the catalogue's
    /// word (docs/reference/errors.md, "Refused commands"); the device's own
    /// text goes to the log and the error details.
    nonisolated static func refusal(_ why: String, on device: String) -> String {
        let d = device.isEmpty ? String(localized: "The device") : device
        switch why {
        case "paste_off": return String(localized: "Remote paste is off on \(d). Turn it on there: Settings, Advanced, Paste from other devices.")
        case "enter_off": return String(localized: "\(d) does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices.")
        case "console_off": return String(localized: "Only a text console is open on \(d), and pasting into consoles is off there.")
        case "app_closed": return String(localized: "Open the CBB app on \(d). On a Mac, also allow it in System Settings, Privacy & Security, Accessibility.")
        case "no_target", "no_user": return String(localized: "Nothing on \(d) can paste now: no one is signed in, or CBB does not run there.")
        case "locked": return String(localized: "\(d) is locked, or no one is at it. Unlock it and try again.")
        case "busy", "late": return String(localized: "\(d) did not answer in time. Try again.")
        case "too_many": return String(localized: "Too many at once for \(d). Wait a moment and try again.")
        case "copy_missing": return String(localized: "The images or files did not reach \(d). Try again.")
        case "action_off": return String(localized: "This quick action is off on \(d). Its user turns it on there.")
        case "action_missing": return String(localized: "\(d) has no such quick action.")
        case "action_not_for_you": return String(localized: "\(d) runs this quick action only for other devices.")
        case "action_key_in_file": return String(localized: "\(d) runs this quick action only for devices whose keys are in hardware.")
        case "no_files": return String(localized: "\(d) does not take files.")
        case "too_large": return String(localized: "That is more than \(d) takes at once. Send less.")
        case "no_room": return String(localized: "\(d) has no room for more files: those that came before are not taken yet.")
        case "sync_off": return String(localized: "Sync is off on \(d). Turn it on there and try again.")
        case "no_command": return String(localized: "\(d) does not have this command.")
        case "no_answer": return String(localized: "No answer from \(d). It may have done it: look before you try again.")
        default: return String(localized: "\(d) refused it.")
        }
    }

    /// The app's own text for an engine's error, by its code and kind.
    nonisolated static func ownText(_ f: ApiFailure) -> String {
        if let text = moveText(f, .main) { return text }
        if let text = filesText(f, .main) { return text }
        if f.code == "host/authorize" { return String(localized: "macOS did not confirm it.") }
        if let text = joiningText(f, .main) { return text }
        if f.code == "process/closed" { return String(localized: "Another program began to add a device, or to join a group.") }
        if f.code == "rights/not_root" { return String(localized: "Only the group's main device can do this.") }
        if f.code == "rights/admins" { return String(localized: "The group has 16 admins, and it can have no more.") }
        if f.code.hasPrefix("rights/") { return String(localized: "Only the main device or an admin can do this.") }
        if f.code == "group/refused" { return String(localized: "The group does not allow this now.") }
        // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
        if f.code == "bus/not_built" || f.code == "engine/not_written" { return String(localized: "CBB cannot do this yet.") }
        switch f.code {
        case "commands/not_done": return String(localized: "The device is not connected. Try again when it shows as connected.")
        case "clip/too_long": return String(localized: "This text is too long.")
        case "clip/over_limit": return String(localized: "Not sent: this text is too large for the free server. More goes through a server of your own.")
        case "clip/no_files": return String(localized: "Not sent: images and files do not go through the free server. They go inside one network or through a server of your own.")
        case "clip/too_large": return String(localized: "The files are more than this device sends at once. Send fewer.")
        case "clip/files": return String(localized: "The files could not be read. Try again.")
        case "clip/gone": return String(localized: "These files are no longer on this device.")
        case "process/unknown": return String(localized: "This was not finished. Start it again.")
        case "records/newer": return String(localized: "A newer version of CBB saved this group. Update CBB on this device.")
        case "records/older": return String(localized: "An earlier version of CBB made this group.")
        case "records/key_lost": return String(localized: "This device's security chip does not have the key to its group.")
        case "records/damaged", "bus/broken_record": return String(localized: "The saved group of this device is damaged. Leave the group here, then join again.")
        case "records/full": return String(localized: "This device's storage is full. Free up some space, then try again. If that does not help, restart this device.")
        case "admins/chip_key": return String(localized: "The owner key is in the security chip of this device, so you confirm each device yourself.")
        case "owner/asking": return String(localized: "Another change of the group waits for your confirmation.")
        case "owner/chip": return String(localized: "This device's security chip did not answer. Try again.")
        case "owner/nobody": return String(localized: "CBB could not ask you to confirm it. Try again in a minute.")
        case "owner/other_person": return String(localized: "Another user of this device made the group, so only they can confirm this here.")
        case "group/already": return String(localized: "This device is already in a group.")
        case "group/settings_full": return String(localized: "The group has no room for another device.")
        case "group/closed": return String(localized: "The group is closed.")
        case "group/unfinished": return String(localized: "The change is not saved yet. CBB will finish it by itself.")
        case "group/none": return String(localized: "This device is in no group.")
        case "away/consent": return String(localized: "Allow sync over the internet first.")
        default: break
        }
        switch f.error.kind {
        case .unavailable: return String(localized: "This device cannot do this yet.")
        case .bug: return String(localized: "The service answered something unexpected.")
        default: return String(localized: "The service could not do it. Try again.")
        }
    }

    /// Why the files that a person picked do not go.
    nonisolated static func filesText(_ f: FileTree.Failure) -> String {
        switch f {
        case .nothing: String(localized: "There are no files to send.")
        case .tooLarge: String(localized: "The files are larger than 1 GB together.")
        case .tooMany: String(localized: "These are more than 10,000 files. Send fewer at once.")
        case .longPath: String(localized: "The names of the files and folders are too long.")
        case .unread: String(localized: "The files could not be read. Try again.")
        }
    }

    nonisolated static func summary(_ error: Error) -> (String, String) {
        switch error {
        case Control.Failure.notRunning(let why):
            return (String(localized: "The CBB service is not running on this device. Restart the device. If that does not help, install CBB again."), why)
        case Control.Failure.denied:
            return (String(localized: "No permission to use the service: add your user to the _cbb group and log in again."), "EACCES")
        case Control.Failure.refused(let text, let detail):
            return (text, detail ?? String(reflecting: error))
        case let f as FileTree.Failure:
            return (filesText(f), String(reflecting: f))
        case let r as CommandRefused:
            return (refusal(r.why, on: r.device), "\(r.why): \(r.reason)")
        case let f as ApiFailure:
            // The app's own words by the error's code, as the iPhone's: the
            // service's English goes to the details (docs/api.md, "Errors
            // and logs").
            return (f.message.isEmpty ? String(localized: "The service answered something unexpected.") : ownText(f), f.description)
        case Admin.Failure.noCommand:
            return (String(localized: "cbb is not installed in /usr/local/bin or /opt/homebrew/bin."), String(reflecting: error))
        case Admin.Failure.failed(let text, let detail):
            return (text, detail)
        default:
            return (String(localized: "The service answered something unexpected."), String(reflecting: error))
        }
    }
}
