// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// The question of the screen LV (docs/scenario.md): this device leaves the
/// group, or ends it for every device as its main one. The shared logic says
/// which question it is (docs/screens.md). The iPhone app and the Mac app
/// share this file.
struct LeaveQuestion {
    let screen: SharedScreen
    /// Where the texts are that are no view's.
    let bundle: Bundle

    private typealias Name = Screens.LV
    private var leave: Cbb_Api_V1_LeaveScreen { screen.leave }
    private var names: String { leave.others.formatted(.list(type: .and)) }

    /// The button that says yes; nil where nothing is asked.
    var button: String? { screen.buttons.first?.name }

    var title: Text {
        switch leave.step {
        case .close: Text("Close the group?")
        case .behind: Text("Leave the group without closing it?")
        default: Text("Leave the group?")
        }
    }

    var action: Text {
        switch leave.step {
        case .close: Text("Close the group")
        case .behind: Text("Leave without closing")
        case .leave where !leave.closed: Text.hairSpaced(Text("Leave"))
        default: Text("Leave the group")
        }
    }

    var message: Text {
        switch leave.step {
        case .close:
            Text("This is the group's main device, so the group ends for every device: \(names). Devices that are on erase it now, those that are off when they next reach this device. Nothing undoes this. This device stays in the closed group until you leave it.")
        case .behind: Text(verbatim: behind.joined(separator: "\n\n"))
        case _ where leave.closed:
            Text("The group is closed. Devices that were off learn it only from this device: once it leaves, they do not. The keys and the group's data on this device are deleted; the settings stay.")
        default:
            #if os(iOS)
            Text("This device's keys and the group's data here are deleted; the settings stay. It can then join this group again or another one. The group keeps listing it until an admin removes it.")
            #else
            Text("This device's keys and the group's files here are deleted, and remote paste and the quick actions are turned off; the rest of the settings stay. It can then join this group or another one. The group lists it until an admin removes it.")
            #endif
        }
    }

    /// What leaving without closing means, by paragraph. The recovery key
    /// comes first, unless nobody kept one.
    var behind: [String] {
        var parts = [String(localized: "The key that closes the group is gone from this device for good, so the group cannot be closed.", bundle: bundle)]
        if leave.recovery {
            parts.append(String(localized: "If you have the group's recovery key, use it first: with it, another device of the group becomes the main one, and the group goes on.", bundle: bundle))
        }
        parts.append(String(localized: "If this device leaves now, the others do not hear of it. They keep the group, without a main device, until you leave it on each of them: \(names).", bundle: bundle))
        return parts
    }

    /// Why the group is as it was.
    var failed: Text { leave.step == .close ? Text("The group is not closed yet") : Text("This device did not leave the group") }

    /// What covers every other screen while the engine does it; nil else.
    static func covering(_ screen: SharedScreen, _ bundle: Bundle) -> String? {
        switch screen.wait.what {
        case .leaves: String(localized: "Leaving the group…", bundle: bundle)
        case .closes: String(localized: "Closing the group…", bundle: bundle)
        default: nil
        }
    }
}

/// Asks the questions of LV, one after the other, once `asks` is set. One
/// dialog asks them all, since a second one opened from the first never shows.
struct LeaveDialog: ViewModifier {
    @ObservedObject var screens: ScreenStore
    @Binding var asks: Bool
    let bundle: Bundle
    /// Why the last yes did nothing, in the app's words.
    let problem: (SharedScreen) -> String?
    /// Presses the button, and returns once the engine answered.
    let press: (String) async -> Void
    @State private var shown = false
    @State private var failed = false

    private var question: LeaveQuestion { LeaveQuestion(screen: screens.screens[Screens.LV.name] ?? SharedScreen(), bundle: bundle) }

    func body(content: Content) -> some View {
        let question = question
        content
            .onChange(of: asks) { _, now in
                guard now else { return }
                asks = false
                Task {
                    await screens.open(Screens.LV.name)
                    // A defect of the logic leaves no screen, and the app says so.
                    shown = self.question.button != nil
                }
            }
            .confirmationDialog(question.title, isPresented: $shown, titleVisibility: .visible) {
                if let button = question.button {
                    Button(role: .destructive) { Task { await yes(button) } } label: { question.action }
                        .accessibilityIdentifier(button)
                }
            } message: {
                question.message
            }
            .alert(question.failed, isPresented: $failed) {
                Button(role: .cancel) {} label: { Text("OK") }
            } message: {
                Text(verbatim: problem(question.screen) ?? "")
            }
    }

    private func yes(_ button: String) async {
        await press(button)
        let now = question
        if problem(now.screen) != nil { failed = true } else if let next = now.button, now.screen.can(next) { shown = true }
    }
}
