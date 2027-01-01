// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBScreens
import SwiftUI

/// Moving the group to this Mac, or restoring it here (docs/scenario.md, MV):
/// the steps of the shared logic, and the new recovery key with the same view
/// as that of a new group.
struct MoveSheet: View {
    @EnvironmentObject private var model: MacModel
    @ObservedObject var screens: ScreenStore
    @Environment(\.dismiss) private var dismiss
    /// The new recovery key, while its view is open.
    @State private var newKey: MacModel.NewSheet?

    private typealias Name = Screens.MV
    private var screen: SharedScreen { screens.screens[Name.name] ?? SharedScreen() }

    var body: some View {
        // One view around both, which opens and closes the screen once.
        ZStack {
            if let newKey {
                NewGroupSheet(sheet: newKey, moves: true, problem: model.problem(of: screen), waits: screen.waits, seal: { await model.sealMovedKey(pin: $0) },
                              cancel: screen.can(Name.cancel) ? { leave() } : nil, done: { await keyDone(kept: $0) })
            } else {
                steps
            }
        }
        .interactiveDismissDisabled(newKey != nil || !screen.can(Name.cancel))
        .task { await screens.open(Name.name) }
        .onChange(of: screen.version) { took(screen.move) }
        .onChange(of: screens.defects) { dismiss() }
        .onDisappear { Task { await screens.close(Name.name) } }
    }

    private var steps: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(screen.move.restores ? "Restore a group" : "Move the group to this device")
                .font(.title2.weight(.semibold))
                .padding([.horizontal, .top], Tokens.spacingLarge)
            MoveView(screen: screen, problem: model.problem(of: screen)) { button, with in
                Task { await screens.press(button, on: Name.name, with: with) }
            }
            .scrollContentBackground(.hidden)
            HStack {
                Spacer()
                Button(role: .cancel) { leave() } label: { Text("Cancel") }
                    .keyboardShortcut(.cancelAction)
                    .disabled(!screen.can(Name.cancel))
                    .accessibilityIdentifier(Name.cancel)
            }
            .padding([.horizontal, .bottom], Tokens.spacingLarge)
        }
        .frame(width: 480, height: 520)
        .background(AppBackground())
    }

    /// A new screen came: the new key with it, or the steps go elsewhere.
    private func took(_ move: Cbb_Api_V1_MoveScreen) {
        if move.hasKey { newKey = MacModel.NewSheet(lines: move.key.text, qr: move.key.qr) }
        switch move.step {
        case .newKey: break
        // Written to a YubiKey, and the person may print the sheet yet.
        case .done: if newKey == nil { end() }
        default: newKey = nil
        }
    }

    /// The person is done with the new key: the group moves, unless a YubiKey
    /// that took the key moved it already.
    private func keyDone(kept: Bool) async {
        if screen.move.step == .newKey { await model.pressMove(kept ? Name.newKeySaved : Name.newKeySkip) }
        guard screen.move.step == .done else { return }
        newKey = nil
        end()
    }

    private func end() {
        let restored = screen.move.restores
        dismiss()
        Task { await model.moveEnded(restored: restored) }
    }

    private func leave() {
        newKey = nil
        dismiss()
    }
}
