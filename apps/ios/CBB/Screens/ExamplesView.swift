// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import Foundation
import SwiftUI
#if os(iOS)
import UIKit
#endif

#if DEBUG
/// The screens of the shared logic's examples (screens/examples), one after
/// the other, for the UI tests and for a look at every state (docs/screens.md),
/// in debug builds only: the app starts with it when launched with
/// -screenExamples and the files' paths, a colon between two, and with
/// -screenSteps YES shows each step once, and once with an error, page by page
/// where it is longer than the window. Nothing is behind the buttons.
struct ExamplesView<NewKey: View>: View {
    /// The new recovery key of a screen, if this step has it.
    static func key(of screen: SharedScreen) -> Cbb_Api_V1_ProcessState.ShowRecovery? {
        screen.move.hasKey ? screen.move.key : screen.create.hasKey ? screen.create.key : nil
    }

    private let screens: [SharedScreen]
    /// Each screen's file, and its place there: "mv 3/21".
    private let places: [String]
    private let steps = UserDefaults.standard.bool(forKey: "screenSteps")
    private let why: (ApiFailure) -> String
    private let newKey: (SharedScreen) -> NewKey
    @State private var at = 0
    @State private var page = 1

    /// Nil without the launch argument.
    init?(why: @escaping (ApiFailure) -> String, @ViewBuilder newKey: @escaping (SharedScreen) -> NewKey) {
        guard let paths = UserDefaults.standard.string(forKey: "screenExamples") else { return nil }
        var (screens, places): ([SharedScreen], [String]) = ([], [])
        for path in paths.split(separator: ":").map(String.init) {
            do {
                var shown = try Self.read(path), seen: Set<String> = []
                if steps {
                    shown = shown.filter { seen.insert(Self.step(of: $0) + ($0.hasProblem ? " with an error" : "")).inserted }
                }
                let file = URL(fileURLWithPath: path).deletingPathExtension().lastPathComponent
                screens += shown
                places += shown.indices.map { "\(file) \($0 + 1)/\(shown.count)" }
            } catch {
                fatalError("-screenExamples \(path): \(error)")
            }
        }
        (self.screens, self.places) = (screens, places)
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

    /// What the screen shows, in a word for the names of pictures.
    static func step(of screen: SharedScreen) -> String {
        switch screen.content {
        case let .move(s): "\(s.step)"
        case let .joining(s): "\(s.step)"
        case let .create(s): "\(s.step)"
        case let .leave(s): "\(s.step)"
        case let .send(s): "\(s.step)"
        case let .files(s): s.hasOpened ? "opened" : s.came.isEmpty && s.coming.isEmpty && s.going.isEmpty ? "empty" : "cards"
        case let .device(s):
            // A card without buttons has nothing to show on this device and on one whom an admin may do nothing to.
            s.left ? "left" : s.hasWaits ? "waits" : screen.buttons.isEmpty && (s.manages || s.device.self_p) && !s.device.standing.muted ? "empty" : "card"
        case let .copies(s): s.alone ? "alone" : "copies"
        case let .notices(s): s.notices.isEmpty ? "empty" : s.notices.map(\.notice.kind).joined(separator: "+")
        case let .home(s): "\(s.mark)"
        case let .why(s): s.over ? "over" : s.reasons.map(\.why.code).joined(separator: "+")
        case let .server(s): s.hasNext ? "next" : s.main ? "main" : "other"
        case .paste: "paste"
        case nil: "none"
        }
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
        let screen = screens[at], problem = screen.hasProblem ? why(screen.failure) : nil
        VStack(spacing: 0) {
            Group {
                if Self.key(of: screen) != nil { newKey(screen) } else { ExampleScreen(screen: screen, problem: problem) { error, _ in why(ApiFailure(error)) } }
            }
            .id(at)
            HStack {
                Text(verbatim: places[at] + (page > 1 ? " page \(page)" : "")).accessibilityIdentifier("example.at")
                Spacer()
                Button { next() } label: { Text(verbatim: "Next") }.accessibilityIdentifier("example.next")
            }
            // At the largest text too it leaves the window to the screen.
            .dynamicTypeSize(.large)
            .padding(Tokens.spacingMedium)
        }
        .background(AppBackground())
        .environment(\.usesCamera, false)
    }

    private func next() {
        if steps, Self.turn() { page += 1 } else { (at, page) = ((at + 1) % screens.count, 1) }
    }

    /// Brings the next page of the screen, with the end of this one at its top;
    /// false where the screen ends. At once: a test waits for every movement.
    private static func turn() -> Bool {
        #if os(iOS)
        func scrolls(in view: UIView) -> [UIScrollView] {
            (view as? UIScrollView).map { [$0] } ?? view.subviews.flatMap(scrolls)
        }
        let windows = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.flatMap(\.windows)
        guard let scroll = windows.flatMap(scrolls).max(by: { $0.bounds.height * $0.bounds.width < $1.bounds.height * $1.bounds.width }) else { return false }
        let inset = scroll.adjustedContentInset, from = scroll.contentOffset
        let end = scroll.contentSize.height + inset.bottom - scroll.bounds.height
        let to = min(from.y + 0.7 * (scroll.bounds.height - inset.top - inset.bottom), end)
        guard to > from.y + 1 else { return false }
        scroll.setContentOffset(CGPoint(x: from.x, y: to), animated: false)
        scroll.layoutIfNeeded()
        return true
        #else
        return false
        #endif
    }
}

/// A screen of the shared logic as the apps draw it, without what each app has
/// around it. The dialog of LV lies here as a list, which a picture can show.
struct ExampleScreen: View {
    let screen: SharedScreen
    let problem: String?
    /// Why files did not go to a device.
    let why: (Cbb_Api_V1_Error, String) -> String

