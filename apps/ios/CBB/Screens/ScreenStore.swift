// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// The open screens of the shared logic (docs/screens.md), for the views. The
/// iPhone app and the Mac app share this file.
@MainActor
final class ScreenStore: ObservableObject {
    /// The screens as they stand, by their names.
    @Published private(set) var screens: [String: SharedScreen] = [:]
    /// Why the last press did not go to the logic, by the screen: the person
    /// did not confirm it.
    @Published private(set) var unconfirmed: [String: any Error] = [:]
    /// Runs after a screen changed.
    var changed: (SharedScreen) -> Void = { _ in }

    /// Runs the work of a press with what the person's face, finger or code
    /// opened for it. Throws when they did not confirm.
    typealias Confirming = @MainActor (_ screen: String, _ work: () async -> Void) async throws -> Void

    private let logic: ScreenLogic
    private let confirming: Confirming

    /// Without `confirming` the engine asks the person itself.
    init(_ logic: ScreenLogic, confirming: @escaping Confirming = { _, work in await work() }) {
        (self.logic, self.confirming) = (logic, confirming)
        logic.changed = { [weak self] name in
            guard let self else { return }
            screens[name] = logic.screens[name]
            if let screen = logic.screens[name] { changed(screen) }
        }
    }

    func open(_ screen: String) async {
        (screens[screen], unconfirmed[screen]) = (nil, nil)
        await logic.open(screen)
    }

    /// Returns once the engine answered all that followed from the press.
    func press(_ button: String, on screen: String, with: Cbb_Api_V1_ScreenPress.OneOf_With? = nil) async {
        guard let pressed = screens[screen]?.button(button), pressed.can else { return }
        unconfirmed[screen] = nil
        guard pressed.confirm else { return await logic.press(button, on: screen, with: with) }
        do {
            try await confirming(screen) { await logic.press(button, on: screen, with: with) }
        } catch {
            unconfirmed[screen] = error
        }
    }

    func close(_ screen: String) async {
        (screens[screen], unconfirmed[screen]) = (nil, nil)
        await logic.close(screen)
    }
}

extension SharedScreen {
    /// The button, where the screen has it.
    func button(_ name: String) -> Button? { buttons.first { $0.name == name } }
    func can(_ name: String) -> Bool { button(name)?.can == true }
}
