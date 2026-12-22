// SPDX-License-Identifier: AGPL-3.0-only

import Foundation
import UserNotifications

/// Shows a push that arrives with the app closed, in the app's own words
/// (apps/l10n, place `ios-push`), never a string from the push: nothing
/// here opens its body yet (docs/bus.md, "Not built"), so it says only that
/// the group has news.
final class NotificationService: UNNotificationServiceExtension {
    override func didReceive(_ request: UNNotificationRequest, withContentHandler handler: @escaping (UNNotificationContent) -> Void) {
        let content = (request.content.mutableCopy() as? UNMutableNotificationContent) ?? UNMutableNotificationContent()
        content.title = ""
        content.body = String(localized: "New in your group. Open the app.")
        content.categoryIdentifier = ""
        content.userInfo = [:]
        handler(content)
    }
}
