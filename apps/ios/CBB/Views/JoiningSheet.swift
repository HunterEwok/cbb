// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBScreens
import SwiftUI

/// The sheet of a device that joins (docs/scenario.md, AD, IN, JN and JI): the
/// steps of the shared logic. On AD the code of the paired watch, which it
/// has shown or sent, is asked of the watch first. Closing the sheet closes
/// the screen.
struct JoiningSheet: View {
    let opens: Joins
    @ObservedObject var screens: ScreenStore
    @EnvironmentObject private var model: AppModel

    private var screen: SharedScreen { screens.screens[opens.screen] ?? SharedScreen() }

    var body: some View {
        NavigationStack {
            ScrollView {
                Group {
                    if model.watchWaiting {
                        ProgressView { Text("Waiting for the watch…") }.frame(maxWidth: .infinity)
                    } else {
                        JoiningView(screen: screen, problem: model.watchProblem ?? model.problem(of: screen), describe: { AppModel.describe($0) }, press: press)
                    }
                }
                .frame(maxWidth: Tokens.readableWidth)
                .padding(Tokens.spacingLarge)
                .frame(maxWidth: .infinity)
            }
            .sheetBackground()
            .navigationTitle(JoiningView.title(opens.screen))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button { model.joins = nil } label: { JoiningView.leaves(screen) }.accessibilityIdentifier("joining.close")
                }
            }
            // A phone without a group makes it first.
            .fullScreenCover(isPresented: Binding(get: { model.creates }, set: { _ in })) { CreateSheet(screens: model.screens) }
        }
        // Whoever sees the code or the digits can join by them.
        .shielded()
        // A swipe is no answer to a question, and ends no invitation.
        .interactiveDismissDisabled(screen.joining.step == .asks || opens.screen == Screens.IN.name && screen.joining.step == .show)
        .task { if await !model.openJoining(opens) { model.joins = nil } }
        // A link, while the screen is open.
        .onChange(of: opens.code) { _, code in
            if code != nil { Task { await model.giveCode(of: opens) } }
        }
        .onChange(of: screen.version) { if screen.joining.step == .closed { model.joins = nil } }
        .onDisappear { model.joiningLeft(opens.screen) }
    }

    private func press(_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) {
        Task {
            if button == Screens.AD.code, case let .code(text)? = with {
                await model.give(text, by: button, on: opens.screen)
            } else {
                await screens.press(button, on: opens.screen, with: with)
            }
        }
    }
}
