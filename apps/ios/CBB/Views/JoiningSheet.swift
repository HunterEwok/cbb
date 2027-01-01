// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBScreens
import SwiftUI

/// The sheet of a device that joins (docs/scenario.md, AD, IN, JN and JI): the
/// steps of the shared logic, and on AD the paired watch, which shows a code
/// of its own. Closing the sheet closes the screen.
struct JoiningSheet: View {
    let opens: Joins
    @ObservedObject var screens: ScreenStore
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    /// The paired watch whose code was read, until the person answers, and
    /// while it is added.
    @State private var watch: WatchState.JoinCode?
    @State private var addingWatch = false
    /// Why the watch was not added.
    @State private var watchProblem: String?

    private typealias AD = Screens.AD
    private var screen: SharedScreen { screens.screens[opens.screen] ?? SharedScreen() }

    var body: some View {
        NavigationStack {
            ScrollView {
                Group {
                    if let watch { adds(watch) } else {
                        JoiningView(screen: screen, problem: watchProblem ?? model.problem(of: screen), describe: { AppModel.describe($0) }, press: press)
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
            .fullScreenCover(item: Binding(get: { model.newSheet.map(ShownSheet.init) }, set: { _ in })) { s in
                RecoverySheetView(sheet: s.sheet, made: Date(), seal: { await model.sealOnCard(pin: $0) }, done: { await model.sheetKept($0) })
            }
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

    private struct ShownSheet: Identifiable {
        let sheet: RecoverySheet
        var id: String { sheet.qr }
    }

    private func press(_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) {
        watchProblem = nil
        if button == AD.code, case let .code(text)? = with, ofWatch(text) { return }
        Task { await screens.press(button, on: opens.screen, with: with) }
    }

    // MARK: The paired watch

    /// Whether `text` is the code of a watch, or the six digits of the paired
    /// one, which has no camera.
    private func ofWatch(_ text: String) -> Bool {
        if let code = WatchState.JoinCode(text) {
            watch = code
            return true
        }
        let digits = text.filter { !$0.isWhitespace }
        guard WatchLink.shared.watchApp, digits.count == 6, digits.allSatisfy({ $0.isASCII && $0.isNumber }) else { return false }
        watch = WatchLink.shared.watchCode(digits: digits)
        if watch == nil {
            watchProblem = String(localized: "The watch does not show these digits. On the watch, open CBB and tap Join a group.", bundle: .app)
        }
        return true
    }

    @ViewBuilder private func adds(_ code: WatchState.JoinCode) -> some View {
        let name = code.name.isEmpty ? String(localized: "the watch", bundle: .app) : code.name
        VStack(spacing: Tokens.spacingLarge) {
            if addingWatch {
                ProgressView { Text("Waiting for \(name)…") }
            } else {
                Text("Add \(name)?").font(.title2.weight(.semibold)).multilineTextAlignment(.center)
                Button { add(code) } label: { Text("Add") }.buttonStyle(AccentButtonStyle())
                Button(role: .cancel) { watch = nil } label: { Text("Cancel") }.buttonStyle(GlassButtonStyle())
            }
        }
        .frame(maxWidth: .infinity)
    }

    /// Adds the paired watch, through this phone.
    private func add(_ code: WatchState.JoinCode) {
        addingWatch = true
        Task {
            let added = await model.addWatch(code: code.nonce)
            addingWatch = false
            if added { model.joins = nil } else { (watch, watchProblem) = (nil, model.message) }
        }
    }
}
