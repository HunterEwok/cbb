// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// The screen GC (docs/scenario.md), on the main device: which other devices
/// keep a copy of the group, from which the recovery key brings it back. The
/// iPhone app and the Mac app share this file.
struct CopiesForm: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    let press: (String, Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    @Environment(\.palette) private var palette

    private typealias Name = Screens.GC
    private var copies: Cbb_Api_V1_CopiesScreen { screen.copies }

    var body: some View {
        Form {
            if screen.waits == .engine { Section { EngineAway(screen: screen) }.listRowBackground(palette.surface) }
            Section {
                if copies.devices.isEmpty {
                    Text("No other computer or phone is in the group.").foregroundStyle(palette.textDim)
                }
                ForEach(copies.devices, id: \.device.id) { row($0) }
            } footer: {
                VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
                    Text("If this device is lost, the recovery key brings the group back from a copy on another device.")
                    if !copies.recovery {
                        Text("The group has no recovery key, so a copy brings nothing back.").foregroundStyle(palette.danger)
                            .accessibilityIdentifier("GC.recovery")
                    } else if copies.alone {
                        Text("No other device has the present copy: if this device is lost now, the group is lost.").foregroundStyle(palette.danger)
                            .accessibilityIdentifier("GC.alone")
                    }
                }
                .fixedSize(horizontal: false, vertical: true)
            }
            .listRowBackground(palette.surface)
            if let problem {
                Section { Text(verbatim: problem).foregroundStyle(palette.danger).textSelection(.enabled).accessibilityIdentifier("GC.problem") }
                    .listRowBackground(palette.surface)
            }
        }
        .formStyle(.grouped)
        .scrollContentBackground(.hidden)
    }

    private func row(_ r: Cbb_Api_V1_CopiesScreen.Row) -> some View {
        let name = r.keeps ? Name.drop : Name.keep
        return Toggle(isOn: Binding { r.keeps } set: { _ in
            var to = Cbb_Api_V1_ScreenPress.DeviceChoice()
            to.device = r.device.id
            press(name, .device(to))
        }) {
            VStack(alignment: .leading, spacing: 2) {
                Text(verbatim: r.device.name)
                state(r).font(.footnote).foregroundStyle(palette.textDim)
            }
        }
        .disabled(!r.can || !screen.can(name))
        .accessibilityIdentifier(name)
    }

    private func state(_ r: Cbb_Api_V1_CopiesScreen.Row) -> Text {
        switch r.state {
        case .present: Text("Has the present copy")
        case .old: Text("Has an old copy")
        default: r.keeps ? Text("No copy yet: it comes once the two devices meet") : Text("Keeps no copy")
        }
    }
}

/// What the line of the settings that opens GC says: the devices with the
/// present copy of the group, by their names.
func copiesText(_ names: [String], _ bundle: Bundle) -> String {
    names.isEmpty ? String(localized: "Only on this device", bundle: bundle) : names.formatted(.list(type: .and))
}
