// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import CBBScreens
import SwiftUI

/// The screen CR until the recovery key is there (docs/scenario.md): this
/// device makes a group. It draws what the shared logic says (docs/screens.md).
/// The recovery key has a view of its own in each app. The iPhone app and the
/// Mac app share this file.
struct CreateView: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    let press: (_ button: String) -> Void
    @Environment(\.palette) private var palette

    private typealias Name = Screens.CR

    var body: some View {
        Form {
            Group {
                if let problem {
                    Section {
                        Text(verbatim: problem)
                            .foregroundStyle(palette.danger)
                            .fixedSize(horizontal: false, vertical: true)
                            .accessibilityIdentifier("CR.problem")
                    }
                }
                if screen.hasWait {
                    Section {
                        HStack(spacing: Tokens.spacingMedium) {
                            ProgressView()
                            MoveView.waiting(screen.wait.what).fixedSize(horizontal: false, vertical: true)
                        }
                        .accessibilityElement(children: .combine)
                        .accessibilityIdentifier("CR.wait")
                    }
                }
                switch screen.create.step {
                case .begin:
                    Section {
                        Button { press(Name.create) } label: { Text("Create a group") }
                            .disabled(!screen.can(Name.create))
                            .accessibilityIdentifier(Name.create)
                    }
                case .keysInFile: KeysInFile(name: Name.keysInFile, can: screen.can(Name.keysInFile), press: press)
                default: EmptyView()
                }
            }
            .listRowBackground(palette.surface)
        }
        .formStyle(.grouped)
        .scrollContentBackground(.hidden)
    }
}

/// May the keys of the group lie in a file? CR and MV ask it.
struct KeysInFile: View {
    let name: String
    let can: Bool
    let press: (_ button: String) -> Void

    var body: some View {
        Section {
            Button { press(name) } label: { Text.hairSpaced(Text("Continue")) }
                .disabled(!can)
                .accessibilityIdentifier(name)
        } header: {
            Text("Keep the group's keys in a file?")
        } footer: {
            Text("This computer has no hardware that keeps them. Whoever copies that file can act as the group's main device. A group made on a phone keeps its keys in the phone's hardware.")
        }
    }
}
