// SPDX-License-Identifier: AGPL-3.0-only

import AppIntents
import UIKit

/// The Home button as an action of the Shortcuts app: it fetches a copy
/// from another device that waits, or sends Text, by the same rule, and
/// says what it did, without opening the app. An app in the background
/// cannot read the clipboard, so the app's own shortcut (Shortcuts/CBB.plist,
/// for Back Tap, the Action button and Siri) runs Get Clipboard first and
/// hands its text over.
struct SyncClipboardIntent: AppIntent, ProgressReportingIntent {
    static let title: LocalizedStringResource = "Sync clipboard"
    static let description = IntentDescription("Fetches what another device copied in the last minute, or sends the text, as from Get Clipboard, to your devices.")
    static let openAppWhenRun = false
    /// It fetches a copy into the pasteboard and says where it came from,
    /// so it runs only on an unlocked phone: on a locked one, Siri and the
    /// Shortcuts app ask for Face ID or the passcode first.
    static let authenticationPolicy: IntentAuthenticationPolicy = .requiresAuthentication

    @Parameter(title: "Text")
    var text: String?

    /// While it waits for a computer, the system shows its progress (and,
    /// with Live Activities, the Dynamic Island says it connects).
    @MainActor
    func perform() async throws -> some IntentResult & ProvidesDialog {
        progress.totalUnitCount = 2
        // The shortcut is set up: Settings stop offering it (BackTapSection).
        UserDefaults.standard.set(true, forKey: BackTapSection.ranKey)
        let said = await AppModel.shared.syncFromShortcut(text: text, progress: progress)
        // With the app in front the gesture runs silently: Home shows the
        // copy already. The banner says what happened only when the app is
        // not on screen.
        let silent = UIApplication.shared.applicationState == .active
        return .result(dialog: IntentDialog(stringLiteral: silent ? "" : said))
    }
}
