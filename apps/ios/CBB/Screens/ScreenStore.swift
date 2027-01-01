// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import os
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
    /// How many times a defect of the logic closed the screens. The view of a
    /// screen goes when it changes.
    @Published private(set) var defects = 0
    /// Runs after a screen changed.
    var changed: (SharedScreen) -> Void = { _ in }
    /// Runs after a defect of the logic closed the screens; the log has it.
    var broke: (ApiFailure) -> Void = { _ in }
    /// Runs after the person did not confirm a button of a screen.
    var refused: (_ screen: String, _ why: any Error) -> Void = { _, _ in }

    /// Runs the work of the press of a button with what the person's face,
    /// finger or code opened for it. Throws when they did not confirm.
    typealias Confirming = @MainActor (_ button: String, _ work: () async -> Void) async throws -> Void

    private static let log = Logger(subsystem: Bundle.main.bundleIdentifier ?? "tools.cbb", category: "screens")
    private let logic: ScreenLogic
    private let confirming: Confirming

    /// Without `confirming` the engine asks the person itself.
    init(_ logic: ScreenLogic, confirming: @escaping Confirming = { _, work in await work() }) {
        (self.logic, self.confirming) = (logic, confirming)
        logic.changed = { [weak self] name in
            guard let self else { return }
            screens[name] = logic.screens[name]
            guard let screen = logic.screens[name] else { return }
            changed(screen)
            // The person pressed it already, by what they gave before.
            if !screen.now.isEmpty { Task { await self.press(screen.now, on: name) } }
        }
        logic.broke = { [weak self] why in
            self?.defects += 1
            self?.broke(why)
        }
    }

    func open(_ screen: String) async {
        var open = Cbb_Api_V1_ScreenOpen()
        open.screen = screen
        await self.open(open)
    }

    func open(_ open: Cbb_Api_V1_ScreenOpen) async {
        (screens[open.screen], unconfirmed[open.screen]) = (nil, nil)
        await logic.open(open)
    }

    /// Returns once the engine answered all that followed from the press.
    func press(_ button: String, on screen: String, with: Cbb_Api_V1_ScreenPress.OneOf_With? = nil) async {
        guard let pressed = screens[screen]?.button(button), pressed.can else { return }
        unconfirmed[screen] = nil
        guard pressed.confirm else { return await logic.press(button, on: screen, with: with) }
        do {
            try await confirming(button) { await logic.press(button, on: screen, with: with) }
        } catch {
            Self.log.error("\(button, privacy: .public) was not confirmed: \(String(reflecting: error), privacy: .public)")
            unconfirmed[screen] = error
            refused(screen, error)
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
    /// What the screen waits for, if it does.
    var waits: Wait.What? { hasWait ? wait.what : nil }
}
