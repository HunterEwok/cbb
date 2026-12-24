// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import SwiftUI

/// What the group's records stop and what ends it, from cbb status: the
/// stop and each conflict (docs/protocol.md, section 10). On the group's root it offers what ends each:
/// cbb resolve for two histories, removing an admin for the others.
struct GroupAlerts: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette

    private var lines: [Line] { Self.lines(model.status) }

    var body: some View {
        if !lines.isEmpty {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                ForEach(lines) { line in
                    Label { Text(verbatim: line.text) } icon: { Image(systemName: "exclamationmark.triangle") }
                        .foregroundStyle(palette.danger)
                    if line.unmute {
                        if model.isAdmin, let me = model.this {
                            Button { Task { await model.unmute(me.id) } } label: { Text("Unmute") }
                                .disabled(model.busy)
                        } else {
                            Text("An admin of the group ends it.").font(.callout).foregroundStyle(palette.textDim)
                        }
                    } else if model.isRoot {
                        HStack {
                            if line.resolve {
                                Button { Task { await model.resolve() } } label: { Text("Void both histories") }
                            }
                            ForEach(line.remove, id: \.self) { signer in
                                if let id = signer.id {
                                    Button(role: .destructive) { Task { await model.remove(id) } } label: { Text("Remove \(signer.name)") }
                                }
                            }
                        }
                        .disabled(model.busy)
                    } else if line.resolve || !line.remove.isEmpty {
                        Text("The group's main device decides.").font(.callout).foregroundStyle(palette.textDim)
                    }
                }
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
        }
    }

    /// An alert: its sentence, whether cbb resolve ends it, and the devices
    /// whose removal does.
    struct Line: Identifiable {
        var text: String
        var resolve = false
        var remove: [Conflict.Signer] = []
        /// An admin's mute of this Mac, which an admin ends.
        var unmute = false
        var id: String { text }
    }

    static func lines(_ st: Status?) -> [Line] {
        guard let st else { return [] }
        var out: [Line] = []
        switch st.stop {
        case .full:
            out.append(Line(text: String(localized: "The group is stopped: its devices exchange only their records, no clipboard, until the group's main device decides.")))
        case .secrets:
            out.append(Line(text: String(localized: "The group sends no secrets until its owner decides.")))
        default:
            break
        }
        for c in st.conflicts {
            let names = c.signers.map(\.name)
            let who = names.isEmpty ? String(localized: "devices unknown here") : ListFormatter.localizedString(byJoining: names)
            switch c.kind {
            case "two_histories":
                out.append(Line(text: String(localized: "\(who) signed two histories with one key, as a stolen key or a restore from a backup would."), resolve: true))
            case "admins":
                out.append(Line(text: String(localized: "Admins removed or froze each other without seeing it: \(who). The main device removes one of them."), remove: c.signers))
            default:
                break
            }
        }
        if st.muted {
            if let until = MacModel.date(ms: st.mutedUntilMS) {
                out.append(Line(text: String(localized: "This device is muted until \(until.formatted(date: .abbreviated, time: .shortened)): its copies do not reach the group."), unmute: true))
            } else {
                out.append(Line(text: String(localized: "This device is muted: its copies do not reach the group."), unmute: true))
            }
        }
        if st.newer > 0 {
            let n = st.newer
            out.append(Line(text: String(localized: "The group holds \(n) records of a later version: update CBB to read them.")))
        }
        return out
    }
}

