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
                        WithScreen(screens: model.screens, name: Screens.HM.name) { screen in
                            Button { Task { await model.screens.mute(me.id, false) } } label: { Text("Unmute") }
                                .disabled(screen?.can(Screens.HM.mute) != true)
                        }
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

/// The notices of the group over the devices (docs/scenario.md, NT), and where
/// their buttons lead on this Mac.
struct GroupNotices: View {
    /// Opens the card of a device, by its ID in hex.
    let open: (String) -> Void
    @EnvironmentObject private var model: MacModel
    @State private var leaving = false
    @State private var moving = false

    var body: some View {
        WithScreen(screens: model.screens, name: Screens.NT.name) { screen in
            if let screen {
                NoticesCard(screen: screen, problem: model.problem(of: screen), names: names, bundle: .main, go: go, press: press, extra: allow)
            }
        }
        .leaveDialog(model, asks: $leaving)
        .sheet(isPresented: $moving) { MoveSheet(screens: model.screens).environmentObject(model).modifier(Themed()) }
    }

    private var names: [String: String] { Dictionary(model.devices.map { ($0.id, $0.name) }, uniquingKeysWith: { a, _ in a }) }

    private func press(_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) {
        Task { await model.screens.press(button, on: Screens.NT.name, with: with) }
    }

    private func go(_ way: NoticesWay) {
        switch way {
        case let .answer(request): model.joins = .init(screen: Screens.AD.name, request: request)
        case .leave: leaving = true
        case .move: moving = true
        case let .device(id): open(id)
        }
    }

    /// A command that this Mac refused for a switch that it has (Refusals).
    @ViewBuilder private func allow(_ n: Cbb_Api_V1_Notice) -> some View {
        let why = n.args["why"] ?? ""
        if n.kind == "refused", Refusals.lift(why) != nil {
            Button { Task { await model.lift(why: why, notice: n.id) } } label: { Text("Allow") }.disabled(model.busy)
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
