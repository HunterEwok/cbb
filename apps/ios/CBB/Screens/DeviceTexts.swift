// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import Foundation
import SwiftUI

/// What to do about a command a device refused, by the catalogue's
/// word (docs/reference/errors.md, "Refused commands"); the device's own
/// text goes to the log and the error details.
func commandText(_ why: String, on device: String, _ bundle: Bundle) -> String {
    let d = device.isEmpty ? String(localized: "The device", bundle: bundle) : device
    switch why {
    case "paste_off": return String(localized: "Remote paste is off on \(d). Turn it on there: Settings, Advanced, Paste from other devices.", bundle: bundle)
    case "enter_off": return String(localized: "\(d) does not take Enter or line breaks. Send one line, or allow Enter there: Settings, Advanced, Paste from other devices.", bundle: bundle)
    case "console_off": return String(localized: "Only a text console is open on \(d), and pasting into consoles is off there.", bundle: bundle)
    case "app_closed": return String(localized: "Open the CBB app on \(d). On a Mac, also allow it in System Settings, Privacy & Security, Accessibility.", bundle: bundle)
    case "no_target", "no_user": return String(localized: "Nothing on \(d) can paste now: no one is signed in, or CBB does not run there.", bundle: bundle)
    case "paste_asked": return String(localized: "\(d) asks its user to allow pasting. Allow it there, then paste again.", bundle: bundle)
    case "paste_declined": return String(localized: "Pasting was not allowed on \(d). To be asked again, sign out there and sign in.", bundle: bundle)
    case "no_field": return String(localized: "Nothing on \(d) took the paste. Click in a text field there, then try again.", bundle: bundle)
    case "admin_window": return String(localized: "The window in front on \(d) runs as administrator, and CBB cannot paste into it. Choose another window there, then try again.", bundle: bundle)
    case "locked": return String(localized: "\(d) is locked, or no one is at it. Unlock it and try again.", bundle: bundle)
    case "busy", "late": return String(localized: "\(d) did not answer in time. Try again.", bundle: bundle)
    case "too_many": return String(localized: "Too many at once for \(d). Wait a moment and try again.", bundle: bundle)
    case "copy_missing": return String(localized: "The images or files did not reach \(d). Try again.", bundle: bundle)
    case "action_off": return String(localized: "This quick action is off on \(d). Its user turns it on there.", bundle: bundle)
    case "action_missing": return String(localized: "\(d) has no such quick action.", bundle: bundle)
    case "action_not_for_you": return String(localized: "\(d) runs this quick action only for other devices.", bundle: bundle)
    case "action_key_in_file": return String(localized: "\(d) runs this quick action only for devices whose keys are in hardware.", bundle: bundle)
    case "no_files": return String(localized: "\(d) does not take files.", bundle: bundle)
    case "too_large": return String(localized: "That is more than \(d) takes at once. Send less.", bundle: bundle)
    case "no_room": return String(localized: "\(d) has no room for more files: those that came before are not taken yet.", bundle: bundle)
    case "sync_off": return String(localized: "Sync is off on \(d). Turn it on there and try again.", bundle: bundle)
    case "no_command": return String(localized: "\(d) does not have this command.", bundle: bundle)
    case "no_answer": return String(localized: "No answer from \(d). It may have done it: look before you try again.", bundle: bundle)
    case "empty": return String(localized: "The clipboard holds no text.", bundle: bundle)
    // The cancel of a mute that the device keeps.
    case "stays": return String(localized: "\(d) refused the cancel: the change stays.", bundle: bundle)
    default: return String(localized: "\(d) refused it.", bundle: bundle)
    }
}

/// The title of a quick action: the presets in words, another by its name.
func actionTitle(_ id: String, _ bundle: Bundle) -> String {
    switch id {
    case "lock": String(localized: "Lock the screen", bundle: bundle)
    case "sleep": String(localized: "Sleep", bundle: bundle)
    case "reboot": String(localized: "Reboot", bundle: bundle)
    case "shutdown": String(localized: "Shut down", bundle: bundle)
    case "cancel-shutdown": String(localized: "Cancel the reboot or shutdown", bundle: bundle)
    case "restart": String(localized: "Restart CBB", bundle: bundle)
    case "keyboard-layout": String(localized: "Switch the keyboard's layout", bundle: bundle)
    default: id
    }
}

extension SharedScreen {
    /// The name of the device that the screen is about; empty for a screen
    /// about none.
    var about: String {
        switch content {
        case let .device(s): s.device.displayName.isEmpty ? s.device.name : s.device.displayName
        case let .paste(s): s.device.name
        default: ""
        }
    }

    /// Why the last step on the device did not work, where it has words of its
    /// own (docs/reference/errors.md, "Refused commands").
    func deviceText(_ bundle: Bundle) -> String? {
        guard hasProblem else { return nil }
        if name == Screens.DC.name, problem.code == "api/args" { return String(localized: "A name has 1 to 64 characters.", bundle: bundle) }
        guard problem.code.hasPrefix("command/") else { return nil }
        return commandText(device.stays ? "stays" : String(problem.code.dropFirst("command/".count)), on: about, bundle)
    }
}

/// Why nothing can be pressed while the engine is out of reach: in a form a
/// section of its own.
struct EngineAway: View {
    let screen: SharedScreen?
    @Environment(\.palette) private var palette

    var body: some View {
        if screen?.waits == .engine {
            MoveView.waiting(.engine)
                .foregroundStyle(palette.textDim)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("\(screen?.name ?? "").away")
        }
    }
}
