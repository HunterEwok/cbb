// SPDX-License-Identifier: AGPL-3.0-only

import UIKit

/// The long press on the app's icon (docs/apps.md, "Send as a secret"):
/// Send as a secret, the user's explicit choice, makes the app's opening
/// sync as the button does and send the clipboard's text as a secret. iOS
/// hands the action over before the app becomes active, so the opening
/// (AppModel.opened) sees it.
@MainActor
final class QuickActions: NSObject, UIWindowSceneDelegate {
    static let secret = "tools.cbb.secret"

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options: UIScene.ConnectionOptions) {
        if let item = options.shortcutItem { _ = Self.take(item) }
    }

    func windowScene(_ windowScene: UIWindowScene, performActionFor shortcutItem: UIApplicationShortcutItem,
                     completionHandler: @escaping (Bool) -> Void) {
        completionHandler(Self.take(shortcutItem))
    }

    /// Whether the item is one of the app's.
    @discardableResult
    static func take(_ item: UIApplicationShortcutItem, into model: AppModel = .shared) -> Bool {
        guard item.type == secret else { return false }
        model.secretPending = true
        return true
    }
}
