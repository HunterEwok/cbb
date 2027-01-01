// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBScreens
import SwiftUI

/// Making a group on this phone (docs/scenario.md, CR): the steps of the shared
/// logic, and the recovery key with the same view as that of a move. AppModel
/// closes it once the group is made, or none is.
struct CreateSheet: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject var screens: ScreenStore

    private typealias Name = Screens.CR

    var body: some View {
        let screen = screens.screens[Name.name] ?? SharedScreen()
        if let key = model.newSheet {
            RecoverySheetView(sheet: key, made: Date(), problem: model.problem(of: screen), waits: screen.waits, name: Name.name,
                              seal: { await model.sealNewKey(pin: $0) }, done: { await model.sheetKept($0) })
        } else {
            NavigationStack {
                CreateView(screen: screen, problem: nil) { button in Task { await screens.press(button, on: Name.name) } }
                    .navigationTitle(Text("Create a group"))
                    .navigationBarTitleDisplayMode(.inline)
                    .toolbar {
                        ToolbarItem(placement: .cancellationAction) {
                            Button { model.createLeft() } label: { Text("Cancel").modifier(DimsWhenDisabled()) }
                                .disabled(!screen.can(Name.cancel))
                                .accessibilityIdentifier(Name.cancel)
                        }
                    }
            }
            .sheetBackground()
            .interactiveDismissDisabled()
        }
    }
}
