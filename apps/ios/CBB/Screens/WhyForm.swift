// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// The screen WH (docs/scenario.md): why this device does not sync, and the
/// button that helps. The iPhone app and the Mac app share this file.
struct WhyForm: View {
    /// Nil while the screen is not there yet.
    let screen: SharedScreen?
    /// Why the last step did not work, in the app's words.
    let problem: String?
    /// Each reason shows its code and the engine's own words.
    let details: Bool
    /// Opens the screen that a reason leads to, by its button: WH3 opens SV,
    /// WH6 MV, WH12 LV, and WH7 updates CBB.
    let go: (String) -> Void
    /// False where the App Store updates CBB: then WH7 has no button.
    var updates = true
    let press: (String) -> Void
    @Environment(\.palette) private var palette

    private typealias Name = Screens.WH

    var body: some View {
        Form {
            if screen?.waits == .engine { Section { EngineAway(screen: screen) }.listRowBackground(palette.surface) }
            WhyList(reasons: screen?.why.reasons.map { WhyReason($0.why) }, details: details, button: button, advice: advice)
                .listRowBackground(palette.surface)
            if let problem {
                Section {
                    Text(verbatim: problem).foregroundStyle(palette.danger).textSelection(.enabled).accessibilityIdentifier("WH.problem")
                }
                .listRowBackground(palette.surface)
            }
        }
        .formStyle(.grouped)
        .scrollContentBackground(.hidden)
    }

    private func helps(_ r: WhyReason) -> String {
        screen?.why.reasons.first { $0.why.code == r.code }?.button ?? ""
    }

    private func button(_ r: WhyReason) -> AnyView? {
        let name = helps(r)
        guard !name.isEmpty, updates || name != Name.update else { return nil }
        return AnyView(
            Button(role: name == Name.leave ? .destructive : nil) {
                if [Name.server, Name.restore, Name.update, Name.leave].contains(name) { go(name) } else { press(name) }
            } label: { Text.hairSpaced(title(name)) }
                .buttonStyle(.bordered)
                .disabled(screen?.can(name) != true)
                .accessibilityIdentifier(name)
        )
    }

    private func title(_ name: String) -> Text {
        switch name {
        case Name.on: Text("Turn on")
        case Name.internetOn: Text("Turn on Internet")
        case Name.server: Text("Server")
        case Name.trust: Text("Trust this network")
        case Name.restore: Text("Restore the group")
        case Name.update: Text("Update CBB")
        default: Text("Leave the group")
        }
    }

    /// The main device brings its group back instead of leaving it.
    private func advice(_ r: WhyReason) -> Text? {
        helps(r) == Name.restore ? Text("Restore the group on this device with its recovery key.") : nil
    }
}