    var body: some View {
        switch screen.content {
        case .files where screen.files.hasOpened:
            OpenedFilesView(screen: screen, problem: problem) { _ in }.scrollContentBackground(Self.background)
        case .files:
            ScrollView {
                VStack(spacing: Tokens.spacingMedium) {
                    FilesCards(screen: screen, problem: problem, why: why, open: { _ in }, press: { _, _ in })
                    Spacer(minLength: 0)
                }
                .padding(Tokens.spacingLarge)
            }
        case .send: SendFilesView(screen: screen) { _, _ in }.scrollContentBackground(Self.background)
        case .joining:
            ScrollView {
                JoiningView(screen: screen, problem: problem, describe: { String(reflecting: $0) }) { _, _ in }.padding(Tokens.spacingLarge)
            }
        case .create: CreateView(screen: screen, problem: problem) { _ in }
        case .leave: leave
        case .device:
            part {
                DeviceCard(screen: screen, problem: problem, bundle: .main, paste: Self.pastes ? {} : nil, press: { _, _ in }) { icon in Button {} label: { icon } }
            }
        case .paste:
            #if os(iOS)
            PasteForm(screen: screen, device: screen.about, problem: problem, cancel: {}, paste: { _ in }, photo: { _, _ in }, files: { _, _ in })
            #else
            // The Mac pastes on no device (docs/parity.md).
            EmptyView()
            #endif
        case .copies: CopiesForm(screen: screen, problem: problem) { _, _ in }
        case .notices:
            part {
                NoticesCard(screen: screen, problem: problem, names: [:], bundle: .main, go: { _ in }, press: { _, _ in }) { _ in EmptyView() }
            }
        case .home: part { home }
        case .why: WhyForm(screen: screen, problem: problem, details: false, go: { _ in }, updates: !Self.pastes) { _ in }
        case .server: ServerForm(screen: screen, problem: problem) { _, _ in }
        default: MoveView(screen: screen, problem: problem) { _, _ in }
        }
    }

    /// A part of a window, which has no scroll view of its own.
    private func part(@ViewBuilder _ content: () -> some View) -> some View {
        ScrollView {
            VStack(alignment: .leading, spacing: Tokens.spacingMedium) { content() }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(Tokens.spacingLarge)
        }
    }

    /// The switches and the mark of Home, with its question as a list.
    @ViewBuilder private var home: some View {
        ConnectionMark(state: Connection(screen))
        SyncSwitches(screen: screen) { _ in }
        if let problem { Text(verbatim: problem).foregroundStyle(.red).accessibilityIdentifier("HM.problem") }
        if screen.home.asks {
            InternetQuestion.title.font(.headline)
            InternetQuestion.message
            Button {} label: { Text("Turn on") }.disabled(!screen.can(Screens.HM.agree)).accessibilityIdentifier(Screens.HM.agree)
            Button(role: .cancel) {} label: { Text("Cancel") }.disabled(!screen.can(Screens.HM.decline)).accessibilityIdentifier(Screens.HM.decline)
        }
    }

    /// The phone pastes on a computer, and the App Store updates it.
    private static var pastes: Bool {
        #if os(iOS)
        true
        #else
        false
        #endif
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
                    if screen.leave.step == .behind {
                        VStack(alignment: .leading, spacing: Tokens.spacingMedium) {
                            ForEach(question.behind, id: \.self) { Text(verbatim: $0).fixedSize(horizontal: false, vertical: true) }
                        }
                    } else {
                        question.message.fixedSize(horizontal: false, vertical: true)
                    }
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
