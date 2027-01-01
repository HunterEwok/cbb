// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import Foundation
import LocalAuthentication
import os
import SwiftUI
import UIKit

private let log = Logger(subsystem: "tools.cbb", category: "app")

/// The group as the app sees it: whether there is one, its computers,
/// admitting a device and joining another phone's group. LiveGroup is the
/// real one; PendingGroup stands in for previews.
@MainActor
protocol GroupController: AnyObject {
    var hasGroup: Bool { get }
    /// The group's tag; nil without a group.
    var groupTag: String? { get }
    /// The device tiles as the member keeps them, with the user's change op
    /// applied first (docs/apps.md, "What the member shows"); nil while no
    /// member runs. A change that does not fit throws and changes nothing.
    func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>?
    /// Whether this phone may add and remove devices.
    var isAdmin: Bool { get }
    var computers: [AppModel.Computer] { get }
    /// Every device of the group, this phone included.
    var devices: [AppModel.Computer] { get }
    /// Makes this phone's own key, which proves it to the other devices,
    /// unless it has one.
    func prepare() throws
    /// Removes a device from the group.
    func remove(_ id: String) async throws
    /// Why the last group is over for this phone, by the reason's code
    /// (docs/apps.md): removed or group_closed; nil in a group, and when the
    /// phone left by itself.
    var over: String? { get }
    /// Takes this phone out of its group: deletes its keys and the
    /// group's files and keeps the settings. The main device of a group with
    /// others only closes it: true when the group is closed and this phone
    /// still in it.
    func leave(_ how: Leaving) async throws -> Bool
    /// Makes a computer an admin; only the root phone does.
    func makeAdmin(_ id: String) async throws
    /// The group's key level (Records.keyLevels) on the root phone; nil elsewhere.
    var keyLevel: String? { get }
    /// Sets the group's key level; only the root phone does.
    func setKeyLevel(_ level: String) async throws
    /// How long a copy and a secret live, in milliseconds.
    var ttlMS: (copy: Int64, secret: Int64) { get }
    /// Sets either, nil keeping it; the root and the admin phones do.
    func setTtl(ms: Int64?, secretMS: Int64?) async throws
    /// Takes an admin's rights back; only the root phone does.
    func takeAdmin(_ id: String) async throws
    /// Whether this phone holds the group's root.
    var isRoot: Bool { get }
    /// Adds the paired watch to the group with the key it made, with the
    /// role watch; only the root phone does. Returns what the watch keeps.
    func addWatch(_ request: WatchState.KeyRequest) async throws -> WatchState.Admission
    /// The group's ID, hex; nil without a group.
    var groupID: String? { get }
    /// Whether the watch near this phone may act with the phone's rights:
    /// it keeps the password of the phone's group key.
    var watchActsNear: Bool { get }
    /// Whether the phone's group key has a password its watch can keep: the
    /// key LiveGroup.makeOwnerKey makes has none.
    var keyHasPassword: Bool { get }
    /// The password of the phone's group key, after Face ID, for
    /// its watch to keep.
    func passwordForWatch() async throws -> Data
    /// Notes whether the watch keeps that password.
    func watchKept(_ keeps: Bool)
    /// The devices of the group this phone reaches now over a link of its
    /// own, such as its watch over WatchConnectivity, by their IDs, hex:
    /// the engine shows them online (host.near, docs/api.md).
    func near(_ devices: [String])
    /// Gives a device another name; only an admin phone does.
    func rename(_ id: String, to name: String) async throws
    /// Sets the sync mode of a connected computer; only an admin phone does.
    func setMode(_ id: String, to mode: String) async throws
    /// Turns sync on this phone on, or off for forMS milliseconds, 0 for
    /// until turned on again; needs no rights.
    func setSync(_ on: Bool, forMS: Int64) throws
    /// Mutes a device for the group for forMS milliseconds, 0 for until it
    /// is unmuted, or unmutes it; only an admin phone does.
    func setMuted(_ id: String, _ on: Bool, forMS: Int64) async throws
    /// Puts text where a computer's focus is; only an admin phone does.
    func paste(_ id: String, text: String, method: String, enter: Bool, secret: Bool) async throws
    /// Pastes a picture or files where a computer's focus is; only an admin phone does.
    func pasteMedia(_ id: String, parts: [Cbb_Api_V1_MediaPart], enter: Bool) async throws
    /// Sends files to one device, which saves them; returns once it has
    /// them all. They leave the outbox then, and stay after an error.
    func sendFiles(_ lot: Outbox.Lot, to id: String) async throws
    /// The files of other devices that wait on this phone, and those on
    /// their way, here or to another device.
    func files() async throws -> Cbb_Api_V1_ClipFilesResult
    /// Opens files that wait, for the person to save or share; the caller
    /// closes them.
    func openFiles(_ id: Data) async throws -> OpenedFiles
    /// The person has these files, or does not want them: the phone keeps
    /// them no longer.
    func tookFiles(_ id: Data) async throws
    /// Runs a quick action on a device; only an admin phone does.
    func runAction(_ id: String, name: String) async throws
    /// Turns every quick action off on a device; only an admin phone does.
    func actionsOff(_ id: String) async throws
    /// Joins a group from afar by a remote invitation the user accepted;
    /// shown gets the fingerprint the inviting admin compares.
    func joinByInvite(_ text: String, shown: @escaping @MainActor (String) -> Void) async throws
    /// The one button: swaps what the phone holds, board or the
    /// clipboard read, with the group's copy; secret sends a text as a
    /// secret (Send as a secret).
    func sync(board: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult
    /// The app's opening: sends a clipboard changed since the app
    /// last saw it, when it may read it, or takes the group's copy; nil
    /// when nothing went either way.
    func opened(mayRead: Bool) async throws -> AppModel.SyncResult?
    /// Copy on Home's last received line; nil when a newer copy came.
    func copyReceived(_ id: String) async throws -> AppModel.SyncResult?
    /// Reads the app's state now; its revisions come by themselves.
    func refresh() async
    /// The devices an action waits for, by hex ID (docs/api.md, "Actions
    /// that wait").
    var pendingIDs: Set<String> { get }
    /// The action that waits for each device, by hex ID: whether it may be
    /// cancelled and whether its cancel runs (DC15, DC20).
    var pendingActions: [String: AppModel.Waiting] { get }
    /// Cancels the waiting action id: the engine sends its reverse once the
    /// device's outcome is known (DC20).
    func cancelIntent(_ id: String) async throws
    /// What runs after each new revision of the app's state.
    func observe(_ changed: @escaping @MainActor () -> Void)
    /// The app's entry (docs/scenario.md, "Entering the app"): asks for a
    /// face, a finger or the passcode; the check then counts as human
    /// confirmation for 30 seconds. True once the person passed.
    func enter() async -> Bool
    /// Waits until a computer connects, up to timeoutMS milliseconds, as the
    /// engine tells (host.wait); true when one is connected.
    func waitConnected(timeoutMS: UInt32) async -> Bool
    /// Sync over the internet: whether it is on, where it stands and its last
    /// failure; nil without a group.
    func awayStatus() async -> (on: Bool, status: ServerLink.Status, error: Error?)?
    /// Turns sync over the internet on or off.
    func setInternet(_ on: Bool) async throws
    /// Tells the group whether the app is in front.
    func setForeground(_ on: Bool)
    /// The app went to the background (true) or came back from it.
    func setBackground(_ on: Bool)
    /// One pass of the background refresh begins (true) or ends: the
    /// member connects for it, and lets go again after.
    func backgroundPass(_ running: Bool)
    /// Opens a remote invitation through the group's server, for a device
    /// far away; ask asks the user about the device that uses it, ended gets
    /// its name or why it ended without one.
    func invite(lifetime: Int, ask: @escaping @MainActor (Asking) async -> Bool,
                ended: @escaping @MainActor (Result<String, Error>) -> Void) async throws -> AppModel.Invitation
    /// Why the phone does not sync, the reason that stops the most first.
    func why() async -> [WhyReason]
    /// The member's notices about the group (docs/apps.md, "Notices"),
    /// newest first.
    var notices: [Notice] { get }
    /// Hides a notice until something about it changes.
    func dismissNotice(_ id: String) async throws
    /// The last change of the group's root the member told of, until the
    /// person has seen it.
    var rootChanged: AppModel.RootChange? { get }
    /// The person saw the change of root.
    func rootChangeSeen()
    /// Who stays after moving the group's root to this phone with the
    /// recovery key, before anything is signed; leaveOut are the devices
    /// the person unticked.
    /// plugged tells when a YubiKey on USB waits for its touch.
    func changePreview(_ recovery: RecoveryInput, leaveOut: [String],
                       plugged: @escaping @MainActor () -> Void) async throws -> ChangePreview
    /// Moves the group's root to this phone with the recovery key: a new
    /// root key in the Secure Enclave, Face ID, and leaveOut removed in the
    /// same act.
    func changeRoot(_ recovery: RecoveryInput, leaveOut: [String]) async throws
    /// Begins to make a group on this phone and returns its recovery sheet,
    /// which the app shows once: the phone is in the group after `sheetKept`
    /// or `sealOnCard`.
    func newGroup() async throws -> RecoverySheet
    /// The person kept the recovery sheet, or with kept false goes on
    /// without one.
    func sheetKept(_ kept: Bool) async throws
    /// Seals the new group's recovery key on a YubiKey instead of the
    /// sheet; plugged tells when the key was found.
    func sealOnCard(pin: String, plugged: @escaping @MainActor () -> Void) async throws
    /// Checks that text is a remote invitation of CBB; throws when it is
    /// none.
    func readInvite(_ text: String) throws
    /// Drops a change of root the person did not confirm.
    func cancelChangeRoot()
    /// One call of the process of a device that joins (JoiningRun), and its
    /// end: with `joins` this phone is in the group now.
    func joining(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result?
    func joiningEnded(joins: Bool) async throws
    /// Restores the group with its recovery key on this phone in no group:
    /// it becomes the group's main device and every device stays.
    func restoreGroup(_ recovery: RecoveryInput) async throws
}

extension GroupController {
    var pendingIDs: Set<String> { [] }
    var pendingActions: [String: AppModel.Waiting] { [:] }
    func cancelIntent(_ id: String) async throws {}
    func observe(_ changed: @escaping @MainActor () -> Void) {}
    func enter() async -> Bool { true }
    var watchActsNear: Bool { false }
    var keyHasPassword: Bool { false }
    func passwordForWatch() async throws -> Data { throw PendingGroup.Failure.notReady }
    func watchKept(_ keeps: Bool) {}
    func near(_ devices: [String]) {}
    func newGroup() async throws -> RecoverySheet { throw PendingGroup.Failure.notReady }
    func sheetKept(_ kept: Bool) async throws {}
    func sealOnCard(pin: String, plugged: @escaping @MainActor () -> Void) async throws { throw PendingGroup.Failure.notReady }
    func readInvite(_ text: String) throws { throw PendingGroup.Failure.notReady }
    func cancelChangeRoot() {}
    func joining(_ op: ApiRequest.OneOf_Op) async throws -> ApiResponse.OneOf_Result? { throw PendingGroup.Failure.notReady }
    func joiningEnded(joins: Bool) async throws {}
    func restoreGroup(_ recovery: RecoveryInput) async throws { throw PendingGroup.Failure.notReady }
    var notices: [Notice] { [] }
    func dismissNotice(_ id: String) async throws {}
    var rootChanged: AppModel.RootChange? { nil }
    func rootChangeSeen() {}
    func changePreview(_ recovery: RecoveryInput, leaveOut: [String],
                       plugged: @escaping @MainActor () -> Void) async throws -> ChangePreview { throw LiveGroup.Failure.noGroup }
    func changeRoot(_ recovery: RecoveryInput, leaveOut: [String]) async throws { throw LiveGroup.Failure.noGroup }
    /// A stand-in tag for the tests' and previews' groups.
    var groupTag: String? { hasGroup ? "group" : nil }
    func view(_ op: Arrangement.Op?) throws -> Arrangement.View<String>? { nil }
    func takeAdmin(_ id: String) async throws { throw LiveGroup.Failure.notRoot }
    var over: String? { nil }
    func leave(_ how: Leaving) async throws -> Bool { throw LiveGroup.Failure.noGroup }
    var isRoot: Bool { false }
    var keyLevel: String? { nil }
    func setKeyLevel(_ level: String) async throws { throw LiveGroup.Failure.notRoot }
    var ttlMS: (copy: Int64, secret: Int64) { (Records.defaultTtlMS, Records.defaultSecretTtlMS) }
    func setTtl(ms: Int64?, secretMS: Int64?) async throws { throw LiveGroup.Failure.notAdmin }
    func opened(mayRead: Bool) async throws -> AppModel.SyncResult? { nil }
    func copyReceived(_ id: String) async throws -> AppModel.SyncResult? { nil }
    func addWatch(_ request: WatchState.KeyRequest) async throws -> WatchState.Admission { throw LiveGroup.Failure.notAdmin }
    var groupID: String? { hasGroup ? "67726f7570" : nil }
    func joinByInvite(_ text: String, shown: @escaping @MainActor (String) -> Void) async throws { throw PendingGroup.Failure.notReady }
    func rename(_ id: String, to name: String) async throws {}
    func setMode(_ id: String, to mode: String) async throws {}
    func setSync(_ on: Bool, forMS: Int64) throws {}
    func setMuted(_ id: String, _ on: Bool, forMS: Int64) async throws {}
    func paste(_ id: String, text: String, method: String, enter: Bool, secret: Bool) async throws {}
    func pasteMedia(_ id: String, parts: [Cbb_Api_V1_MediaPart], enter: Bool) async throws {}
    func sendFiles(_ lot: Outbox.Lot, to id: String) async throws { throw PendingGroup.Failure.notReady }
    func files() async throws -> Cbb_Api_V1_ClipFilesResult { .init() }
    func openFiles(_ id: Data) async throws -> OpenedFiles { throw PendingGroup.Failure.notReady }
    func tookFiles(_ id: Data) async throws {}
    func runAction(_ id: String, name: String) async throws {}
    func actionsOff(_ id: String) async throws {}
    func awayStatus() async -> (on: Bool, status: ServerLink.Status, error: Error?)? { nil }
    func setInternet(_ on: Bool) async throws {}
    func setForeground(_ on: Bool) {}
    func setBackground(_ on: Bool) {}
    func backgroundPass(_ running: Bool) {}
    func waitConnected(timeoutMS: UInt32) async -> Bool { computers.contains { $0.online } }
    func invite(lifetime: Int, ask: @escaping @MainActor (Asking) async -> Bool,
                ended: @escaping @MainActor (Result<String, Error>) -> Void) async throws -> AppModel.Invitation {
        throw LiveGroup.Failure.notConnected
    }
    func why() async -> [WhyReason] { hasGroup ? [] : [WhyReason(code: "not_in_group", level: "stop")] }
}

/// What the app shows and does; the views only read it and call it.
/// Time iOS gives the app in the background, ended once, by the work or
/// by iOS when the time is up: `over` runs then, for a moment at most.
@MainActor
final class BackgroundTime {
    private var id = UIBackgroundTaskIdentifier.invalid

    init(name: String, over: @escaping @MainActor () async -> Void = {}) {
        id = UIApplication.shared.beginBackgroundTask(withName: name) { [weak self] in
            Task { @MainActor in
                await over()
                self?.end()
            }
        }
    }

    func end() {
        guard id != .invalid else { return }
        UIApplication.shared.endBackgroundTask(id)
        id = .invalid
    }
}

@MainActor
final class AppModel: ObservableObject {
    /// The one model of the running app, which the Shortcuts action uses
    /// too.
    static let shared: AppModel = {
        #if DEBUG
        // The made-up group of the screenshots and Home's UI tests.
        if let showcase = ShowcaseGroup.requested() { return AppModel(group: showcase) }
        #endif
        return AppModel(group: LiveGroup(), notifies: true)
    }()

    enum Phase: Equatable { case start, joining, home }

    /// A device of the group: a computer, or this phone.
    struct Computer: Identifiable, Equatable {
        let id: String
        var name: String
        /// This phone reaches it now, on the local network or over the
        /// internet.
        var online: Bool
        /// "member", "phone" or "watch".
        var role = "member"
        /// Its operating system; nil when its record does not tell.
        var os: String?
        var isSelf = false
        /// An admin phone: it may add and remove devices.
        var admin = false
        /// The phone that holds the group's root.
        var isRoot = false
        /// Where its keys are, as the device said when it joined: "file",
        /// which a thief with the device can copy, "hardware" or "proven";
        /// nil when unknown.
        var keys: String?
        /// What its hello says about its device, while it is connected.
        var device: Member.DeviceInfo?
        /// Its sync mode, as its hello says, while it is connected.
        var mode: String?
        /// The quick actions its hello says are on, while it is connected.
        var actions: [String] = []
        /// It is muted: its copies stay its own (design.md, "Muting a
        /// device"). This phone's own, or what a connected device's hello says.
        var muted: Hold?
        /// Sync is off on this phone, until when or until turned on; only on
        /// its own entry.
        var syncOff: Hold?
        /// What this phone may do to it now, as the engine says (the app
        /// API's Device.actions: "rename", "remove", "mute", "unmute",
        /// "make_admin", "take_admin"): the card shows these buttons and no
        /// others.
        var may: Set<String> = []

    }

    /// A mute or sync turned off that holds: until when, nil for until it is
    /// lifted.
    struct Hold: Equatable {
        var until: Date?

        /// From Unix milliseconds, 0 for until it is lifted; nil for none or
        /// one that ended.
        init?(ms: Int64?, now: Date = Date()) {
            guard let ms else { return nil }
            if ms == 0 { until = nil; return }
            let end = Date(timeIntervalSince1970: TimeInterval(ms) / 1000)
            guard end > now else { return nil }
            until = end
        }

        init(until: Date?) { self.until = until }
    }

    /// Whether a device's tile shows it muted, as the app's state shows it
    /// at once; for this phone, sync turned off.
    func shownMuted(_ d: Computer) -> Bool {
        if d.isSelf { return d.syncOff != nil }
        return d.muted != nil
    }

    /// Whether the device's tile has the mute button: another device that
    /// the engine lets this phone mute or unmute now. Its own has none: its
    /// sync is the switch at the top of Home.
    func mayMute(_ d: Computer) -> Bool { !d.isSelf && (d.may.contains("mute") || d.may.contains("unmute")) }

    /// Sync turned off on this phone; nil while it is on.
    var syncOff: Hold? { devices.first(where: \.isSelf)?.syncOff }

    /// How this phone's exchange stands, in one symbol.
    var connection: Connection { Connection(syncOff: syncOff != nil, reasons: warnings, internet: away?.on) }

    /// What the phone's clipboard holds, as the paste button or Shortcuts
    /// hands it to the app: a text, or an image.
    struct Board {
        var text: String?
        var image: Images.Copied?
        /// The text is a secret: the app that copied it marked it concealed
        /// (`org.nspasteboard.ConcealedType`, as password managers do), so
        /// it goes to the group as a secret.
        var secret = false
        /// What the app itself wrote into the clipboard, by the key the core
        /// compares it by, while the clipboard still holds it (docs/design.md,
        /// "The one button"): it is not read back and never goes out again.
        var own: String?
        /// What the button compares with the group's text: an image by its
        /// hash, which no text equals.
        var key: String? { own ?? image?.key ?? text }

        /// The board an item provider of the paste button holds: a text
        /// first, as most copies with an image carry its text too.
        static func load(_ providers: [NSItemProvider]) async -> Board {
            for p in providers where p.canLoadObject(ofClass: NSString.self) {
                let text: String? = await withCheckedContinuation { c in
                    _ = p.loadObject(ofClass: NSString.self) { s, _ in c.resume(returning: s as? String) }
                }
                if let text, !text.isEmpty { return Board(text: text) }
            }
            for p in providers {
                if let image = await Images.load(p) { return Board(image: image) }
            }
            return Board()
        }
    }

    enum SyncResult: Equatable {
        /// Sent to the computers connected, by name (none known: empty).
        case sent(to: [String])
        /// Fetched into the clipboard: from the computer that copied it, and
        /// the start of a text.
        case fetched(from: String?, preview: String?)
        /// The button sent what the phone held and took the group's copy:
        /// from the device that copied it, and the start of a text.
        case swapped(from: String?, preview: String?)
        case nothingNew
        /// Files a computer copied, saved in the app's folder in Files, or
        /// one image or video in Photos.
        case savedFiles(photos: Bool)

        /// The same result without the start of the text, for an answer
        /// that may show on a locked phone.
        var withoutPreview: SyncResult {
            if case .fetched(let from, _) = self { return .fetched(from: from, preview: nil) }
            if case .swapped(let from, _) = self { return .swapped(from: from, preview: nil) }
            return self
        }
    }

    @Published private(set) var phase: Phase
    @Published private(set) var computers: [Computer] = []
    @Published private(set) var devices: [Computer] = [] {
        didSet {
            // A change the card shows now waits no more.
            loadTiles()
            SyncSwitch.publish(group.hasGroup ? syncOff == nil && !groupClosed : nil)
        }
    }
    /// The devices and collections, this phone among them, in the user's
    /// order as the member keeps it (docs/apps.md, "What the member
    /// shows"), and whether the user changed it.
    @Published private(set) var arranged: [Arranged] = []
    @Published private(set) var customOrder = false
    /// Why this phone does not sync, as the member's view says, the reason
    /// that stops the most first; Home shows its diagnostics button while
    /// one stops or warns (docs/apps.md, "Why it does not sync").
    @Published private(set) var warnings: [WhyReason] = []
    /// One line about the last action, in plain words.
    @Published var message: String? {
        didSet { messageIn = nil }
    }

    /// How things stood at the first refresh after the message came, which
    /// already shows what its action changed: once they stand otherwise,
    /// refresh takes the message off the screen.
    private var messageIn: String?

    /// What a message may depend on: sync over the internet here.
    private var situation: String {
        away.map { "\($0.on)|\($0.status)" } ?? ""
    }
    /// The devices an action waits for, as the app's state says: their card
    /// says "Waiting for … to confirm" and sends nothing again meanwhile
    /// (docs/apps.md, "Waiting for a device"); the engine refuses a second
    /// action too.
    @Published private(set) var waiting: Set<String> = []

    /// Whether a device's card waits.
    func isWaiting(_ d: Computer) -> Bool { waiting.contains(d.id) }

    /// An action that waits for a device, as the app's state says it.
    struct Waiting: Equatable {
        let id: String
        /// It has a reverse this phone may send (DC15).
        let canCancel: Bool
        /// The person cancelled it; the engine sends the reverse (DC20).
        let cancelling: Bool
    }
    @Published private(set) var waitingFor: [String: Waiting] = [:]

    /// Cancels the action that waits for d (DC20): the waiting ends at
    /// once and the card says Cancelling… until the earlier state holds.
    func cancelWaiting(_ d: Computer) async {
        guard let w = waitingFor[d.id], w.canCancel, !w.cancelling else { return }
        do { try await group.cancelIntent(w.id) } catch { message = Self.describe(error) }
        await refresh()
    }
    /// The bug report to ask about in release mode ("Oops, something
    /// broke"); in debug mode a break shows whole in `message` instead.
    @Published private(set) var bug: BugReports.Offer?
    @Published private(set) var busy = false
    /// A remote invitation the user scanned, opened or pasted, which waits
    /// to be accepted or declined (docs/apps.md, Start).
    struct PendingInvite: Equatable, Identifiable {
        let text: String
        var id: String { text }
    }
    @Published var pendingInvite: PendingInvite?
    /// The invitation the join screen joins by, once accepted.
    @Published private(set) var joiningInvite: PendingInvite?
    /// The fingerprint this phone shows while it joins by an invitation.
    @Published private(set) var inviteFingerprint: String?
    @Published private(set) var isAdmin = true
    /// Whether this phone holds the group's root.
    @Published private(set) var isRoot = false
    /// The group's key level on the root phone; nil elsewhere.
    @Published private(set) var keyLevel: String?
    /// The member's notices about the group, newest first.
    @Published private(set) var notices: [Notice] = []
    /// A change of the group's root the person has not seen yet.
    @Published private(set) var rootChanged: RootChange?

    /// A change of the group's root, as the notice on every device shows
    /// it: the old and the new root's names, and the change's step.
    struct RootChange: Equatable, Sendable {
        var from: String
        var to: String
        var seq: UInt64
    }
    /// Why the last group is over for this phone (GroupController.over):
    /// Start says it, also after a restart, until the phone is in a group.
    @Published private(set) var over: String?

    /// Sync over the internet as Home shows it: nil without a group.
    struct Away: Equatable {
        var on: Bool
        var status: ServerLink.Status
        /// The last failure while it is still trying, in words.
        var error: String?
    }

    @Published private(set) var away: Away?

    /// An open remote invitation: its text, when it expires, and how to
    /// cancel it.
    struct Invitation {
        var text: String
        var expires: Date
        /// The text holds the secret path of the group's own server too.
        var ownServer: Bool
        var cancel: () -> Void
    }

    /// A remote invitation as Settings shows it: when it expires, the file
    /// to share, and the device waiting for the user's answer.
    struct Invite {
        /// The invitation's text, for its QR code.
        var text: String
        var expires: Date
        var file: URL
        var ownServer: Bool
        var request: Asking?
    }

    @Published private(set) var invite: Invite?
    /// How the last invitation ended, or why it did not open.
    @Published private(set) var inviteNote: String?
    private var invitation: Invitation?
    private var answer: CheckedContinuation<Bool, Never>?
    /// How long an invitation from the phone is valid: an hour, as cbb
    /// invite's default.
    static let inviteLifetime = 3600

    let group: GroupController
    private let defaults: UserDefaults
    /// The running app's model notifies of the group's events and tells the
    /// watch; the tests' and previews' do neither.
    private let notifies: Bool
    static let preparedKey = "prepared"

    /// nil means PendingGroup, made here because a default argument is
    /// evaluated outside the main actor.
    init(group: GroupController? = nil, defaults: UserDefaults = .standard, notifies: Bool = false) {
        let group = group ?? PendingGroup()
        self.group = group
        self.defaults = defaults
        self.notifies = notifies
        phase = group.hasGroup ? .home : .start
        over = group.over
        computers = group.computers
        devices = group.devices
        isAdmin = group.isAdmin
        loadTiles()
        // Each revision of the app's state reaches the screens; nothing asks
        // on a timer (docs/api.md, "The app's state").
        group.observe { [weak self] in Task { await self?.pull() } }
        if let live = group as? LiveGroup {
            live.onPanic = { [weak self] details in self?.broke(kind: "panic", name: "panic", details: details) }
            live.onReceived = { [weak self] r in self?.received = r }
            // Reports that waited for the network go now, and one that
            // waits for the person's answer is asked about.
            let bugs = self.bugs
            Task.detached {
                _ = try? bugs.send()
                let waiting = try? bugs.waiting()
                await MainActor.run { if waiting?.action == "ask", !Self.showsErrorDetails { self.bug = waiting } }
            }
        }
    }

    // MARK: Bug reports

    /// The bug reports, kept by the engine and posted with URLSession.
    nonisolated let bugs = BugReports(post: AppModel.postBug)

    /// Something broke: in debug mode `message` shows it whole; in release
    /// mode the core's report is offered (asked, sent by itself when the
    /// user allowed always, or not made again).
    /// `model` and `build` name another device's break, the watch's.
    func broke(kind: String, name: String, details: String, model: String? = nil, build: String? = nil) {
        log.error("\(kind, privacy: .public): \(details, privacy: .public)")
        let summary = String(localized: "Something in CBB broke. It started again.", bundle: .app)
        var i = BugReports.Input(kind: kind, name: name, message: "Something in CBB broke, and it started again.", details: details)
        i.build = build ?? Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        i.model = model ?? Self.machine
        #if arch(arm64)
        i.arch = "arm64"
        #else
        i.arch = "x86_64"
        #endif
        i.names = devices.map(\.name)
        let bugs = self.bugs
        Task.detached {
            let offer = try? bugs.file(i)
            await MainActor.run {
                if Self.showsErrorDetails {
                    self.message = summary + "\n\n" + details
                    return
                }
                switch offer?.action {
                case "ask": self.bug = offer
                // Allowed always: the engine queued it.
                case "send": Task.detached { _ = try? bugs.send() }
                default: self.message = summary
                }
            }
        }
    }

    /// The user allowed the report on screen, and maybe always; it goes in
    /// the background.
    func allowBug(always: Bool) {
        guard bug != nil else { return }
        bug = nil
        let bugs = self.bugs
        Task.detached {
            try? bugs.answer(allow: true, always: always)
            _ = try? bugs.send()
        }
    }

    /// The user cancelled the report: nothing goes.
    func cancelBug() {
        guard bug != nil else { return }
        bug = nil
        let bugs = self.bugs
        Task.detached { try? bugs.answer(allow: false) }
    }

    /// The device's model identifier, as iPhone17,1.
    nonisolated static var machine: String {
        var u = utsname()
        uname(&u)
        return withUnsafeBytes(of: &u.machine) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
    }

    /// Posts a report's body and waits for the server's answer; throws when
    /// it did not go.
    nonisolated static func postBug(_ url: String, _ body: Data) throws -> Data {
        guard let u = URL(string: url) else { throw URLError(.badURL) }
        var r = URLRequest(url: u, timeoutInterval: 20)
        r.httpMethod = "POST"
        r.setValue("application/json", forHTTPHeaderField: "Content-Type")
        r.httpBody = body
        let done = DispatchSemaphore(value: 0)
        nonisolated(unsafe) var result: Result<Data, Error> = .failure(URLError(.timedOut))
        URLSession.shared.dataTask(with: r) { data, response, error in
            if let error {
                result = .failure(error)
            } else if (response as? HTTPURLResponse)?.statusCode != 200 {
                result = .failure(URLError(.badServerResponse))
            } else {
                result = .success(data ?? Data())
            }
            done.signal()
        }.resume()
        done.wait()
        return try result.get()
    }

    /// At the first launch: makes this phone's own key, once.
    func prepare() {
        guard phase == .start, !defaults.bool(forKey: Self.preparedKey) else { return }
        do {
            try group.prepare()
            defaults.set(true, forKey: Self.preparedKey)
        } catch {
            message = Self.describe(error)
        }
    }

    /// Opens the screen that joins a group, always as a member.
    func startJoining() {
        message = nil
        joiningInvite = nil
        phase = .joining
    }

    /// Reads a remote invitation the user scanned, opened or pasted, for
    /// the screen that accepts or declines it; false with a message when it
    /// is none or the phone is in a group already. Any device joins by an
    /// invitation. It carries no expiry: the group refuses one whose time is over.
    func readInvitation(_ text: String) -> Bool {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard phase == .start else {
            message = String(localized: "This phone is in a group already. Leave it first to join another.", bundle: .app)
            return false
        }
        do {
            try group.readInvite(text)
            message = nil
            pendingInvite = PendingInvite(text: text)
            return true
        } catch let f as Engine.Failure where f.code == "join/not_invite" {
            let summary = String(localized: "This is not a CBB invitation.", bundle: .app)
            message = Self.showsErrorDetails ? summary + "\n\n" + f.message : summary
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// The user declined the invitation: nothing is sent.
    func declineInvitation() { pendingInvite = nil }

    /// The user accepted the invitation: the join screen joins by it.
    func acceptInvitation() {
        guard let p = pendingInvite else { return }
        pendingInvite = nil
        message = nil
        joiningInvite = p
        phase = .joining
    }

    /// Joins by the accepted invitation: shows the fingerprint for the
    /// inviting admin to compare, then goes Home once admitted. The join
    /// screen runs it as its task, so leaving the screen cancels it.
    func joinByInvite() async {
        guard let p = joiningInvite else { return }
        do {
            try await group.joinByInvite(p.text) { [weak self] fp in self?.inviteFingerprint = fp }
            computers = group.computers
            devices = group.devices
            isAdmin = group.isAdmin
            joiningInvite = nil
            phase = .home
            message = String(localized: "This phone is in the group. Over the internet it syncs through the group's server.", bundle: .app)
        } catch is CancellationError {
        } catch {
            message = Self.describe(error)
        }
        inviteFingerprint = nil
    }

    // MARK: A device that joins

    /// The recovery sheet of the group of 0.6 this phone just made, shown
    /// once until the person says it is kept.
    @Published var newSheet: RecoverySheet?
    /// The group was just made here: "+" is highlighted until its first
    /// press or until the app closes, and never again (CR6).
    @Published var highlightAdd = false
    /// How far a device that joins is, on this phone or through it, and the
    /// line that says what went wrong; joiningRun follows it.
    @Published private(set) var joining = Joining()
    @Published private(set) var joiningWhy: String?
    private(set) var joiningRun: JoiningRun?

    /// Adds a device to the group of this phone, or joins one, as `kind`
    /// says; `seen` gets each step. The screen runs it as its task, so leaving
    /// it leaves the joining. True once the device is in the group.
    ///
    /// Adding one on a phone without a group makes the group first; its
    /// recovery sheet shows over the screen. Such a phone goes Home only once
    /// the joining ends: Start shows the screen.
    func join(_ kind: Cbb_Api_V1_ProcessOpen.OneOf_Kind, seen: (@MainActor (Joining) -> Void)? = nil) async -> Bool {
        // The screen before this one still closes its process.
        while joiningRun != nil {
            if Task.isCancelled { return false }
            try? await Task.sleep(for: .milliseconds(50))
        }
        message = nil
        let adds = if case .addDevice = kind { true } else { false }
        let run = JoiningRun(ask: { [group] in try await group.joining($0) }, changed: { [weak self] j in
            self?.show(j)
            seen?(j)
        })
        joiningRun = run
        show(Joining())
        var made = false
        defer {
            joiningRun = nil
            if made, phase == .start { phase = .home }
        }
        do {
            if adds, !group.hasGroup {
                try await makeGroup()
                made = true
            }
            let ok = await run.run(kind)
            try await group.joiningEnded(joins: ok && !adds)
            guard ok, case let .done(name) = joining.step else {
                if !adds { await refresh() }
                return false
            }
            await refresh()
            if adds {
                message = String(localized: "\(name) joined the group.", bundle: .app)
            } else {
                // A member: the root makes it an admin later.
                isAdmin = group.isAdmin
                phase = .home
            }
            return true
        } catch {
            if !(error is CancellationError) {
                var j = Joining()
                (j.step, j.why) = (.over, error)
                show(j)
                seen?(j)
            }
            return false
        }
    }

    private func show(_ j: Joining) {
        joining = j
        // describe writes each one to the log.
        joiningWhy = j.why.map { Self.describe($0) }
    }

    /// A code this phone scanned that is of no use here.
    func passed(_ error: Error) -> String { Self.describe(error) }

    /// Restores the group with its recovery key, in no group: this
    /// phone becomes the main device, every device stays, and the app goes
    /// Home; false, with the message set, when it did not.
    func restoreGroup(_ recovery: RecoveryInput) async -> Bool {
        guard phase == .start, !busy else { return false }
        message = nil
        busy = true
        defer { busy = false }
        do {
            try await group.restoreGroup(recovery)
            await refresh()
            isAdmin = group.isAdmin
            phase = .home
            message = String(localized: "The group is restored: this phone is its main device, and every device stays. Remove a lost one from Home.", bundle: .app)
            return true
        } catch is CancellationError {
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// The code of a device that joins that a link opened (open), for Add a
    /// device, and the code of a group's main device, for the join screen.
    @Published var linkedJoiner: String?
    @Published var linkedMain: String?
    /// The files that wait here (Files.id) whose notification was pressed.
    @Published var pressedFiles: Data?

    /// A cbb:// link the system opened in the app (docs/apps.md, "Links"):
    /// an invitation goes to the screen that accepts it, the code of a
    /// group's main device to the join screen, that of a joining one to Add
    /// a device.
    func open(_ url: URL) {
        let text = url.absoluteString.trimmingCharacters(in: .whitespacesAndNewlines)
        if text.lowercased().hasPrefix("cbb://join#") {
            _ = readInvitation(text)
            return
        }
        switch Joining.code(text) {
        case let .pair(code)?:
            guard phase == .start else {
                message = String(localized: "This phone is in a group already. Leave it first to join another.", bundle: .app)
                return
            }
            linkedMain = code
        case let .joiner(code)?:
            guard !group.hasGroup || group.isRoot else {
                message = String(localized: "Add the device on the group's main device.", bundle: .app)
                return
            }
            linkedJoiner = code
        default: break
        }
    }

    /// Leaves the join screen without joining.
    func cancelJoin() {
        joiningInvite = nil
        inviteFingerprint = nil
        message = nil
        phase = .start
    }

    /// The one big button: the paste button hands over board; a button
    /// that is not one lets the app read the clipboard when it sends.
    /// secret sends a text as a secret (Send as a secret).
    @discardableResult
    func sync(board: Board? = nil, preview: Bool = true, secret: Bool = false) async -> Bool {
        busy = true
        defer { busy = false }
        var ok = false
        do {
            let result = try await group.sync(board: board, secret: secret)
            message = Self.said(preview ? result : result.withoutPreview)
            if let message { Island.flash(message) }
            feel(result == .nothingNew ? .warning : .success)
            ok = true
        } catch {
            message = Self.describe(error)
            feel(.error)
        }
        computers = group.computers
        return ok
    }

    /// What the button says it did: where a text went or came from, and
    /// that it is ready to paste.
    nonisolated static func said(_ result: SyncResult) -> String {
        switch result {
        case .sent(let to) where !to.isEmpty:
            let names = to.formatted(.list(type: .and))
            return String(localized: "Sent to \(names).", bundle: .app)
        case .sent:
            return String(localized: "Sent to the computers.", bundle: .app)
        case .fetched(let from?, let preview?):
            return String(localized: "Ready to paste: “\(preview)” from \(from).", bundle: .app)
        case .fetched(let from?, nil):
            return String(localized: "Ready to paste, from \(from).", bundle: .app)
        case .fetched:
            return String(localized: "Ready to paste.", bundle: .app)
        case .swapped:
            return String(localized: "Sent.", bundle: .app)
        case .nothingNew:
            return String(localized: "Nothing new to send or fetch.", bundle: .app)
        case .savedFiles(photos: true):
            return String(localized: "Saved in Photos.", bundle: .app)
        case .savedFiles:
            return String(localized: "Saved in Files, On My iPhone, CBB.", bundle: .app)
        }
    }

    /// A tap in the hand when the button is done, while the app is in front:
    /// iOS plays none for an app in the background, as for Back Tap.
    private func feel(_ kind: UINotificationFeedbackGenerator.FeedbackType) {
        guard UIApplication.shared.applicationState == .active else { return }
        UINotificationFeedbackGenerator().notificationOccurred(kind)
    }

    /// Whether the app reads the clipboard by itself as it comes to the
    /// front: the user chose so on the paste note (PasteNote), "allow", or
    /// not, "later"; nil before the note was shown.
    static let pasteChoiceKey = "PasteChoice"
    var readsClipboard: Bool { UserDefaults.standard.string(forKey: Self.pasteChoiceKey) == "allow" }

    /// iOS refused the app the clipboard, or the user chose not to let the
    /// app read it: Home offers the system's paste button instead.
    @Published private(set) var pasteRefused = false

    /// The app's opening, while sync is on: a copy made since the
    /// app last saw the clipboard goes out, when the user let the app read
    /// it; otherwise the group's copy comes in. It never swaps, and says
    /// only what it did.
    func opened() async {
        guard group.hasGroup else {
            secretPending = false
            return
        }
        // The long press on the icon chose Send as a secret: the button's
        // sync, its text as a secret, instead of the opening's.
        if secretPending {
            secretPending = false
            await sync(secret: true)
            return
        }
        guard syncOff == nil else { return }
        if !readsClipboard {
            pasteRefused = UserDefaults.standard.string(forKey: Self.pasteChoiceKey) != nil
        }
        do {
            if let result = try await group.opened(mayRead: readsClipboard) {
                if readsClipboard { pasteRefused = false }
                if result != .nothingNew {
                    message = Self.said(result)
                    if let message { Island.flash(message) }
                }
            }
        } catch is LiveGroup.ClipboardUnreadable {
            pasteRefused = true
        } catch {
            // No device connected yet, or the like: the next opening tries again.
        }
        computers = group.computers
    }

    /// Send as a secret, from the long press on the app's icon
    /// (QuickActions): the next opening syncs as the button does and sends
    /// the clipboard's text as a secret, which leaves no trace in the
    /// computers' clipboard history.
    var secretPending = false

    /// The last copy that came from another device: from which
    /// device, its text, empty for a secret, which Home does not show, and
    /// when its lifetime runs out, after which Home hides it.
    struct Received: Equatable, Sendable {
        var id: String
        var from: String
        var text: String
        var until: Date
    }

    /// The last received copy, which Home shows with Copy.
    @Published var received: Received?

    /// Takes the last received line away when its lifetime ran out.
    func receivedExpired(_ id: String) {
        if received?.id == id { received = nil }
    }

    /// Copy on Home's last received line.
    func copyReceived() async {
        guard let r = received else { return }
        received = nil
        do {
            if let result = try await group.copyReceived(r.id) {
                message = Self.said(result)
            }
        } catch {
            message = Self.describe(error)
        }
    }

    /// Asks iOS for the clipboard once, so that Settings, CBB lists "Paste
    /// from Other Apps", then opens Settings there.
    func askForClipboard() async {
        UserDefaults.standard.set("allow", forKey: Self.pasteChoiceKey)
        _ = await Task.detached { UIPasteboard.general.hasStrings ? UIPasteboard.general.string : nil }.value
        if let url = URL(string: UIApplication.openSettingsURLString) {
            await UIApplication.shared.open(url)
        }
    }

    /// The user chose not to let the app read the clipboard for now.
    func declineClipboard() {
        UserDefaults.standard.set("later", forKey: Self.pasteChoiceKey)
        pasteRefused = true
    }

    /// The gesture (Back Tap, the Action button, Siri, the Shortcuts app):
    /// the phone's clipboard and the group's copy change places at once,
    /// without waiting for the network, and the answer is only "Done.".
    /// What goes to the other devices goes behind the scenes: iOS gives the
    /// app about half a minute in the background (`deliverInBackground`),
    /// and what it does not get through by then goes at the next wake.
    func syncFromShortcut(text: String? = nil, progress: Progress? = nil) async -> String {
        defer { progress?.completedUnitCount = progress?.totalUnitCount ?? 0 }
        guard group.hasGroup else {
            await sync(board: text.map { Board(text: $0) }, preview: false)
            return message ?? ""
        }
        progress?.localizedDescription = String(localized: "Syncing…", bundle: .app)
        let ok = await sync(board: text.map { Board(text: $0) }, preview: false)
        deliverInBackground()
        // Siri and the Shortcuts app may speak or show the answer on the
        // lock screen: it names nothing of the copy.
        return ok ? String(localized: "Done.", bundle: .app) : (message ?? "")
    }

    /// Keeps the app running in the background for as long as iOS allows
    /// (about 30 seconds), so that the member reaches a computer and hands
    /// it the copy; it ends once a computer was connected for a moment, or
    /// when iOS calls time.
    func deliverInBackground(wait: Duration = .seconds(25), grace: Duration = .seconds(3)) {
        let clock = ContinuousClock()
        let start = clock.now
        let task = BackgroundTime(name: "deliver")
        Task { @MainActor in
            let connected = await group.waitConnected(timeoutMS: Self.milliseconds(wait))
            if connected { try? await Task.sleep(for: grace) }
            await refresh()
            log.info("gesture delivery: \(connected ? "connected" : "not connected", privacy: .public) after \(Self.milliseconds(clock.now - start)) ms")
            task.end()
        }
    }

    /// Hears of the group's events while iOS runs the app in the
    /// background for a moment (BackgroundRefresh): it waits up to wait for
    /// a computer to connect, then gives the records a moment to arrive.
    /// The clipboard stays as it is: iOS lets only the app in front read it.
    func refreshInBackground(wait: Duration = .seconds(20), records: Duration = .seconds(3)) async {
        group.backgroundPass(true)
        defer { group.backgroundPass(false) }
        guard group.hasGroup else { return }
        let connected = await group.waitConnected(timeoutMS: Self.milliseconds(wait))
        await refresh()
        guard connected else { return }
        try? await Task.sleep(for: records)
        await refresh()
    }

    /// A duration in whole milliseconds, as the engine takes a time limit.
    nonisolated static func milliseconds(_ d: Duration) -> UInt32 {
        let (s, atto) = d.components
        return UInt32(clamping: max(0, s) * 1000 + atto / 1_000_000_000_000_000)
    }

    /// Updates which computers are online.
    /// Why the phone does not sync (docs/apps.md, "Why it does not sync").
    func why() async -> [WhyReason] { await group.why() }

    func refresh() async {
        await group.refresh()
        await pull()
    }

    /// Takes what the group holds now into what the screens read. A value
    /// that did not change is not set again: setting it would draw again
    /// every view it feeds (the device list is built anew from the
    /// devices), and the screen would change under a person reading it,
    /// or a test reading its elements.
    private func pull() async {
        keep(\.waiting, group.pendingIDs)
        keep(\.waitingFor, group.pendingActions)
        keep(\.computers, group.computers)
        keep(\.devices, group.devices)
        // They change without the devices too, as when the group is closed.
        keep(\.warnings, tiles().map(Self.warned) ?? [])
        // The role, as the group's last state says it: at the start the
        // engine may not have told it yet, and a role changes later too.
        keep(\.isAdmin, group.isAdmin)
        keep(\.isRoot, group.isRoot)
        keep(\.over, group.over)
        if over != nil, phase == .home {
            log.notice("the group is over for this phone: back to Start")
            phase = .start
            message = nil
        }
        keep(\.notices, group.notices)
        keep(\.rootChanged, group.rootChanged)
        keep(\.keyLevel, group.keyLevel)
        let ttl = group.ttlMS
        keep(\.ttlMS, ttl.0)
        keep(\.secretTtlMS, ttl.1)
        await refreshAway()
        if message != nil {
            if let then = messageIn {
                if then != situation { message = nil }
            } else {
                messageIn = situation
            }
        }
        if notifies {
            Notifier.shared.observe(devices)
            WatchLink.shared.update(self)
        }
    }

    /// Sets the model's value at key to value only when it differs, so
    /// that nothing that watches it is told of a change that is none.
    private func keep<T: Equatable>(_ key: ReferenceWritableKeyPath<AppModel, T>, _ value: T) {
        if self[keyPath: key] != value { self[keyPath: key] = value }
    }

    private func refreshAway() async {
        guard let a = await group.awayStatus() else {
            keep(\.away, nil)
            return
        }
        // The last failure only while it is still trying; once connected it
        // is old news. The member logs each failure itself.
        let failing = a.status == .connecting ? a.error : nil
        if notifies { Notifier.shared.away(trying: a.on && failing != nil) }
        keep(\.away, Away(on: a.on, status: a.status, error: failing.map {
            Self.describe($0, summary: String(localized: "The server does not answer.", bundle: .app), log: false)
        }))
    }

    /// Opens a remote invitation for a device far away (docs/protocol.md,
    /// section 12), valid for an hour: Settings shares its file, and asks
    /// the user about the device that uses it.
    func openInvite() async {
        guard invite == nil else { return }
        do {
            let inv = try await group.invite(lifetime: Self.inviteLifetime, ask: { [weak self] req in
                await self?.ask(req) ?? false
            }, ended: { [weak self] r in self?.inviteEnded(r) })
            let file = try Self.inviteFile(inv.text)
            (invitation, invite, inviteNote) = (inv, Invite(text: inv.text, expires: inv.expires, file: file, ownServer: inv.ownServer), nil)
        } catch {
            inviteNote = Self.describe(error)
        }
    }

    /// The invitation as a file of one line, cbb.cbbinvite, as
    /// cbb pair -invite reads it; it goes when the invitation ends.
    private static func inviteFile(_ text: String) throws -> URL {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("invites", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("cbb.cbbinvite")
        try Data((text + "\n").utf8).write(to: url, options: [.atomic, .completeFileProtection])
        return url
    }

    /// Asks the user about a device that used the invitation, until they
    /// answer or the invitation ends.
    private func ask(_ req: Asking) async -> Bool {
        answer?.resume(returning: false)
        invite?.request = req
        let yes = await withTaskCancellationHandler {
            await withCheckedContinuation { answer = $0 }
        } onCancel: {
            Task { @MainActor [weak self] in self?.answer(false) }
        }
        invite?.request = nil
        return yes
    }

    /// The user's answer about the device that used the invitation.
    func answer(_ yes: Bool) {
        answer?.resume(returning: yes)
        answer = nil
    }

    /// Cancels the open invitation.
    func cancelInvite() { invitation?.cancel() }

    private func inviteEnded(_ r: Result<String, Error>) {
        if let f = invite?.file { try? FileManager.default.removeItem(at: f) }
        answer(false)
        (invite, invitation) = (nil, nil)
        switch r {
        case .success:
            inviteNote = String(localized: "The device joined the group; it appears in the list once it connects.", bundle: .app)
            Task { await refresh() }
        case .failure(let e):
            inviteNote = Self.describe(e)
        }
    }

    /// Turns sync over the internet on or off.
    func setAway(_ on: Bool) async {
        do {
            try await group.setInternet(on)
        } catch {
            // Home's globe stays as it was: it says why there.
            message = Self.describe(error)
        }
        await refreshAway()
    }

    /// Removes a device from the group.
    func remove(_ id: String) async {
        do {
            try await group.remove(id)
            message = String(localized: "Removed. The other devices refuse it from now on.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        computers = group.computers
        devices = group.devices
        isAdmin = group.isAdmin
    }

    /// The other devices for which the group ends when this phone closes it,
    /// which the engine named when it refused to leave; empty otherwise.
    /// LeaveButton asks about them.
    @Published var closesFor: [String] = []

    /// The key that closes the group is gone from this phone for good:
    /// LeaveButton asks whether to leave the group to the others.
    @Published var keysGone = false

    /// The group is closed and this phone still in it, so that the devices
    /// that were off learn it.
    var groupClosed: Bool { warnings.contains { $0.code == "group_closed" } }

    /// Leaving means closing the group: this phone is the main device of a
    /// group with other devices.
    var closes: Bool { isRoot && !groupClosed && devices.contains { !$0.isSelf } }

    /// What runs while a change of the whole screen runs, as "Leaving the
    /// group…": RootView shows it over everything instead of the old
    /// screen; nil otherwise.
    @Published private(set) var covering: String?

    /// Whether the person entered the app since it last came to the front;
    /// until then no screen shows (docs/scenario.md, "Entering the app").
    /// A phone with no passcode set has nothing to ask with, and enters
    /// at once.
    @Published private(set) var entered = false
    private var entering = false

    /// Whether the phone has anything to ask the entry with (a passcode,
    /// and with it a face or a finger): without, it enters at once and no
    /// cover shows meanwhile.
    var asksAtEntry: Bool {
        #if DEBUG
        // The UI tests have no one to pass the entry (docs/testing.md).
        if ProcessInfo.processInfo.arguments.contains("-noEntry") { return false }
        #endif
        return LAContext().canEvaluatePolicy(.deviceOwnerAuthentication, error: nil)
    }

    /// Asks for the entry; once passed, the opening's sync runs.
    func enter() async {
        guard !entered, !entering else { return }
        entering = true
        defer { entering = false }
        guard asksAtEntry else {
            entered = true
            await opened()
            return
        }
        if await group.enter() {
            entered = true
            await opened()
        }
    }

    /// The app went to the background: the next opening asks again.
    func leftForBackground() {
        entered = false
    }

    /// Takes this phone out of its group and goes back to the Start
    /// screen, with a new key of its own for the next group. True when it
    /// left. The main device of a group with other devices closes the group
    /// instead, after the person saw them (closesFor): true once it is
    /// closed, with the phone still in it. Where the key for that is gone,
    /// keysGone asks once more.
    func leave(_ how: Leaving = .leave) async -> Bool {
        busy = true
        covering = how == .close ? String(localized: "Closing the group…", bundle: .app) : String(localized: "Leaving the group…", bundle: .app)
        defer {
            busy = false
            covering = nil
        }
        closesFor = []
        keysGone = false
        let closed: Bool
        do {
            closed = try await group.leave(how)
        } catch let LiveGroup.Failure.rootLeaves(others) where how != .close {
            closesFor = others
            message = Self.describe(LiveGroup.Failure.rootLeaves(others))
            return false
        } catch {
            keysGone = how.keysGone(error)
            message = Self.describe(error)
            return false
        }
        if closed {
            message = String(localized: "The group is closed. Keep this device on until the others have all been on, then leave the group.", bundle: .app)
            await refresh()
            return true
        }
        PushSetup.shared.left()
        if notifies { Notifier.shared.forget() }
        do {
            try group.prepare()
        } catch {
            log.error("no new key after leaving: \(String(reflecting: error), privacy: .public)")
        }
        phase = .start
        message = nil
        await refresh()
        isAdmin = group.isAdmin
        if notifies { WatchLink.shared.update(self) }
        return true
    }

    /// Gives a device another name.
    func rename(_ id: String, to name: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.rename(id, to: name)
            message = String(localized: "Renamed. The other devices show the new name as soon as they hear of it.", bundle: .app)
        } catch let f as Engine.Failure where f.code == "api/args" {
            message = String(localized: "A name has 1 to 64 characters.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        computers = group.computers
        devices = group.devices
    }

    /// Hides a notice until something about it changes.
    func dismiss(notice: Notice) async {
        do {
            try await group.dismissNotice(notice.id)
        } catch {
            message = Self.describe(error)
        }
        notices = group.notices
    }

    /// The person saw the change of the group's root.
    func rootChangeSeen() {
        group.rootChangeSeen()
        rootChanged = nil
    }

    /// The person left the change of root without making it.
    func cancelChangeRoot() { group.cancelChangeRoot() }

    /// Who stays after moving the group's root to this phone; nil, with
    /// the message set, when the key does not fit or the member refuses.
    /// note gets what the person does with a YubiKey on USB meanwhile.
    func changePreview(_ recovery: RecoveryInput, leaveOut: [String],
                       note: @escaping @MainActor (String) -> Void = { _ in }) async -> ChangePreview? {
        do {
            return try await group.changePreview(recovery, leaveOut: leaveOut) {
                note(String(localized: "Touch the YubiKey when it blinks, and keep it plugged in until this message goes.", bundle: .app))
            }
        } catch {
            message = Self.describe(error)
            return nil
        }
    }

    /// Moves the group's root to this phone; true once it is the root.
    func changeRoot(_ recovery: RecoveryInput, leaveOut: [String]) async -> Bool {
        busy = true
        defer { busy = false }
        do {
            try await group.changeRoot(recovery, leaveOut: leaveOut)
            message = String(localized: "This phone is now the group's main device. The other devices hear of it as soon as they connect.", bundle: .app)
            await refresh()
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Takes an admin's rights back; the device stays in the group.
    func takeAdmin(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.takeAdmin(id)
            message = String(localized: "It is no admin any more: it stays in the group.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// Turns sync on or off on a connected computer, as an admin.
    func setSync(_ id: String, on: Bool) async {
        do {
            try await group.setMode(id, to: on ? "shared" : "own")
            message = String(localized: "Sync is set.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        await group.refresh()
        devices = group.devices
    }

    /// Turns sync on this phone on, or off for forMS milliseconds, 0 for
    /// until turned on again (design.md, "Sync on and off"). Off stops sync
    /// over the internet too, whose own switch keeps its position.
    func turnSync(_ on: Bool, forMS: Int64 = 0) {
        do {
            try group.setSync(on, forMS: forMS)
            message = on
                ? String(localized: "Sync is on: copies go to the group and come from it.", bundle: .app)
                : String(localized: "Sync is off: the clipboard is this phone's own.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
    }

    /// Mutes a device for the whole group, or unmutes it.
    func setMuted(_ id: String, _ on: Bool, forMS: Int64 = 0) async {
        do {
            try await group.setMuted(id, on, forMS: forMS)
            message = on ? String(localized: "The device is muted: its copies stay its own.", bundle: .app)
                : String(localized: "The device is unmuted.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        await group.refresh()
        devices = group.devices
    }

    /// Puts text where a computer's focus is; true when it did.
    @discardableResult
    func paste(_ id: String, text: String, method: String, enter: Bool, secret: Bool) async -> Bool {
        do {
            try await group.paste(id, text: text, method: method, enter: enter, secret: secret)
            message = String(localized: "Pasted.", bundle: .app)
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Pastes a picture or files where a computer's focus is; true when it did.
    @discardableResult
    func pasteMedia(_ id: String, parts: [Cbb_Api_V1_MediaPart], enter: Bool) async -> Bool {
        do {
            try await group.pasteMedia(id, parts: parts, enter: enter)
            message = String(localized: "Pasted.", bundle: .app)
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Runs a quick action on a device; true when it did.
    @discardableResult
    func runAction(_ id: String, name: String) async -> Bool {
        do {
            try await group.runAction(id, name: name)
            message = String(localized: "Done.", bundle: .app)
            return true
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Turns every quick action off on a device.
    func actionsOff(_ id: String) async {
        do {
            try await group.actionsOff(id)
            message = String(localized: "The quick actions are off there.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        await group.refresh()
        devices = group.devices
    }

    /// Adds the paired Apple Watch to the group with a key of its own
    /// (docs/protocol.md, section 10): the watch, whose app is open,
    /// makes the key in its Secure Enclave, and the root signs after
    /// Face ID. The watch is a member, which the root makes an admin as
    /// any device. With code, the nonce of the code the person scanned
    /// on a watch's Join a group screen: only the watch paired with
    /// this iPhone, showing that code, makes a key. True once the watch
    /// is in the group.
    @discardableResult
    func addWatch(code: String? = nil) async -> Bool {
        watchNote = nil
        defer { watchNote = message }
        do {
            let request = try await WatchLink.shared.keyRequest(code: code)
            let admission = try await group.addWatch(request)
            try await WatchLink.shared.admit(admission)
            devices = group.devices
            // One step for the person: the watch approves this iPhone's
            // actions from now on, as the switch below says.
            if isAdmin, group.keyHasPassword, !group.watchActsNear {
                do {
                    try await WatchLink.shared.handPassword(true, self)
                } catch {
                    message = String(localized: "The watch is in your group. Turn on Approve with Apple Watch in Settings when it is near.", bundle: .app)
                    log.error("watch: no password after adding it: \(String(reflecting: error), privacy: .public)")
                    devices = group.devices
                    return true
                }
                message = String(localized: "The watch is in your group and approves this iPhone's actions.", bundle: .app)
            } else {
                message = String(localized: "The watch is in your group.", bundle: .app)
            }
            return true
        } catch WatchLink.Failure.notThisWatch {
            message = Self.describe(WatchLink.Failure.notThisWatch,
                                    summary: String(localized: "Only the iPhone this watch is paired with can add it.", bundle: .app))
        } catch WatchLink.Failure.notReachable {
            message = Self.describe(WatchLink.Failure.notReachable,
                                    summary: String(localized: "Open CBB on the watch, then try again.", bundle: .app))
        } catch WatchLink.Failure.notProtected {
            message = String(localized: "The watch needs a passcode and wrist detection, and must be on your wrist. Turn them on in the Watch app on this iPhone.", bundle: .app)
        } catch WatchLink.Failure.noSecureEnclave {
            message = Self.describe(WatchLink.Failure.noSecureEnclave, summary: String(localized: "This watch cannot keep a key in its Secure Enclave.", bundle: .app))
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
        return false
    }

    /// True while the phone waits for the watch to take or forget the
    /// password: Settings says so under the switch.
    @Published private(set) var watchWaiting = false
    /// What adding the watch or its switch said last: Settings shows it
    /// under them, where the person looks, as well as at the top.
    @Published var watchNote: String?

    /// Lets the paired watch approve this phone's actions, or stops it
    /// (Settings, Apple Watch, "Approve with Apple Watch"): the watch
    /// keeps the password of this phone's group key, handed after
    /// Face ID, or forgets it.
    func watchApproves(_ on: Bool) async {
        watchWaiting = true
        defer { watchWaiting = false }
        do {
            try await WatchLink.shared.handPassword(on, self)
            message = on ? String(localized: "Your Apple Watch approves this iPhone's actions now.", bundle: .app) : nil
        } catch WatchLink.Failure.notReachable {
            message = Self.describe(WatchLink.Failure.notReachable, summary: on
                ? String(localized: "Open CBB on the watch, then try again.", bundle: .app)
                : String(localized: "This iPhone no longer takes the watch's approvals. Open CBB on the watch so that it forgets the password.", bundle: .app))
        } catch {
            message = Self.describe(error)
        }
        watchNote = message
        devices = group.devices
    }

    /// Whether a YubiKey is plugged into the USB-C port now (CryptoTokenKit).
    func yubiKeyPlugged() async -> Bool { await YubiKeyUsb.pluggedSlot() != nil }

    /// Seals the recovery key of the group just made onto a YubiKey
    /// plugged in or held to the phone (CryptoTokenKit or Core NFC;
    /// docs/protocol.md, "The recovery key on a YubiKey"), after its
    /// PIN, into the first empty retired slot named for the group. Sealing
    /// needs no touch. True once the card holds it.
    func sealOnCard(pin: String) async -> Bool {
        guard !busy else { return false }
        busy = true
        defer { busy = false }
        do {
            try await group.sealOnCard(pin: pin) {
                self.message = String(localized: "Writing to the YubiKey. Keep it plugged in until it is done.", bundle: .app)
            }
            message = String(localized: "The recovery key is on the YubiKey. The YubiKey and the sheet hold the same key: keep both, in different places.", bundle: .app)
            log.info("yubikey: the recovery key is sealed")
            return true
        } catch is CancellationError {
            return false
        } catch {
            message = Self.describe(error)
            return false
        }
    }

    /// Start's Create a group: makes the group and shows its recovery
    /// sheet; the phone goes Home once the sheet is kept, and Add a device
    /// is a button there (docs/apps.md, Start).
    func createGroup() async {
        guard !group.hasGroup, !busy else { return }
        message = nil
        do {
            try await makeGroup()
            phase = .home
            highlightAdd = true
        } catch is CancellationError {
        } catch {
            message = Self.describe(error)
        }
    }

    /// Makes a group and shows its recovery sheet; returns once the person
    /// is done with the sheet and the phone is in the group.
    private func makeGroup() async throws {
        busy = true
        do {
            newSheet = try await group.newGroup()
            busy = false
        } catch {
            busy = false
            throw error
        }
        try await withCheckedThrowingContinuation { sheetGone = $0 }
        await refresh()
        isAdmin = group.isAdmin
    }

    /// What waits until the recovery sheet goes, with the group made or not.
    private var sheetGone: CheckedContinuation<Void, any Error>?

    /// The person kept the recovery sheet of the group being made, or with
    /// kept false goes on without one, and the group's making ends. The sheet
    /// stays after an error, since no group was made and the answer can be
    /// given again; unless the engine started again meanwhile, when the key
    /// on the sheet is no group's.
    func sheetKept(_ kept: Bool) async {
        guard !busy else { return }
        busy = true
        defer { busy = false }
        message = nil
        do {
            try await group.sheetKept(kept)
        } catch let f as Engine.Failure where f.code == "process/unknown" {
            newSheet = nil
            sheetGone?.resume(throwing: f)
            sheetGone = nil
            return
        } catch {
            message = Self.describe(error)
            return
        }
        newSheet = nil
        sheetGone?.resume()
        sheetGone = nil
    }

    /// How long a copy and a secret live, in milliseconds.
    @Published private(set) var ttlMS = Records.defaultTtlMS
    @Published private(set) var secretTtlMS = Records.defaultSecretTtlMS

    /// Sets how long a copy (ms) or a secret (secretMS) lives, the other
    /// nil to keep it.
    func setTtl(ms: Int64?, secretMS: Int64?) async {
        do {
            try await group.setTtl(ms: ms, secretMS: secretMS)
            message = String(localized: "Saved. Every device of the group follows it.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        (ttlMS, secretTtlMS) = group.ttlMS
    }

    /// Requires attestation of the root's and admins' keys, or not.
    func setKeyLevel(_ level: String) async {
        do {
            try await group.setKeyLevel(level)
            message = String(localized: "Saved. Every device of the group follows it.", bundle: .app)
        } catch LiveGroup.Failure.belowKeyLevel {
            message = String(localized: "This phone's own key is not proven, so the group cannot ask for proven keys yet.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        keyLevel = group.keyLevel
    }

    /// Makes a computer an admin.
    func makeAdmin(_ id: String) async {
        guard !waiting.contains(id) else { return }
        do {
            try await group.makeAdmin(id)
            message = String(localized: "It is an admin now: it can start adding devices, and you confirm each one on the main device.", bundle: .app)
        } catch {
            message = Self.describe(error)
        }
        devices = group.devices
        keyLevel = group.keyLevel
    }

    /// A tile below this phone's: a device, or a collection with its
    /// devices as the group lists them.
    enum Arranged: Identifiable, Equatable {
        case device(Computer)
        case collection(Arrangement.Collection, [Computer])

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

    /// The collection with the ID, as Home shows it.
    func collection(_ id: String) -> (Arrangement.Collection, [Computer])? {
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

    /// The member's tiles; nil in no group, or when the engine refuses
    /// them. A refusal is logged once until it changes, as the screens ask
    /// at every change of the group.
    private func tiles() -> Arrangement.View<String>? {
        guard group.hasGroup else { return nil }
        do {
            let v = try group.view(nil)
            tilesRefused = nil
            return v
        } catch {
            let why = String(reflecting: error)
            if why != tilesRefused { log.error("the engine gives no tiles: \(why, privacy: .public)") }
            tilesRefused = why
            return nil
        }
    }

    private var tilesRefused: String?

    /// Draws the member's tiles for the devices the group lists: the
    /// group's order, this phone first, while no member answers.
    private func loadTiles() {
        guard let v = tiles() else {
            arranged = (devices.filter(\.isSelf) + devices.filter { !$0.isSelf }).map { .device($0) }
            customOrder = false
            warnings = []
            return
        }
        show(v)
    }

    /// Shows the member's view: its tiles, each device as the group lists it.
    private func show(_ v: Arrangement.View<String>) {
        let byID = Dictionary(devices.map { ($0.id, $0) }, uniquingKeysWith: { a, _ in a })
        arranged = v.tiles.compactMap { t in
            switch t {
            case .device(let id): byID[id].map { .device($0) }
            case let .collection(id, name, ds):
                .collection(Arrangement.Collection(id: id, name: name, devices: ds), ds.compactMap { byID[$0] })
            }
        }
        customOrder = v.custom
        warnings = Self.warned(v)
    }

    /// What of the member's view stops or warns.
    private nonisolated static func warned(_ v: Arrangement.View<String>) -> [WhyReason] {
        v.warnings.filter { $0.level != "info" }
    }

    /// Makes a change to the tiles, which the member keeps; one that does
    /// not fit leaves them as they were and says so.
    @discardableResult
    func arrange(_ op: Arrangement.Op) -> Bool {
        do {
            guard let v = try group.view(op) else { return false }
            show(v)
            return true
        } catch {
            message = Self.describe(error, summary: String(localized: "The tiles stay as they were: that change does not fit.", bundle: .app))
            return false
        }
    }

    /// Makes a collection of the devices and returns its ID; nil when it
    /// does not fit (a name too long, too many collections).
    func newCollection(_ name: String, devices ids: [String]) -> String? {
        let before = Set(collectionIDs)
        guard arrange(.new(name: name, devices: ids)) else { return nil }
        return collectionIDs.first { !before.contains($0) }
    }

    private var collectionIDs: [String] {
        arranged.compactMap { item -> String? in
            guard case let .collection(c, _) = item else { return nil }
            return c.id
        }
    }

    /// Whether a message names the error underneath, to find out what
    /// failed: on in debug builds, off in release ones, and either way the
    /// ShowErrorDetails default when it is set (in Xcode, the launch
    /// argument -ShowErrorDetails YES or NO).
    nonisolated static var showsErrorDetails: Bool {
        // bool(forKey:) reads YES and NO given as text too, as the launch
        // argument gives them.
        if UserDefaults.standard.object(forKey: "ShowErrorDetails") != nil { return UserDefaults.standard.bool(forKey: "ShowErrorDetails") }
        #if DEBUG
        return true
        #else
        return false
        #endif
    }

    /// The message for an error, with the error itself below it when
    /// details is set. The error is logged either way.
    static func describe(_ error: Error, details: Bool = showsErrorDetails, summary given: String? = nil, log logs: Bool = true) -> String {
        let text = given ?? summary(error), detail = String(reflecting: error)
        if logs { log.error("\(text, privacy: .public) \(detail, privacy: .public)") }
        return details ? text + "\n\n" + detail : text
    }

    /// What to do about a command a device refused, by the catalogue's
    /// word (docs/reference/errors.md, "Refused commands"); the device's own
    /// text goes to the log and the error details.
    static func refusal(_ why: String, on device: String) -> String {
        let d = device.isEmpty ? String(localized: "The device", bundle: .app) : device
        switch why {
        case "paste_off": return String(localized: "Remote paste is off on \(d). Turn it on there: Settings, Advanced, Paste from other devices.", bundle: .app)
        case "enter_off": return String(localized: "\(d) does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices.", bundle: .app)
        case "console_off": return String(localized: "Only a text console is open on \(d), and pasting into consoles is off there.", bundle: .app)
        case "app_closed": return String(localized: "Open the CBB app on \(d). On a Mac, also allow it in System Settings, Privacy & Security, Accessibility.", bundle: .app)
        case "no_target", "no_user": return String(localized: "Nothing on \(d) can paste now: no one is signed in, or CBB does not run there.", bundle: .app)
        case "locked": return String(localized: "\(d) is locked, or no one is at it. Unlock it and try again.", bundle: .app)
        case "busy", "late": return String(localized: "\(d) did not answer in time. Try again.", bundle: .app)
        case "too_many": return String(localized: "Too many at once for \(d). Wait a moment and try again.", bundle: .app)
        case "copy_missing": return String(localized: "The images or files did not reach \(d). Try again.", bundle: .app)
        case "action_off": return String(localized: "This quick action is off on \(d). Its user turns it on there.", bundle: .app)
        case "action_missing": return String(localized: "\(d) has no such quick action.", bundle: .app)
        case "action_not_for_you": return String(localized: "\(d) runs this quick action only for other devices.", bundle: .app)
        case "action_key_in_file": return String(localized: "\(d) runs this quick action only for devices whose keys are in hardware.", bundle: .app)
        case "no_files": return String(localized: "\(d) does not take files.", bundle: .app)
        case "too_large": return String(localized: "That is more than \(d) takes at once. Send less.", bundle: .app)
        case "no_room": return String(localized: "\(d) has no room for more files: those that came before are not taken yet.", bundle: .app)
        case "sync_off": return String(localized: "Sync is off on \(d). Turn it on there and try again.", bundle: .app)
        case "no_command": return String(localized: "\(d) does not have this command.", bundle: .app)
        case "no_answer": return String(localized: "No answer from \(d). It may have done it: look before you try again.", bundle: .app)
        default: return String(localized: "\(d) refused it.", bundle: .app)
        }
    }

    private static func summary(_ error: Error) -> String {
        if let f = error as? PendingGroup.Failure {
            switch f {
            case .notReady: return String(localized: "Adding a computer is not ready yet.", bundle: .app)
            case .noComputers: return String(localized: "No computers connected.", bundle: .app)
            case .mediaToOneDevice: return String(localized: "Images and files go to one device: open the device in CBB and send them there.", bundle: .app)
            }
        }
        if let f = error as? LiveGroup.Failure {
            switch f {
            case .noNetwork: return String(localized: "Connect this phone to the same local network as your computers, then try again.", bundle: .app)
            case .timedOut: return String(localized: "No phone scanned the code in five minutes. Try again.", bundle: .app)
            case .notAdmin: return String(localized: "Only the main device or an admin can do this.", bundle: .app)
            case .notRoot: return String(localized: "Only the group's main device can do this.", bundle: .app)
            case .noGroup:
                return String(localized: "This phone is in no group, so there is nothing to leave.", bundle: .app)
            case .notConnected: return String(localized: "The computer is not connected to this phone. Try again when it shows online.", bundle: .app)
            case .muted: return String(localized: "This device is muted: its copies do not reach the group.", bundle: .app)
            case .belowKeyLevel:
                return String(localized: "This phone's own key is not proven, so the group cannot ask for proven keys yet.", bundle: .app)
            case .rootLeaves:
                return String(localized: "This is the group's main device: close the group instead of leaving it.", bundle: .app)
            default: break
            }
        }
        if (error as? LAError)?.code == .userCancel {
            return String(localized: "You did not confirm it, so nothing changed.", bundle: .app)
        }
        if let f = error as? RecoveryCard.Failure {
            let shown: String
            switch f.kind {
            case .wrongPIN: shown = String(localized: "Wrong PIN. Tries left before the YubiKey blocks it: \(f.left).", bundle: .app)
            case .blocked: shown = String(localized: "The YubiKey's PIN is blocked. Unblock it with its PUK in Yubico Authenticator, then try again.", bundle: .app)
            case .oldFirmware: shown = String(localized: "This YubiKey is older than firmware 5.3, which the recovery key needs. Use the printed sheet instead.", bundle: .app)
            case .noKey: shown = String(localized: "This YubiKey holds no recovery key.", bundle: .app)
            case .holdsOne: shown = String(localized: "This YubiKey holds this group's recovery key already.", bundle: .app)
            case .noFreeSlot: shown = String(localized: "Every place for keys on this YubiKey is in use. Use another YubiKey or the sheet.", bundle: .app)
            case .twoSlots: shown = String(localized: "This YubiKey holds two recovery keys for this group. Use the sheet instead.", bundle: .app)
            case .managementKey: shown = String(localized: "The app cannot use this YubiKey's management key. Use the printed sheet instead.", bundle: .app)
            case .card: shown = String(localized: "The YubiKey did not answer as expected. Hold it still to the phone and try again.", bundle: .app)
            }
            return Self.showsErrorDetails ? shown + "\n\n" + f.description : shown
        }
        if let f = error as? YubiKeyNfc.Failure {
            switch f {
            case .unavailable: return String(localized: "This iPhone cannot read a YubiKey over NFC. Plug the YubiKey into the USB-C port, or use the printed sheet.", bundle: .app)
            case .noCard: return String(localized: "No YubiKey was held to the phone or plugged in. Try again.", bundle: .app)
            }
        }
        if let r = error as? LiveGroup.CommandRefused {
            return refusal(r.why, on: r.device)
        }
        if error is LiveGroup.FilesCutOff {
            return String(localized: "Not sent: CBB was not on the screen, and iOS stops a large transfer then. Send the files again, and keep CBB open until they are there.", bundle: .app)
        }
        if error is Gallery.NotAllowed {
            return String(localized: "CBB may not add to Photos. Allow it in the Settings app, or save to Files.", bundle: .app)
        }
        if let f = error as? FileTree.Failure {
            switch f {
            case .nothing: return String(localized: "There are no files to send.", bundle: .app)
            case .tooLarge: return String(localized: "The files are larger than 1 GB together.", bundle: .app)
            case .tooMany: return String(localized: "These are more than 10,000 files. Send fewer at once.", bundle: .app)
            case .longPath: return String(localized: "The names of the files and folders are too long.", bundle: .app)
            case .unread: return String(localized: "The files could not be read. Try again.", bundle: .app)
            }
        }
        if let f = error as? Engine.Failure {
            if f.code == "join/not_invite" { return String(localized: "This is not a CBB invitation.", bundle: .app) }
            if f.code == "rights/not_root" { return String(localized: "Only the group's main device can do this.", bundle: .app) }
            if f.code == "rights/admins" { return String(localized: "The group has 16 admins, and it can have no more.", bundle: .app) }
            if f.code.hasPrefix("rights/") { return String(localized: "Only the main device or an admin can do this.", bundle: .app) }
            if f.code == "group/refused" {
                // An admin action the group's rules do not allow now: said
                // as such, the rule's own words in the details.
                return String(localized: "The group does not allow this now.", bundle: .app)
            }
            // Not built on the bus, or not written in CBB (docs/bus.md, "Not
            // built"): said as such, never as another device's refusal.
            if f.code == "bus/not_built" || f.code == "engine/not_written" {
                return String(localized: "CBB cannot do this yet.", bundle: .app)
            }
            switch f.code {
            case "commands/not_done": return String(localized: "The device is not connected. Try again when it shows as connected.", bundle: .app)
            case "clip/too_long": return String(localized: "This text is too long.", bundle: .app)
            case "clip/over_limit": return String(localized: "Not sent: this text is too large for the free server. More goes through a server of your own.", bundle: .app)
            case "clip/no_files": return String(localized: "Not sent: images and files do not go through the free server. They go inside one network or through a server of your own.", bundle: .app)
            case "clip/files": return String(localized: "The files could not be read. Try again.", bundle: .app)
            case "clip/gone": return String(localized: "These files are no longer on this device.", bundle: .app)
            case "records/newer": return String(localized: "A newer version of CBB saved this group. Update CBB on this device.", bundle: .app)
            case "records/older": return String(localized: "An earlier version of CBB made this group.", bundle: .app)
            case "records/key_lost": return String(localized: "This device's security chip does not have the key to its group.", bundle: .app)
            case "records/damaged", "bus/broken_record": return String(localized: "The saved group of this device is damaged. Leave the group here, then join again.", bundle: .app)
            case "records/full": return String(localized: "This device's storage is full. Free up some space, then try again. If that does not help, restart this device.", bundle: .app)
            case "join/not_code": return String(localized: "This is not a code of CBB.", bundle: .app)
            case "join/newer": return String(localized: "This code is of a newer version of CBB. Update CBB on this device.", bundle: .app)
            case "join/digits": return String(localized: "These are not the digits of a new device. Type all that it shows.", bundle: .app)
            case "join/own_code": return String(localized: "This is the code of a new device. Scan it with a device that is in the group.", bundle: .app)
            case "join/group_code": return String(localized: "This is the code of a group. Scan it with the new device.", bundle: .app)
            case "join/digits_wrong": return String(localized: "Other digits were typed on the main device. Show new digits here.", bundle: .app)
            case "join/digits_late": return String(localized: "These digits are over. Show new digits here.", bundle: .app)
            case "join/digits_tried": return String(localized: "Wrong digits were typed too often. Show new digits here.", bundle: .app)
            case "join/wrong_digits": return String(localized: "These are not the digits of the new device. Show new digits on it, and type them here.", bundle: .app)
            case "join/refused": return String(localized: "The person at the main device did not let this device in.", bundle: .app)
            case "join/invite_over": return String(localized: "This invitation is no longer valid. Ask for a new one.", bundle: .app)
            case "join/invite_late": return String(localized: "The time of this invitation is over. Ask for a new one.", bundle: .app)
            case "join/invite_used": return String(localized: "Another device used this invitation first. Tell the person who invited you, and ask for a new one.", bundle: .app)
            case "join/invite_refused": return String(localized: "The device was not let in, and the invitation is no longer valid. Make a new one.", bundle: .app)
            case "join/invite_ended": return String(localized: "The invitation is no longer valid: this device uses another server now, or none. Make a new one.", bundle: .app)
            case "away/off": return String(localized: "Sync over the internet is off on this device. Turn it on to invite from another network.", bundle: .app)
            case "away/not_yet": return String(localized: "This device has not reached the group's server yet. Try again in a moment.", bundle: .app)
            case "server/another": return String(localized: "Another server answered in place of the group's. Try again from another network.", bundle: .app)
            case "server/old_http": return String(localized: "The server does not support HTTP/2. If it is your own, turn on HTTP/2 in the web server in front of it.", bundle: .app)
            case "server/full", "share/full", "mailbox/full", "mailbox/busy": return String(localized: "The group's server has no room now. Try again later.", bundle: .app)
            case let c where c.hasPrefix("server/"): return String(localized: "The group's server did not answer. Check that this device is online, then try again.", bundle: .app)
            case "join/lost": return String(localized: "The main device is out of reach. Add this device once more.", bundle: .app)
            case "join/no_answer": return String(localized: "The main device did not answer. Show a new code on it, then try again.", bundle: .app)
            case "join/late": return String(localized: "No device joined in time. Add the device again.", bundle: .app)
            case "join/tried": return String(localized: "The code was wrong too often. Add the device again.", bundle: .app)
            case "join/not_saved": return String(localized: "This device could not save the request of the new one. Check its disk, then add the device again.", bundle: .app)
            case "join/unfinished": return String(localized: "The device is in the group, but it did not get all it needs. Remove it, and add it again.", bundle: .app)
            case "join/no_network": return String(localized: "This device is on no local network where others reach it. Connect it to the network of the other device.", bundle: .app)
            case "process/unknown", "process/closed": return String(localized: "This was not finished. Start it again.", bundle: .app)
            case "records/key", "owner/chip": return String(localized: "This phone's security chip did not answer. Try again.", bundle: .app)
            case "admins/chip_key": return String(localized: "The owner key is in the security chip of this device, so you confirm each device yourself.", bundle: .app)
            case "owner/asking": return String(localized: "Another change of the group waits for your confirmation.", bundle: .app)
            case "owner/declined": return String(localized: "You did not confirm it, so nothing changed.", bundle: .app)
            case "group/keys": return String(localized: "This device keeps its keys in a file, so it cannot make a group.", bundle: .app)
            case "group/already": return String(localized: "This device is already in a group.", bundle: .app)
            case "group/settings_full": return String(localized: "The group has no room for another device.", bundle: .app)
            case "group/closed": return String(localized: "The group is closed.", bundle: .app)
            case "group/unfinished": return String(localized: "The change is not saved yet. CBB will finish it by itself.", bundle: .app)
            case "group/none": return String(localized: "This device is in no group.", bundle: .app)
            case "away/consent": return String(localized: "Allow sync over the internet first.", bundle: .app)
            default: break
            }
            // The engine cannot do it on this phone (engine/unavailable):
            // said as such, never as a network fault.
            if f.error.kind == .unavailable { return String(localized: "This phone cannot do this yet.", bundle: .app) }
        }
        if let f = error as? Content.Failure, case .tooLarge = f {
            return String(localized: "This image is larger than 100 MB, so it stays on the computer.", bundle: .app)
        }
        if let f = error as? Content.Failure, f == .unread {
            return String(localized: "This copy was not sealed to this phone, so it cannot be read here. Copy it again on that device.", bundle: .app)
        }
        if error is Content.Failure {
            return String(localized: "Could not get the image from the computers. Copy it there again, then try again.", bundle: .app)
        }
        if error is LiveGroup.ClipboardUnreadable {
            return String(localized: "The clipboard holds something CBB does not send from the clipboard, so it was left as it is. Copy a text, or open a device in CBB to send it images and files.", bundle: .app)
        }
        if error is LiveGroup.Failure {
            return String(localized: "Could not reach the computer. Is it on the same network as this phone, and does its firewall let CBB in?", bundle: .app)
        }
        return String(localized: "Something went wrong. Try again.", bundle: .app)
    }
}

/// Stands in for the group in previews and tests: no group, no computers.
@MainActor
final class PendingGroup: GroupController {
    enum Failure: Error { case notReady, noComputers, mediaToOneDevice }
    var hasGroup: Bool { false }
    var isAdmin: Bool { true }
    var computers: [AppModel.Computer] { [] }
    var devices: [AppModel.Computer] { [] }
    func prepare() throws {}
    func remove(_ id: String) async throws {}
    func makeAdmin(_ id: String) async throws {}
    func sync(board: AppModel.Board?, secret: Bool) async throws -> AppModel.SyncResult { throw Failure.noComputers }
    func refresh() async {}
}
