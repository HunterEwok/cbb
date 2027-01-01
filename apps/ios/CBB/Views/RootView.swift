// SPDX-License-Identifier: AGPL-3.0-only

import CBBModel
import SwiftUI

/// Picks the screen and applies the theme and the language.
struct RootView: View {
    @EnvironmentObject private var model: AppModel
    @AppStorage(ThemeChoice.key) private var theme = Tokens.themes[0].name
    @AppStorage(Appearance.key) private var appearance = Appearance.system
    @AppStorage(LanguageChoice.key) private var language = LanguageChoice.system
    @Environment(\.colorScheme) private var scheme

    var body: some View {
        let palette = appearance.palette(theme, for: scheme)
        let locked = !model.entered && model.asksAtEntry
        ZStack {
            AppBackground()
            // A screen under a cover is none a person reads.
            Group {
                #if DEBUG
                if let examples { examples } else { screen }
                #else
                screen
                #endif
            }
            .accessibilityHidden(locked || model.covering != nil)
            // While a change of the whole screen runs, such as leaving,
            // the old screen goes at once: the step and a spinner cover it.
            if let cover = model.covering {
                ZStack {
                    AppBackground()
                    VStack(spacing: Tokens.spacingMedium) {
                        ProgressView()
                        Text(verbatim: cover).font(.headline)
                    }
                    .accessibilityElement(children: .combine)
                }
                .transition(.opacity)
            }
            // No screen shows before the entry (docs/scenario.md,
            // "Entering the app"); Unlock asks again after a cancel. A phone
            // with nothing to ask with enters at once, with no cover.
            if locked {
                ZStack {
                    AppBackground()
                    VStack(spacing: Tokens.spacingLarge) {
                        Image(systemName: "lock.fill").font(.largeTitle).accessibilityHidden(true)
                        Button { Task { await model.enter() } } label: {
                            Text("Unlock").multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
                        }
                        .buttonStyle(.borderedProminent)
                    }
                }
                .ignoresSafeArea()
            }
        }
        .environment(\.palette, palette)
        .environment(\.themeStyle, ThemeChoice.theme(theme).style)
        .environment(\.locale, language.locale ?? .autoupdatingCurrent)
        .environment(\.layoutDirection, language.layoutDirection)
        .tint(palette.accent)
        .foregroundStyle(palette.text)
        .preferredColorScheme(appearance.scheme)
        .sheet(item: Binding(get: { model.bug }, set: { if $0 == nil { model.cancelBug() } })) { offer in
            BugView(offer: offer).environment(\.palette, palette)
        }
    }

    @ViewBuilder private var screen: some View {
        switch model.phase {
        case .start: StartView().modifier(FileScreens(files: model.files, screens: model.screens))
        case .home: HomeView().modifier(FileScreens(files: model.files, screens: model.screens))
        }
    }

    #if DEBUG
    /// The examples of the shared screens (docs/screens.md), when asked for.
    private var examples: (some View)? {
        ExamplesView(why: { AppModel.describe($0, log: false) }, newKey: { screen in
            let moves = screen.move.hasKey
            RecoverySheetView(sheet: RecoverySheet(moves ? screen.move.key : screen.create.key), made: Date(), moves: moves,
                              problem: screen.hasProblem ? AppModel.describe(screen.failure, log: false) : nil,
                              waits: screen.waits, name: screen.name, seal: { _ in false }, cancel: screen.can("MV7") ? {} : nil, done: { _ in false })
        })
    }
    #endif
}
