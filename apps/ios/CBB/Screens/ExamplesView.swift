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
/// -screenExamples and the file's path, and with -screenSteps YES shows each
/// step once, and once with an error. Nothing is behind the buttons.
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
            let all = try Self.read(path)
            var seen: Set<String> = []
            screens = UserDefaults.standard.bool(forKey: "screenSteps") ? all.filter { seen.insert(Self.kind(of: $0)).inserted } : all
        } catch {
            fatalError("-screenExamples \(path): \(error)")
        }
        (self.why, self.newKey) = (why, newKey)
    }

    /// Each screen once, in the file's order, without its number. The logic
    /// gives a new recovery key once, and the app keeps it while the step lasts:
    /// so do the later screens of that step here.
    static func read(_ path: String) throws -> [SharedScreen] {
        let file = try JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: path))) as? [String: Any]
        let begins = file?["begins"] as? [String: [[String: Any]]] ?? [:]
        var (seen, shown): ([SharedScreen], [SharedScreen]) = ([], [])
        for example in file?["examples"] as? [[String: Any]] ?? [] {
            // A beginning may bring the key, and has inputs only.
            var key = (example["begin"] as? String).flatMap { begins[$0] }.flatMap(Self.key(in:))
            for json in (example["steps"] as? [[String: Any]] ?? []).compactMap({ $0["screen"] }) {
                var screen = try SharedScreen(jsonUTF8Data: JSONSerialization.data(withJSONObject: json))
                screen.version = 0
                key = Self.key(of: screen) ?? key
                guard !seen.contains(screen) else { continue }
                seen.append(screen)
                if let key {
                    if screen.move.step == .newKey { screen.move.key = key }
                    if screen.create.step == .key { screen.create.key = key }
                }
                shown.append(screen)
            }
        }
        return shown
    }

    private static func kind(of screen: SharedScreen) -> String {
        let step = switch screen.content {
        case let .move(it): "\(it.step)"
        case let .joining(it): "\(it.step)"
        case let .create(it): "\(it.step)"
        case let .leave(it): "\(it.step)"
        case nil: ""
        }
        return step + (screen.hasProblem ? " with an error" : "")
    }

    /// The new recovery key that the engine gave in these inputs.
    private static func key(in inputs: [[String: Any]]) -> Cbb_Api_V1_ProcessState.ShowRecovery? {
        inputs.lazy.compactMap { input -> Cbb_Api_V1_ProcessState.ShowRecovery? in
            guard let json = try? JSONSerialization.data(withJSONObject: input),
                  let read = try? Cbb_Api_V1_ScreenInput(jsonUTF8Data: json) else { return nil }
            let state = read.answer.processState
            return state.showRecovery.text.isEmpty ? nil : state.showRecovery
        }.first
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
        case .create: CreateView(screen: screen, problem: problem) { _ in }.scrollContentBackground(Self.background)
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
                    Section { Text(verbatim: problem).foregroundStyle(.red).accessibilityIdentifier("LV.problem") } header: { question.failed }
                }
            }
        }
        .formStyle(.grouped)
        .scrollContentBackground(Self.background)
    }

    /// The sheets of the Mac have the app's own background behind a form.
    private static var background: Visibility {
        #if os(macOS)
        .hidden
        #else
        .automatic
        #endif
    }
}
#endif
