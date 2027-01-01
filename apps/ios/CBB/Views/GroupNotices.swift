// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import CBBScreens
import SwiftUI

/// The notices of the group on Home (docs/scenario.md, NT), and where their
/// buttons lead on this phone.
struct GroupNotices: View {
    /// Opens the card of a device, by its ID in hex.
    let open: (String) -> Void
    @EnvironmentObject private var model: AppModel
    @State private var moving = false

    var body: some View {
        WithScreen(screens: model.screens, name: Screens.NT.name) { screen in
            if let screen {
                NoticesCard(screen: screen, problem: model.problem(of: screen), names: names, bundle: .app, go: go, press: press) { _ in EmptyView() }
            }
        }
        .sheet(isPresented: $moving) { MoveSheet(screens: model.screens) }
    }

    /// The devices' names by ID.
    private var names: [String: String] { Dictionary(model.devices.map { ($0.id, $0.name) }, uniquingKeysWith: { a, _ in a }) }

    private func press(_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) {
        Task { await model.screens.press(button, on: Screens.NT.name, with: with) }
    }

    private func go(_ way: NoticesWay) {
        switch way {
        case let .answer(request): model.joins = .init(screen: Screens.AD.name, request: request)
        case .leave: Task { await model.leaveAtOnce() }
        case .move: moving = true
        case let .device(id): open(id)
        }
    }
}