/// The member's notices about the group (docs/apps.md, "Notices"), as the
/// phones show them: one at a time, in a sentence, each with a close
/// button; a notice the person closed never shows again on this device.
struct GroupNotices: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @AppStorage(NoticesClosed.key) private var closed = ""
    /// "This wasn't me" on the notice that the main device changed (NT2).
    @State private var notMe = false
    @State private var leaving = false

    var body: some View {
        let names = Dictionary(model.devices.map { ($0.id, $0.name) }, uniquingKeysWith: { a, _ in a })
        let shown = (model.status?.notices ?? [])
            .filter { !NoticesClosed.has($0.id, in: closed) }
            .compactMap { n in Self.text(n, names: names).map { Shown(notice: n, text: $0) } }
            .prefix(1)
        if !shown.isEmpty {
            VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                ForEach(shown) { s in
                    HStack(alignment: .firstTextBaseline) {
                        Label { Text(verbatim: s.text).fixedSize(horizontal: false, vertical: true) } icon: { Image(systemName: "info.circle") }
                            .foregroundStyle(palette.text)
                        Spacer()
                        if s.notice.kind == "root_changed" {
                            Button(role: .destructive) { notMe = true } label: { Text("This wasn't me") }
                        }
                        if s.notice.kind == "refused", Refusals.lift(s.notice.args["why"] ?? "") != nil {
                            Button { Task { await model.lift(why: s.notice.args["why"] ?? "", notice: s.notice.id) } } label: { Text("Allow") }
                                .disabled(model.busy)
                        }
                        Button {
                            closed = NoticesClosed.adding(s.notice.id, to: closed)
                            if s.notice.dismissable { Task { await model.dismiss(s.notice) } }
                        } label: {
                            Image(systemName: "xmark")
                        }
                        .buttonStyle(.plain)
                        .foregroundStyle(palette.textDim)
                        .help(Text("Close"))
                        .accessibilityLabel(Text("Close"))
                    }
                }
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
            .alert(Text("Someone has the group's recovery key"), isPresented: $notMe) {
                Button(role: .destructive) { leaving = true } label: { Text("Leave the group") }
                Button(role: .cancel) {} label: { Text("Cancel") }
            } message: {
                Text("Only the recovery key changes the main device, and nothing undoes it. Leave the group on each of your devices, then make a new group and join them to it.")
            }
            .leaveDialog(isPresented: $leaving)
        }
    }

    /// A notice this app shows, with its sentence.
    struct Shown: Identifiable {
        let notice: Cbb_Api_V1_Notice
        let text: String
        var id: String { notice.id }
    }

    /// The notice in a sentence, with the devices by name; nil for a kind
    /// this app does not show.
    static func text(_ n: Cbb_Api_V1_Notice, names: [String: String]) -> String? {
        let device = n.args["device"].map { names[$0] ?? $0 } ?? ""
        switch n.kind {
        case "change_arriving":
            return String(localized: "A change of the group's main device is on its way.")
        case "removals_waiting":
            return String(localized: "Removals wait until every admin has seen them.")
        case "root_room_waiting":
            let share = "\(n.args["percent"] ?? "0")%"
            return String(localized: "Removals that wait for admins fill \(share) of the main device's room for records: bring those admins online.")
        case "ack_owed":
            return String(localized: "This computer has a removal to confirm; it does so with your next admin action.")
        case "frozen_holding":
            return String(localized: "The frozen admin \(device) holds removals back: unfreeze it or remove it.")
        case "checkpoint_stuck":
            return String(localized: "The main device's records wait for records no device has passed on.")
        case "recovery_not_saved":
            return String(localized: "The group's recovery key is not saved yet: without it, losing this device means making the group again.")
        case "refused":
            return Refusals.text(n, names: names)
        case "device_left":
            // The device is gone from the list: its name comes with the notice.
            let name = n.args["name"] ?? device
            return String(localized: "\(name) left the group.")
        case "action_refused":
            // From the app's state: an action whose card is closed now.
            return String(localized: "\(device) refused it.")
        case "action_no_answer":
            return String(localized: "\(device) did not answer in time. Try again.")
        case "cancel_refused":
            return String(localized: "\(device) refused the cancel: the change stays.")
        case "root_changed":
            let name = n.args["name"] ?? "", from = n.args["from"] ?? ""
            return String(localized: "\(name) is now the group's main device, in place of \(from).")
        case "returned_after_removal":
            return String(localized: "\(device) was removed before the main device changed, and counts again now: remove it again if it should not be in the group.")
        default:
            return nil
        }
    }
}

/// The notices the person closed on this device, by ID, one per line: none
/// of them shows again.
enum NoticesClosed {
    static let key = "ClosedNotices"

    static func has(_ id: String, in closed: String) -> Bool {
        closed.split(separator: "\n").contains { $0 == id }
    }

    static func adding(_ id: String, to closed: String) -> String {
        has(id, in: closed) ? closed : (closed.isEmpty ? id : closed + "\n" + id)
    }
}
