// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// "Why it does not sync" (docs/scenario.md, WH), for as long as there is a
/// reason.
struct WhySheet: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.dismiss) private var dismiss
    @AppStorage("ShowErrorDetails") private var errorDetails = MacModel.showsErrorDetails
    @State private var moving = false
    @State private var leaving = false
    @State private var server: MacModel.ServerOpens?

    private typealias Name = Screens.WH

    var body: some View {
        WithScreen(screens: model.screens, name: Name.name) { screen in
            SheetOfForm(title: Text("Why it does not sync")) {
                WhyForm(screen: screen, problem: screen.flatMap(model.problem), details: errorDetails, go: go) { button in
                    Task { await model.screens.press(button, on: Name.name) }
                }
            }
            .onChange(of: screen?.why.over) { _, over in if over == true { dismiss() } }
        }
        .background {
            // The window asks before the first time over the internet (HM8).
            WithScreen(screens: model.screens, name: Screens.HM.name) { home in
                Color.clear.onChange(of: home?.home.asks) { _, asks in if asks == true { dismiss() } }
            }
        }
        .opens(Name.name, in: model.screens)
        .sheet(isPresented: $moving) { MoveSheet(screens: model.screens).environmentObject(model).modifier(Themed()) }
        .sheet(item: $server) { ServerSheet(opens: $0).environmentObject(model).modifier(Themed()) }
        .leaveDialog(model, asks: $leaving)
    }

    private func go(_ button: String) {
        switch button {
        case Name.server: server = .init()
        case Name.restore: moving = true
        case Name.update:
            dismiss()
            // The window's card has the command of a package manager.
            if model.status?.updateCommand.isEmpty == true { Task { await model.update() } }
        default: leaving = true
        }
    }
}

/// The group's server (docs/scenario.md, SV), opened by Settings, by a reason
/// of the connection mark or by a link.
struct ServerSheet: View {
    let opens: MacModel.ServerOpens
    @EnvironmentObject private var model: MacModel

    private typealias Name = Screens.SV

    var body: some View {
        WithScreen(screens: model.screens, name: Name.name) { screen in
            SheetOfForm(title: Text("Server")) {
                if let screen {
                    ServerForm(screen: screen, problem: model.problem(of: screen)) { button, with in
                        Task { await model.screens.press(button, on: Name.name, with: with) }
                    }
                } else {
                    ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            }
        }
        .opens(Name.name, in: model.screens) { $0.link = opens.link }
    }
}

/// The copies of the group (docs/scenario.md, GC).
struct CopiesSheet: View {
    @EnvironmentObject private var model: MacModel

    private typealias Name = Screens.GC

    var body: some View {
        WithScreen(screens: model.screens, name: Name.name) { screen in
            SheetOfForm(title: Text("Copy of the group")) {
                if let screen {
                    CopiesForm(screen: screen, problem: model.problem(of: screen)) { button, with in
                        Task { await model.screens.press(button, on: Name.name, with: with) }
                    }
                } else {
                    ProgressView().frame(maxWidth: .infinity, maxHeight: .infinity)
                }
            }
        }
        .opens(Name.name, in: model.screens)
    }
}

/// A sheet with a title, a form of the shared screens and Done.
private struct SheetOfForm<Content: View>: View {
    let title: Text
    @ViewBuilder let content: Content
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            title.font(.title2.weight(.semibold)).padding([.horizontal, .top], Tokens.spacingLarge)
            content
            HStack {
                Spacer()
                Button { dismiss() } label: { Text("Done") }.keyboardShortcut(.defaultAction)
            }
            .padding([.horizontal, .bottom], Tokens.spacingLarge)
        }
        .frame(width: 480, height: 460)
        .background(AppBackground())
    }
}
