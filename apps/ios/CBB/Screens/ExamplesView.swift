// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBModel
import CBBScreens
import Foundation
import SwiftUI

#if DEBUG
/// The screens of the shared logic's examples (screens/examples), one after
/// the other, for the UI tests and for a look at every state (docs/screens.md),
/// in debug builds only: the app starts with it when launched with
/// -screenExamples and the file's path. Nothing is behind the buttons.
struct ExamplesView<NewKey: View>: View {
    private let screens: [SharedScreen]
    private let why: (ApiFailure) -> String
    private let newKey: (SharedScreen) -> NewKey
    @State private var at = 0

    /// Nil without the launch argument.
    init?(why: @escaping (ApiFailure) -> String, @ViewBuilder newKey: @escaping (SharedScreen) -> NewKey) {
        guard let path = UserDefaults.standard.string(forKey: "screenExamples") else { return nil }
        do {
            screens = try Self.read(path)
        } catch {
            fatalError("-screenExamples \(path): \(error)")
        }
        (self.why, self.newKey) = (why, newKey)
    }

    /// Each screen once, in the file's order, without its number.
    static func read(_ path: String) throws -> [SharedScreen] {
        let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as? [String: Any]
        let steps = (file?["examples"] as? [[String: Any]] ?? []).flatMap { $0["steps"] as? [[String: Any]] ?? [] }
        var seen: [SharedScreen] = []
        for json in steps.compactMap({ $0["screen"] }) {
            var screen = try SharedScreen(jsonUTF8Data: JSONSerialization.data(withJSONObject: json))
            screen.version = 0
            if !seen.contains(screen) { seen.append(screen) }
        }
        return seen
    }

    var body: some View {
        let screen = screens[at]
        VStack(spacing: 0) {
            Group {
                if screen.joining.step != .unspecified {
                    ScrollView {
                        JoiningView(screen: screen, problem: screen.hasProblem ? why(ApiFailure(screen.problem)) : nil,
                                    describe: { String(reflecting: $0) }) { _, _ in }
                            .padding(Tokens.spacingLarge)
                    }
                } else if screen.move.hasKey { newKey(screen) } else {
                    MoveView(screen: screen, problem: screen.hasProblem ? why(ApiFailure(screen.problem)) : nil) { _, _ in }
                }
            }
            .id(at)
            HStack {
                Text(verbatim: "\(at + 1)/\(screens.count)").accessibilityIdentifier("example.at")
                Spacer()
                Button { at = (at + 1) % screens.count } label: { Text(verbatim: "Next") }.accessibilityIdentifier("example.next")
            }
            .padding(Tokens.spacingMedium)
        }
        .background(AppBackground())
    }
}
#endif
