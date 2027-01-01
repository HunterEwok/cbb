// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// What stops the group, from cbb status, and this Mac's mute, which it
/// ends here.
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
                    if line.unmute, let me = model.this, me.may("unmute") {
                        Button { Task { await model.unmute(me.id) } } label: { Text("Unmute") }
                            .disabled(model.busy)
                    }
                }
            }
            .padding(Tokens.spacingMedium)
            .frame(maxWidth: .infinity, alignment: .leading)
            .glassCard()
        }
    }

    /// An alert: its sentence, and whether an unmute ends it.
    struct Line: Identifiable {
        var text: String
        /// A mute of this Mac, which any device ends, this one too.
        var unmute = false
        var id: String { text }
    }

    static func lines(_ st: Status?) -> [Line] {
        guard let st else { return [] }
        var out: [Line] = []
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
/// phones show them, each in a sentence. Those that stay until their cause
/// is gone show together and have no button; of the others one shows at a
/// time, with a close button, and once closed never shows again on this
/// device.
struct GroupNotices: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @AppStorage(NoticesClosed.key) private var closed = ""
    /// "This wasn't me" on the notice that the main device changed (NT2).
    @State private var notMe = false
    @State private var leaving = false

    var body: some View {
        let names = Dictionary(model.devices.map { ($0.id, $0.name) }, uniquingKeysWith: { a, _ in a })
        let known = (model.status?.notices ?? []).compactMap { n in Self.text(n, names: names).map { Shown(notice: n, text: $0) } }
        let shown = NoticesClosed.shown(known, closed: closed, id: \.id, dismissable: \.notice.dismissable)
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
                        // A new device that an admin brought: it goes only by
                        // the person's answer, or once its time is over.
                        if s.notice.kind == "asks_to_join" {
                            Button { model.joins = .init(screen: Screens.AD.name, request: s.notice.args["request"] ?? "") } label: { Text("Answer") }
                                .accessibilityIdentifier("answer-notice")
                        }
                        if s.notice.kind == "refused", Refusals.lift(s.notice.args["why"] ?? "") != nil {
                            Button { Task { await model.lift(why: s.notice.args["why"] ?? "", notice: s.notice.id) } } label: { Text("Allow") }
                                .disabled(model.busy)
                        }
                        if s.notice.dismissable {
                            Button {
                                closed = NoticesClosed.adding(s.notice.id, to: closed)
                                Task { await model.dismiss(s.notice) }
                            } label: {
                                Image(systemName: "xmark").clickTarget()
                            }
                            .buttonStyle(.plain)
                            .foregroundStyle(palette.textDim)
                            .help(Text("Close"))
                            .accessibilityLabel(Text("Close"))
                        }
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
        case "asks_to_join":
            return String(localized: "\(n.args["name"] ?? "") asks to join the group. Forwarded by \(n.args["by"] ?? "").")
        case "admins_chip_key":
            // The group moved here, and its admins added devices alone before.
            return String(localized: "The owner key is in the security chip of this device, so you confirm each device yourself.")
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
        default:
            return usedKeyText(n.kind, n.args, .main)
        }
    }
}

extension Image {
    /// A symbol alone as a button: a target the pointer hits, 28 points
    /// square.
    func clickTarget() -> some View {
        frame(minWidth: 28, minHeight: 28).contentShape(Rectangle())
    }
}
