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
    /// The screens that open now, and the view that each open one is of.
    private(set) var opening: Set<String> = []
    private var views: [String: UUID] = [:]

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

    /// With `view` the screen is that view's, which closes it as it goes.
    func open(_ open: Cbb_Api_V1_ScreenOpen, for view: UUID? = nil) async {
        (screens[open.screen], unconfirmed[open.screen], views[open.screen]) = (nil, nil, view)
        opening.insert(open.screen)
        defer { opening.remove(open.screen) }
        await logic.open(open)
    }

    /// Closes the screen, unless another view opened it since.
    fileprivate func close(_ screen: String, for view: UUID) {
        guard views[screen] == view else { return }
        Task { if views[screen] == view { await close(screen) } }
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
        (screens[screen], unconfirmed[screen], views[screen]) = (nil, nil, nil)
        await logic.close(screen)
    }
}

/// A part of a view that follows a screen of the shared logic; nil while it is
/// not open.
struct WithScreen<Content: View>: View {
    @ObservedObject var screens: ScreenStore
    let name: String
    @ViewBuilder let content: (SharedScreen?) -> Content

    var body: some View { content(screens.screens[name]) }
}

extension View {
    /// Opens a screen of the shared logic for as long as this view shows.
    func opens(_ screen: String, in screens: ScreenStore, _ with: (inout Cbb_Api_V1_ScreenOpen) -> Void = { _ in }) -> some View {
        var open = Cbb_Api_V1_ScreenOpen()
        open.screen = screen
        with(&open)
        return modifier(OpensScreen(screens: screens, open: open))
    }
}

private struct OpensScreen: ViewModifier {
    let screens: ScreenStore
    let open: Cbb_Api_V1_ScreenOpen
    @State private var view = UUID()

    func body(content: Content) -> some View {
        content.task(id: open) { await screens.open(open, for: view) }.onDisappear { screens.close(open.screen, for: view) }
    }
}

extension SharedScreen {
    /// The button, where the screen has it.
    func button(_ name: String) -> Button? { buttons.first { $0.name == name } }
    func can(_ name: String) -> Bool { button(name)?.can == true }
    /// What the screen waits for, if it does.
    var waits: Wait.What? { hasWait ? wait.what : nil }
}
