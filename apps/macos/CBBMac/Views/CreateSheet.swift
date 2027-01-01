// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBScreens
import SwiftUI

/// Making a group on this Mac (docs/scenario.md, CR): the steps of the shared
/// logic, and the recovery key with the same view as that of a move. MacModel
/// closes it once the group is made, or none is.
struct CreateSheet: View {
    @EnvironmentObject private var model: MacModel
    @ObservedObject var screens: ScreenStore

    private typealias Name = Screens.CR

    var body: some View {
        let screen = screens.screens[Name.name] ?? SharedScreen()
        if let key = model.newSheet {
            NewGroupSheet(sheet: key, problem: model.problem(of: screen), waits: screen.waits, name: Name.name, seal: { await model.sealNewKey(pin: $0) },
                          done: { await model.sheetKept($0) })
        } else {
            VStack(alignment: .leading, spacing: 0) {
                Text("Create a group")
                    .font(.title2.weight(.semibold))
                    .padding([.horizontal, .top], Tokens.spacingLarge)
                CreateView(screen: screen, problem: nil) { button in Task { await screens.press(button, on: Name.name) } }
                    .scrollContentBackground(.hidden)
                HStack {
                    Spacer()
                    Button(role: .cancel) { model.createLeft() } label: { Text("Cancel") }
                        .keyboardShortcut(.cancelAction)
                        .disabled(!screen.can(Name.cancel))
                        .accessibilityIdentifier(Name.cancel)
                }
                .padding([.horizontal, .bottom], Tokens.spacingLarge)
            }
            .frame(width: 480, height: 300)
            .background(AppBackground())
            .interactiveDismissDisabled()
        }
    }
}
