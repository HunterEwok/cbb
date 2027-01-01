// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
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
    /// The new recovery key of a screen, if this step has it.
    static func key(of screen: SharedScreen) -> Cbb_Api_V1_ProcessState.ShowRecovery? {
        screen.move.hasKey ? screen.move.key : screen.create.hasKey ? screen.create.key : nil
    }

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
        let screen = screens[at], problem = screen.hasProblem ? why(ApiFailure(screen.problem)) : nil
        VStack(spacing: 0) {
            Group {
                if Self.key(of: screen) != nil { newKey(screen) } else { ExampleScreen(screen: screen, problem: problem) }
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

/// A screen of the shared logic as the apps draw it, without what each app has
/// around it. The dialog of LV lies here as a list, which a picture can show.
struct ExampleScreen: View {
    let screen: SharedScreen
    let problem: String?

    var body: some View {
        switch screen.content {
        case .joining:
            ScrollView {
                JoiningView(screen: screen, problem: problem, describe: { String(reflecting: $0) }) { _, _ in }.padding(Tokens.spacingLarge)
            }
        case .create: CreateView(screen: screen, problem: problem) { _ in }
        case .leave: leave
        default: MoveView(screen: screen, problem: problem) { _, _ in }
        }
    }

    private var leave: some View {
        let question = LeaveQuestion(screen: screen, bundle: .main)
        return Form {
            if let text = LeaveQuestion.covering(screen, .main) {
                HStack {
                    ProgressView()
                    Text(verbatim: text)
                }
                .accessibilityElement(children: .combine)
                .accessibilityIdentifier("LV.wait")
            } else if let button = question.button {
                Section {
                    Button(role: .destructive) {} label: { question.action }
                        .disabled(!screen.can(button))
                        .accessibilityIdentifier(button)
                } header: {
                    question.title
                } footer: {
                    question.message.fixedSize(horizontal: false, vertical: true)
                }
                if let problem {
                    Section { Text(verbatim: problem).accessibilityIdentifier("LV.problem") } header: { question.failed }
                }
            }
        }
        .formStyle(.grouped)
    }
}
#endif
