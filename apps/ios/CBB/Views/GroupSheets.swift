// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBKit
import CBBScreens
import SwiftUI

/// "Why it does not sync" (docs/scenario.md, WH), for as long as there is a
/// reason.
struct WhyScreen: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    @AppStorage("ShowErrorDetails") private var errorDetails = AppModel.showsErrorDetails
    @State private var moving = false
    @State private var leaving = false

    private typealias Name = Screens.WH

    var body: some View {
        WithScreen(screens: model.screens, name: Name.name) { screen in
            WhyForm(screen: screen, problem: screen.flatMap(model.problem), details: errorDetails, go: go, updates: false) { button in
                Task { await model.screens.press(button, on: Name.name) }
            }
            .onChange(of: screen?.why.over) { _, over in if over == true { dismiss() } }
        }
        .background(AppBackground())
        .navigationTitle(Text("Why it does not sync"))
        .opens(Name.name, in: model.screens)
        .sheet(isPresented: $moving) { MoveSheet(screens: model.screens) }
        .leaveDialog(model, asks: $leaving)
    }

    private func go(_ button: String) {
        switch button {
        case Name.server: model.server = .init()
        case Name.restore: moving = true
        default: leaving = true
        }
    }
}

/// The group's server (docs/scenario.md, SV), opened by Settings, by a reason
/// of the connection mark or by a link.
struct ServerSheet: View {
    let opens: AppModel.ServerOpens
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss

    private typealias Name = Screens.SV

    var body: some View {
        NavigationStack {
            WithScreen(screens: model.screens, name: Name.name) { screen in
                if let screen {
                    ServerForm(screen: screen, problem: model.problem(of: screen)) { button, with in
                        Task { await model.screens.press(button, on: Name.name, with: with) }
                    }
                } else {
                    ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            }
            .sheetBackground()
            .navigationTitle(Text("Server"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button { dismiss() } label: { Text("Close") } } }
        }
        // The link of a server of one's own may hold its secret path.
        .shielded()
        .opens(Name.name, in: model.screens) { $0.link = opens.link }
    }
}

/// The copies of the group (docs/scenario.md, GC).
struct CopiesSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss

    private typealias Name = Screens.GC

    var body: some View {
        NavigationStack {
            WithScreen(screens: model.screens, name: Name.name) { screen in
                if let screen {
                    CopiesForm(screen: screen, problem: model.problem(of: screen)) { button, with in
                        Task { await model.screens.press(button, on: Name.name, with: with) }
                    }
                } else {
                    ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            }
            .sheetBackground()
            .navigationTitle(Text("Copy of the group"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button { dismiss() } label: { Text("Close") } } }
        }
        .opens(Name.name, in: model.screens)
    }
}
