// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBScreens
import SwiftUI

/// The sheet of a device that joins (docs/scenario.md, AD, IN, JN and JI): the
/// steps of the shared logic. Closing the sheet closes the screen.
struct JoiningSheet: View {
    let opens: Joins
    @ObservedObject var screens: ScreenStore
    @EnvironmentObject private var model: MacModel

    private var screen: SharedScreen { screens.screens[opens.screen] ?? SharedScreen() }

    var body: some View {
        VStack(spacing: Tokens.spacingLarge) {
            JoiningView.title(opens.screen).font(.title2.weight(.semibold)).frame(maxWidth: .infinity, alignment: .leading)
            JoiningView(screen: screen, problem: model.problem(of: screen), describe: { MacModel.describe($0) }) { button, with in
                Task { await screens.press(button, on: opens.screen, with: with) }
            }
            HStack {
                // For a device that cannot come near this one.
                if opens.screen == Screens.AD.name, model.isRoot, screen.button(Screens.AD.code) != nil {
                    Button { model.joins = .init(screen: Screens.IN.name) } label: { Text("Device far away? Send an invitation") }
                        .buttonStyle(.link)
                        .font(.callout)
                        .accessibilityIdentifier("AD.invite")
                }
                Spacer()
                Button(role: .cancel) { model.joins = nil } label: { JoiningView.leaves(screen) }
                    .keyboardShortcut(.cancelAction)
                    .accessibilityIdentifier("joining.close")
            }
        }
        .padding(Tokens.spacingLarge)
        .frame(width: 460)
        .background(AppBackground())
        .task { await model.openJoining(opens) }
        // A link, while the screen is open.
        .onChange(of: opens.code) { Task { await model.giveCode(of: opens) } }
        .onChange(of: screen.version) { if screen.joining.step == .closed { model.joins = nil } }
        .onDisappear { Task { await screens.close(opens.screen) } }
    }
}
