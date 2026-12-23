// SPDX-License-Identifier: AGPL-3.0-only

import AppKit
import CBBAPI
import CBBModel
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
    /// Whether a pairing window is open (AddDeviceSheet), and its digits
    /// and QR code once the service opened it.
    @Published private(set) var pairing = false
    @Published private(set) var window: PairingWindow?
    /// The window asks before Internet turns on (D-82); the menu bar's
    /// item sets it and opens the window.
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
    /// The Add a device sheet, which File, Add a Device (Command-N) opens
    /// too.
    @Published var addingShown = false {
        didSet { if addingShown { highlightAdd = false } }
    }
    /// Edit, Find (Command-F) asks the window to put the cursor in its
    /// search; the window sets it back.
    @Published var findAsked = false
    /// The bug report the window asks about (BugSheet), in release mode.
    @Published private(set) var bug: BugOffer?
    private var askingBug = false
    /// Whether a remote invitation is open (InviteSheet), and its state.
    @Published private(set) var inviting = false
    @Published private(set) var invitation: Invitation?
    /// Whether a join by invitation is under way (JoinInviteSheet), and
    /// this Mac's key fingerprint once the service shows it.
    @Published private(set) var joiningByInvite = false
    @Published private(set) var joinFingerprint: String?
    /// This Mac's own code while the join sheet shows it (D-154), for a
    /// phone of the group to scan; nil until the service made it.
    @Published private(set) var ownCode: String?
    /// The recovery sheet of a group made here (NewGroupSheet), until the
    /// user kept it.
    @Published private(set) var newSheet: NewSheet?
    /// Whether macOS lets the app press keys for remote paste.
    @Published private(set) var pasteAllowed = Injector.allowed

    /// The processes open now, by what they are: closing a sheet closes its
    /// process.
    private var processes: [Flow: String] = [:]
    private enum Flow { case window, invite, join, ownCode, newGroup }

    private let defaults: UserDefaults
    private let engine = ServiceEngine()
    private let pasteTarget = PasteTarget()
    private var started = false
    /// What engine.hello said last; the state's revisions come without it.
    private var hello: Cbb_Api_V1_EngineHelloResult?
    /// The revision of the app's state shown now.
    private var shown: (epoch: UInt64, revision: UInt64)?

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    var inGroup: Bool { status?.group.isEmpty == false && status?.removed != true }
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
        engine.events(connected: { [weak self] in
            Task { @MainActor in await self?.refresh() }
        }, take: { [weak self] e in
            guard case let .stateChanged(s)? = e.event else { return }
            Task { @MainActor in self?.take(s) }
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
        var st = s.engine
        st.why = s.why
        st.standing = s.standing
        let removed = st.why.contains { $0.code == "removed" }
        let inGroup = !st.group.isEmpty && !removed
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
        // when the forwarder the hub lacked came, it goes from the screen.
        if let then = failedIn, then != situation {
            message = nil
            failedIn = nil
        }
    }

    /// How things stood when the last action failed, while its message
    /// shows; nil otherwise.
    private var failedIn: String?

    /// What a failed action's message may depend on: why it does not sync,
    /// sync over the internet here, and which devices are hubs.
    private var situation: String {
        let why = status?.why.map(\.code) ?? []
        let away = status?.away.map { [$0.hub, $0.through, $0.forwarder != nil, $0.relay != nil] } ?? []
        return "\(why)|\(away)|\(devices.filter(\.hub).map(\.id))"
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

    /// The recovery sheet of a group made here, which the user keeps on
    /// paper before the window goes on.
    struct NewSheet: Equatable, Identifiable {
        var lines: [String]
        var qr: String
        var id: String { qr }
    }

    /// Makes a new group with this Mac as its main device: the window shows
    /// the recovery sheet (NewGroupSheet) until the user kept it.
    func createGroup() async {
        await act { [self] in
            var c = Cbb_Api_V1_ProcessOpen()
            c.kind = .createGroup(.init())
            let opened = try await engine.ask(.processOpen(c), "process.open") { if case let .processOpen(o) = $0 { o } else { nil } }
            processes[.newGroup] = opened.process
            if case let .showRecovery(r)? = opened.state.state {
                newSheet = NewSheet(lines: r.text, qr: r.qr)
            }
            return ""
        }
    }

    /// The user kept the recovery sheet: the process ends, and the group
    /// runs.
    func sheetKept() async {
        newSheet = nil
        guard let p = processes.removeValue(forKey: .newGroup) else { return }
        await act { [self] in
            try await answer(p, .saved(true))
            _ = try await follow(p) { _ in }
            highlightAdd = true
            return String(localized: "The group is made: this Mac is its main device. Add a device with the + button.")
        }
    }

    /// Installs the newest signed release the group passed around, as cbb
    /// update does as the administrator: the installer needs the
    /// administrator, which the service never is for the app.
    func update() async {
        let details = Self.showsErrorDetails
        await act {
            _ = try await Admin.run(["update"], details: details)
            return String(localized: "CBB is updated.")
        }
    }

    /// Moves the group to this Mac with its recovery key, typed from the
    /// sheet or its QR code's text; this Mac is the group's main device at
    /// once. The devices in leave (their IDs) leave the group in the same
    /// act; with card, secret is the PIN of the YubiKey that holds the key.
    func recover(_ secret: String, leave: [String] = [], card: Bool = false) async {
        let secret = secret.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !secret.isEmpty else { return }
        await act { [self] in
            var o = Cbb_Api_V1_ProcessOpen()
            o.kind = .changeRoot(.init())
            let opened = try await engine.ask(.processOpen(o), "process.open") { if case let .processOpen(r) = $0 { r } else { nil } }
            let p = opened.process
            do {
                var out = Cbb_Api_V1_ProcessAnswer.LeaveOut()
                out.devices = leave.compactMap { Data(hex: $0) }
                try await answer(p, .leaveOut(out))
                if card {
                    var c = Cbb_Api_V1_ProcessAnswer.Card()
                    c.pin = secret
                    try await answer(p, .card(c))
                } else {
                    var s = Cbb_Api_V1_ProcessAnswer.Sheet()
                    s.sheet = .text(secret)
                    try await answer(p, .sheet(s))
                }
                _ = try await follow(p, version: opened.state.version) { _ in }
            } catch {
                await close(p)
                throw error
            }
            return String(localized: "This Mac is the group's main device now.")
        }
    }

    /// Restores the group with its recovery key on this Mac in no group
    /// (D-158): the service finds a device of the group on the local network
    /// and takes the group from it; this Mac becomes its main device and
    /// every device stays. The key is the sheet's text, or the YubiKey's
    /// PIN when card.
    func restore(_ secret: String, card: Bool = false) async {
        let secret = secret.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !secret.isEmpty, !inGroup else { return }
        await act { [self] in
            var o = Cbb_Api_V1_ProcessOpen()
            o.kind = .changeRoot(.init())
            let opened = try await engine.ask(.processOpen(o), "process.open") { if case let .processOpen(r) = $0 { r } else { nil } }
            let p = opened.process
            do {
                if card {
                    var c = Cbb_Api_V1_ProcessAnswer.Card()
                    c.pin = secret
                    try await answer(p, .card(c))
                } else {
                    var s = Cbb_Api_V1_ProcessAnswer.Sheet()
                    s.sheet = .text(secret)
                    try await answer(p, .sheet(s))
                }
                _ = try await follow(p, version: opened.state.version) { _ in }
            } catch {
                await close(p)
                throw error
            }
            return String(localized: "The group is restored: this Mac is its main device, and every device stays.")
        }
    }

    /// Sets how long a copy and a secret live in the group (D-129), in
    /// milliseconds; nil keeps one as it is.
    func setTTL(copyMS: Int64?, secretMS: Int64?) async {
        var l = Cbb_Api_V1_GroupLifetimes()
        if let copyMS { l.copyMs = UInt64(max(0, copyMS)) }
        if let secretMS { l.secretMs = UInt64(max(0, secretMS)) }
        await change(.groupLifetimes(l), done: String(localized: "Saved. Every device of the group follows it."))
    }

    /// Requires attestation of the main device's and admins' keys, or not,
    /// on the main device (D-151).
    func setKeyLevel(_ level: Cbb_Api_V1_KeyLevel) async {
        var k = Cbb_Api_V1_GroupKeyLevel()
        k.level = level
        await change(.groupKeyLevel(k), done: String(localized: "Saved. Every device of the group follows it."))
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

    /// Makes a device an admin, on the main device; never one whose key is
    /// in a file, which offers no such action (D-151).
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

    /// The other devices that this Mac's leave removes first, as the
    /// service named them when it refused a leave without removingAll;
    /// empty otherwise. LeaveDialog asks about them.
    @Published var leaveRemoves: [String] = []

    /// What runs while a change of the whole window runs, as "Leaving the
    /// group…": the window shows it over everything instead of the old
    /// screen; nil otherwise.
    @Published private(set) var covering: String?

    /// Takes this Mac out of its group (D-83): its keys and the group's
    /// files go, its settings stay, and it may join again. The main device
    /// of a group with other devices leaves only removingAll, after the
    /// person saw them (leaveRemoves), and then says which of them were not
    /// connected: they keep the group until each one leaves it.
    func leave(removingAll: Bool = false) async {
        leaveRemoves = []
        covering = String(localized: "Leaving the group…")
        defer { covering = nil }
        var l = Cbb_Api_V1_GroupLeave()
        l.removeAll = removingAll
        var left = false
        // Out of the group, Settings close and the window shows Start.
        defer { if left { settingsShown = false } }
        left = await act { [self] in
            do {
                let r = try await engine.call(.groupLeave(l))
                guard removingAll, case let .groupLeave(left)? = r else {
                    return String(localized: "Left the group. This Mac can join a group again.")
                }
                let missed = left.removed.filter { !left.reached.contains($0) }
                if missed.isEmpty { return String(localized: "Left the group. Every other device was removed.") }
                let names = missed.formatted(.list(type: .and))
                return String(localized: "Left the group. These devices were not connected and keep the group until each one leaves it: \(names).")
            } catch let f as ApiFailure where f.code == "group/root_leaves" && !removingAll {
                leaveRemoves = f.error.details.split(separator: "\n").map(String.init)
                throw ServiceEngine.Cancelled()
            }
        }
    }

    func freeze(_ id: String) async {
        guard !waiting.contains(id) else { return }
        guard let device = Data(hex: id) else { return }
        var f = Cbb_Api_V1_AdminsFreeze()
        f.device = device
        await change(.adminsFreeze(f), done: String(localized: "Frozen."))
    }

    func unfreeze(_ id: String) async {
        guard !waiting.contains(id) else { return }
        guard let device = Data(hex: id) else { return }
        var t = Cbb_Api_V1_AdminsThaw()
        t.device = device
        await change(.adminsThaw(t), done: String(localized: "Unfrozen."))
    }

    /// Makes a device a hub of the group for sync over the internet, reached
    /// through the project's forwarder: this Mac, or another computer, to
    /// which the service sends a signed hub command. This Mac turns sync
    /// over the internet on first where it is off, after the question the app
    /// showed. A hub that reads the copies is an admin; with forwardOnly a
    /// computer that is no admin becomes a hub that only passes them on and
    /// reads none.
    func makeHub(_ d: Device, forwardOnly: Bool = false) async {
        guard !waiting.contains(d.id) else { return }
        await act { [self] in
            if d.isSelf, !awayOn {
                var on = Cbb_Api_V1_AwaySet()
                (on.on, on.consent) = (true, true)
                try await engine.call(.awaySet(on))
            }
            var s = Cbb_Api_V1_AwayServe()
            (s.on, s.consent) = (true, true)
            if !d.isSelf {
                s.device = Data(hex: d.id) ?? Data()
                s.forwardOnly = forwardOnly
            }
            try await refusing(d.name) { try await engine.call(.awayServe(s)) }
            return !d.isSelf && forwardOnly
                ? String(localized: "It is a hub now that only passes the copies on, and reads none of them.")
                : String(localized: "It is a hub now.")
        }
    }

    /// Makes a hub stop being one: this Mac, or another device, to which
    /// the service sends a signed hub command. Its clients go to the next
    /// hub; the app warned first when there is none.
    func stopHub(_ d: Device) async {
        guard !waiting.contains(d.id) else { return }
        var s = Cbb_Api_V1_AwayServe()
        (s.on, s.force) = (false, true)
        if !d.isSelf { s.device = Data(hex: d.id) ?? Data() }
        await act { [self] in
            try await refusing(d.name) { try await engine.call(.awayServe(s)) }
            return String(localized: "It is no hub any more.")
        }
    }

    /// Takes the networks this Mac is on now as ones where the group is.
    func homeNetwork() async {
        await change(.networkHome(.init()), done: String(localized: "This network is trusted now."))
    }

    /// Whether the group has a hub other than d that this Mac knows of.
    func otherHub(than d: Device) -> Bool {
        devices.contains { $0.id != d.id && $0.hub }
    }

    /// How a hub's tunnel hides: plain WireGuard, AmneziaWG or VLESS over
    /// it, which the two switches of strict networks set.
    enum HubTunnel: String, CaseIterable, Identifiable {
        case plain, obfuscate, vless
        var id: String { rawValue }
    }

    /// How this Mac's tunnel hides while it is a hub.
    var hubTunnel: HubTunnel {
        guard let a = status?.away else { return .plain }
        return a.vless ? .vless : a.obfuscated ? .obfuscate : .plain
    }

    /// Sets how this hub's tunnel hides (plain WireGuard, as a hub serves
    /// by default, AmneziaWG alone, or VLESS at its forwarder over
    /// AmneziaWG) and,
    /// with forwarder, its forwarder ("default" for the project's), keeping
    /// its addresses and port.
    func setHub(_ tunnel: HubTunnel, forwarder: String? = nil, key: String? = nil) async {
        var s = Cbb_Api_V1_AwayServe()
        (s.on, s.keep, s.consent) = (true, true, true)
        switch tunnel {
        case .plain: (s.obfuscateOff, s.vlessOff) = (true, true)
        case .obfuscate: (s.obfuscateOn, s.vlessOff) = (true, true)
        case .vless: s.vlessOn = true
        }
        if let forwarder, !forwarder.isEmpty {
            s.forwarder = forwarder
            if let key, !key.isEmpty { s.forwarderKey = key }
        }
        await change(.awayServe(s), done: String(localized: "The hub's settings are saved."))
    }

    /// Where the group's blind relay is: none, the project's at cbb.tools,
    /// or the user's own by its address and key.
    enum RelayChoice: String, CaseIterable, Identifiable {
        case off, project, own
        var id: String { rawValue }
    }

    /// On the root: the group's blind relay (docs/design.md, "Blind
    /// relay"), which every device of the group takes from its settings;
    /// the window asked first what a relay learns.
    func setRelay(_ choice: RelayChoice, address: String = "", key: String = "") async {
        var r = Cbb_Api_V1_AwayRelays()
        switch choice {
        case .off: break
        case .project: r.relays = ["default default"]
        case .own: r.relays = ["\(address.trimmingCharacters(in: .whitespaces)) \(key.trimmingCharacters(in: .whitespaces))"]
        }
        r.consent = true
        await change(.awayRelays(r), done: String(localized: "The group's relay is set."))
    }

    /// On the group's root: voids both histories of every key that signed two.
    func resolve() async {
        await change(.adminsResolve(.init()), done: String(localized: "Both histories are void. The device signs its records again by itself."))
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
    /// Whether an admin muted this Mac, and until when.
    var muted: Bool { status?.muted == true }
    var mutedUntil: Date? { Self.date(ms: status?.mutedUntilMS) }

    /// Whether a device's tile shows it muted, as the app's state shows it
    /// at once; for this Mac, its sync turned off.
    func shownMuted(_ d: Device) -> Bool { d.isSelf ? syncOff : d.muted }

    /// Whether this Mac may mute the device from its tile: another device,
    /// as an admin; its own tile has no corner (HM12 is gone).
    func mayMute(_ d: Device) -> Bool { !d.isSelf && isAdmin }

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
            : String(localized: "Sync is off here: the clipboard is this Mac's own."))
    }

    /// On an admin: mutes a device for the whole group, for forMS
    /// milliseconds, 0 for until an admin unmutes it; its copies then stay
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

    /// A pairing window as the sheet shows it: its six digits, which a new
    /// computer types, its QR code's text, which a new phone scans, when it
    /// closes, and the last device that failed.
    struct PairingWindow: Equatable {
        var code: String
        var qr: String
        var ends: Date
        var refused: String?

        /// The six digits as "123 456"; nil when the service gave no such
        /// code.
        var digits: String? {
            guard code.count == 6, code.allSatisfy({ $0.isASCII && $0.isNumber }) else { return nil }
            return String(code.prefix(3)) + " " + String(code.suffix(3))
        }
    }

    /// Opens a pairing window for a new device on the root or an admin
    /// (D-119). The device that joins is a plain member; the root makes it
    /// an admin later (D-148). Returns when the window closes: a device
    /// joined, it ran out, or the sheet closed it (closeWindow).
    @discardableResult func openWindow(joiner: String = "") async -> Bool {
        guard !pairing else { return false }
        var joined = false
        pairing = true
        defer {
            processes[.window] = nil
            window = nil
            pairing = false
        }
        await act { [self] in
            var o = Cbb_Api_V1_ProcessOpen()
            // A joining device's scanned code (D-154): the window takes that
            // device alone and shows nothing.
            var a = Cbb_Api_V1_ProcessOpen.AddDevice()
            a.joiner = joiner
            o.kind = .addDevice(a)
            let opened = try await engine.ask(.processOpen(o), "process.open") { if case let .processOpen(r) = $0 { r } else { nil } }
            processes[.window] = opened.process
            let end = try await follow(opened.process, first: opened.state) { [weak self] st in
                switch st {
                case let .showCode(c):
                    let w = PairingWindow(code: c.digits, qr: c.qr, ends: Self.date(ms: Int64(clamping: c.expiresMs)) ?? Date(), refused: self?.window?.refused)
                    if self?.window != w { self?.window = w }
                case let .failed(f) where f.retry:
                    self?.window?.refused = f.error.message
                default:
                    break
                }
            }
            if case .closed = end { return "" }
            joined = true
            return String(localized: "It joined the group.")
        }
        return joined
    }

    /// Closes the pairing window.
    func closeWindow() {
        guard let p = processes[.window] else { return }
        Task { await close(p) }
    }

    /// Shows this Mac's own code in the join sheet (D-154): a phone of the
    /// group scans it and opens a window for this Mac alone, which the
    /// service finds and dials. Returns when the Mac joined, the code ran
    /// out, or stopOwnCode gave it up; the sheet's digits are the other way.
    func showOwnCode() async {
        guard processes[.ownCode] == nil, !inGroup else { return }
        var j = Cbb_Api_V1_ProcessOpen.Join()
        j.code = .ownCode(.init())
        var o = Cbb_Api_V1_ProcessOpen()
        o.kind = .join(j)
        defer {
            processes[.ownCode] = nil
            ownCode = nil
        }
        do {
            let opened = try await engine.ask(.processOpen(o), "process.open") { if case let .processOpen(r) = $0 { r } else { nil } }
            processes[.ownCode] = opened.process
            let end = try await follow(opened.process, first: opened.state) { [weak self] st in
                if case let .showCode(c) = st, !c.qr.isEmpty, self?.ownCode != c.qr { self?.ownCode = c.qr }
            }
            if case .done = end {
                message = String(localized: "Joined the group.")
                await refresh()
            }
        } catch is ServiceEngine.Cancelled {
            // The person closed the system's prompt: the digits still work.
        } catch {
            // Given up for digits, or out of time: the sheet says nothing
            // unless the sheet is still waiting on it.
            if processes[.ownCode] != nil {
                Self.log.error("own code: \(Self.describe(error), privacy: .public)")
            }
        }
    }

    /// A cbb:// link the system opened in the app: a pairing window's link
    /// joins by it, as when pasted in the join sheet, on a Mac in no group;
    /// the window opens to show how it goes.
    func open(_ url: URL) async {
        let text = url.absoluteString
        guard text.lowercased().hasPrefix("cbb://pair?") else {
            Self.log.notice("a link this app does not open: \(url.scheme ?? "", privacy: .public)")
            return
        }
        showWindow()
        guard !inGroup else {
            message = String(localized: "This device is in a group already. Leave it first to join another.")
            return
        }
        await joinGroup(text)
    }

    /// Gives up showing this Mac's own code.
    func stopOwnCode() async {
        guard let p = processes[.ownCode] else { return }
        processes[.ownCode] = nil
        await close(p)
    }

    /// Joins a group by the six digits of a pairing window open on one of
    /// its devices (D-119), or by the window's link (cbb://pair?…) pasted
    /// in their place. Showing this Mac's own code stops first.
    func joinGroup(_ text: String) async {
        let link = text.trimmingCharacters(in: .whitespacesAndNewlines)
        let isLink = link.lowercased().hasPrefix("cbb://pair?")
        let digits = Self.shownCode(text)
        guard isLink || digits != nil else {
            message = String(localized: "Type the six digits the pairing window shows.")
            return
        }
        await stopOwnCode()
        await act { [self] in
            var j = Cbb_Api_V1_ProcessOpen.Join()
            if isLink { j.code = .qr(link) } else if let digits { j.code = .digits(digits) }
            var o = Cbb_Api_V1_ProcessOpen()
            o.kind = .join(j)
            let opened = try await engine.ask(.processOpen(o), "process.open") { if case let .processOpen(r) = $0 { r } else { nil } }
            processes[.join] = opened.process
            defer { processes[.join] = nil }
            _ = try await follow(opened.process, first: opened.state) { _ in }
            return String(localized: "Joined the group.")
        }
    }

    /// Joins a group far away by an invitation (docs/protocol.md, section
    /// 12), with the user's yes to sync over the internet, which the sheet
    /// asked: the window shows this Mac's key fingerprint, which whoever
    /// invited it compares. cancelJoin gives up.
    func joinInvite(_ text: String) async {
        guard !joiningByInvite, !busy else { return }
        let invitation = text.filter { !$0.isWhitespace }
        guard invitation.hasPrefix("cbb://join#") else {
            message = String(localized: "This is not a CBB invitation.")
            return
        }
        joiningByInvite = true
        defer {
            processes[.join] = nil
            joinFingerprint = nil
            joiningByInvite = false
        }
        await act { [self] in
            var j = Cbb_Api_V1_ProcessOpen.Join()
            j.code = .invite(invitation)
            j.consent = true
            var o = Cbb_Api_V1_ProcessOpen()
            o.kind = .join(j)
            let opened = try await engine.ask(.processOpen(o), "process.open") { if case let .processOpen(r) = $0 { r } else { nil } }
            processes[.join] = opened.process
            let end = try await follow(opened.process, first: opened.state) { [weak self] st in
                if case let .showFingerprint(f) = st, self?.joinFingerprint != f.fingerprint { self?.joinFingerprint = f.fingerprint }
            }
            if case .closed = end { return "" }
            return String(localized: "Joined the group.")
        }
    }

    /// Gives up the join by invitation.
    func cancelJoin() {
        guard let p = processes[.join] else { return }
        Task { await close(p) }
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

    /// Whether the group's admins may make this Mac a hub while sync over the
    /// internet is off (computer.hub_allow), which the service asks the
    /// user to confirm.
    func setHubAllow(_ on: Bool) async {
        var a = Cbb_Api_V1_ComputerHubAllow()
        a.on = on
        await change(.computerHubAllow(a), done: "")
    }

    /// Allow on a refusal, in the window or its notification: turns its
    /// switch on (the service then forgets the refusal), or opens the
    /// Accessibility settings for app_closed.
    func lift(why: String, notice id: String) async {
        switch Refusals.lift(why) {
        case .paste?: await setPaste(true)
        case .enter?: await setPaste(true, enter: true)
        case .console?: await setPaste(true, console: true)
        case .hub?: await setHubAllow(true)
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

    /// A remote invitation as the sheet shows it: its text, when it ends,
    /// and the device that asks to join.
    struct Invitation: Equatable {
        struct Joining: Equatable {
            let name: String
            let os: String
            let fingerprint: String
        }

        var invite: String
        var ends: Date
        var joining: Joining?
    }

    /// Opens a remote invitation for a device far away (docs/protocol.md,
    /// section 12) on the group's hub, valid for an hour; the user answers
    /// about the device that uses it (answerInvite), and cancelInvite ends
    /// it.
    func invite() async {
        guard !inviting, !busy else { return }
        inviting = true
        defer {
            processes[.invite] = nil
            invitation = nil
            inviting = false
        }
        await act { [self] in
            var i = Cbb_Api_V1_ProcessOpen.Invite()
            i.expiresS = 3600
            var o = Cbb_Api_V1_ProcessOpen()
            o.kind = .invite(i)
            let opened = try await engine.ask(.processOpen(o), "process.open") { if case let .processOpen(r) = $0 { r } else { nil } }
            processes[.invite] = opened.process
            let end = try await follow(opened.process, first: opened.state) { [weak self] st in
                guard let self else { return }
                switch st {
                case let .showCode(c):
                    let ends = Self.date(ms: Int64(clamping: c.expiresMs)) ?? Date().addingTimeInterval(3600)
                    let inv = Invitation(invite: c.invite.isEmpty ? c.qr : c.invite, ends: ends, joining: nil)
                    if invitation != inv { invitation = inv }
                case let .confirm(c):
                    invitation?.joining = Invitation.Joining(name: c.name, os: c.os, fingerprint: c.fingerprint)
                case .connecting:
                    invitation?.joining = nil
                default:
                    break
                }
            }
            if case .closed = end { return "" }
            return String(localized: "The device joined the group; it appears in the list once it connects.")
        }
    }

    /// The user's answer about the device that used the invitation: yes
    /// admits it.
    func answerInvite(_ yes: Bool) {
        guard let p = processes[.invite] else { return }
        Task {
            do {
                try await answer(p, .confirm(yes))
            } catch {
                message = Self.describe(error)
            }
        }
    }

    /// Ends the invitation.
    func cancelInvite() {
        guard let p = processes[.invite] else { return }
        Task { await close(p) }
    }

    /// The six digits a pairing window shows, as typed: spaces and dashes
    /// between them are fine; nil when text is not such a code.
    nonisolated static func shownCode(_ text: String) -> String? {
        let kept = text.filter { $0 != " " && $0 != "-" }
        guard kept.count == 6, kept.allSatisfy({ $0.isASCII && $0.isNumber }) else { return nil }
        return kept
    }

    // MARK: Processes

    /// Answers the process p.
    /// The version of each process's state that the user was last shown.
    private var shownVersions: [String: UInt64] = [:]

    private func answer(_ p: String, _ a: Cbb_Api_V1_ProcessAnswer.OneOf_Answer) async throws {
        var r = Cbb_Api_V1_ProcessAnswer()
        r.process = p
        r.answer = a
        // The version of the state the user answers, so that a late answer
        // never answers a later question.
        r.version = shownVersions[p] ?? 0
        try await engine.call(.processAnswer(r))
    }

    /// Closes the process p; one that ended already is gone.
    private func close(_ p: String) async {
        var c = Cbb_Api_V1_ProcessClose()
        c.process = p
        _ = try? await engine.call(.processClose(c))
    }

    /// Follows the process p from its state first (or from version) until
    /// it ends, handing each state to `seen`: its last state, Done or
    /// Closed; a Failed one that does not try again throws its error.
    private func follow(_ p: String, first: Cbb_Api_V1_ProcessState? = nil, version: UInt64 = 0,
                        _ seen: @escaping @MainActor (Cbb_Api_V1_ProcessState.OneOf_State) -> Void) async throws -> Cbb_Api_V1_ProcessState.OneOf_State {
        var at = first?.version ?? version
        var state = first?.state
        var stateVersion = at
        while true {
            if let s = state {
                shownVersions[p] = stateVersion
                seen(s)
                switch s {
                case .done, .closed: return s
                case let .failed(f) where !f.retry: throw ApiFailure(f.error)
                default: break
                }
            }
            var n = Cbb_Api_V1_ProcessNext()
            (n.process, n.version, n.timeoutMs) = (p, at, 30_000)
            let next = try await engine.ask(.processNext(n), "process.next") { if case let .processState(s) = $0 { s } else { nil } }
            // The same version again: the wait ran out with nothing new.
            state = next.version > at ? next.state : nil
            stateVersion = next.version
            at = max(at, next.version)
        }
    }

    // MARK: Actions

    /// Sends op, which changes something, and says done.
    /// A device refused a command (docs/protocol.md, section 15): why is
    /// the catalogue's word the app gives advice for (docs/reference/errors.md,
    /// "Refused commands"), empty for one it does not know; reason is the
    /// device's own text, for the log; device is its name.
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
            let r = try await refusing(name) {
                try await engine.ask(.commandSend(c), "command.send") { if case let .commandSend(r) = $0 { r } else { nil } }
            }
            switch r.status {
            case .done: return done
            case .failedToReach:
                throw ApiFailure(code: "command/unreached", kind: .failed,
                                 message: String(localized: "The command did not reach the device. Try again when it is online."),
                                 details: r.reason)
            default: throw CommandRefused(why: r.why, reason: r.reason, device: name)
            }
        }
    }

    /// Runs work, with the service's refusal of a command for device
    /// (the error code command/<word>) as CommandRefused.
    @discardableResult
    private func refusing<T>(_ device: String, _ work: () async throws -> T) async throws -> T {
        do {
            return try await work()
        } catch let f as ApiFailure where f.code.hasPrefix("command/") && f.code != "command/unreached" {
            let word = String(f.code.dropFirst("command/".count))
            throw CommandRefused(why: word == "refused" ? "" : word, reason: f.error.details, device: device)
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
        case "no_target": return String(localized: "Nothing on \(d) can paste now: no one is signed in, or CBB does not run there.")
        case "locked": return String(localized: "\(d) is locked, or no one is at it. Unlock it and try again.")
        case "busy": return String(localized: "\(d) did not answer in time. Try again.")
        case "too_many": return String(localized: "Too many at once for \(d). Wait a moment and try again.")
        case "secrets_stopped": return String(localized: "Secrets are paused in the group until the main device decides.")
        case "copy_missing": return String(localized: "The images or files did not reach \(d). Try again.")
        case "action_off": return String(localized: "This quick action is off on \(d). Its user turns it on there with sudo cbb action enable.")
        case "action_missing": return String(localized: "\(d) has no such quick action.")
        case "action_not_for_you": return String(localized: "\(d) runs this quick action only for other devices.")
        case "action_key_in_file": return String(localized: "\(d) runs this quick action only for devices whose keys are in hardware.")
        case "hub_off": return String(localized: "\(d) becomes a hub once Internet is turned on there.")
        case "not_a_hub": return String(localized: "\(d) cannot be a hub.")
        case "no_command": return String(localized: "\(d) does not have this command.")
        default: return String(localized: "\(d) refused it.")
        }
    }

    /// The app's own text for an engine's error, by its code and kind.
    nonisolated static func ownText(_ f: ApiFailure) -> String {
        // The core tells some failures in words only.
        let words = f.error.message + " " + f.error.details
        if words.contains("the device is not connected") {
            return String(localized: "The device is not connected. Try again when it shows as connected.")
        }
        if words.contains("wrong code") {
            return String(localized: "The code did not match. Check the digits and try again.")
        }
        if words.contains("no admin key yet") {
            return String(localized: "The device has not offered an admin key yet. Open CBB on it, then try again.")
        }
        if f.code == "host/authorize" { return String(localized: "macOS did not confirm it.") }
        if f.code == "join/not_invite" { return String(localized: "This is not a CBB invitation.") }
        if f.code.hasPrefix("rights/") { return String(localized: "Only an admin can do this.") }
        if f.code == "group/refused" { return String(localized: "The group does not allow this now.") }
        // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
        if f.code == "bus/not_built" || f.code == "engine/not_written" { return String(localized: "CBB cannot do this yet.") }
        switch f.error.kind {
        case .unavailable: return String(localized: "This device cannot do this yet.")
        case .bug: return String(localized: "The service answered something unexpected.")
        default: return String(localized: "The service could not do it. Try again.")
        }
    }

    nonisolated static func summary(_ error: Error) -> (String, String) {
        switch error {
        case Control.Failure.notRunning(let why):
            return (String(localized: "The CBB service is not running on this Mac. Install it, or start it with sudo launchctl kickstart system/tools.cbb."), why)
        case Control.Failure.denied:
            return (String(localized: "No permission to use the service: add your user to the _cbb group and log in again."), "EACCES")
        case Control.Failure.refused(let text, let detail):
            return (text, detail ?? String(reflecting: error))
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
