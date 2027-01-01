// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import Foundation
import UserNotifications

/// The commands this Mac refused for a switch its user can turn on here
/// (docs/apps.md, "Refused commands"): the service keeps each as a notice of
/// kind refused, the window shows it with Allow, and a new one is also a
/// notification with Allow, as it needs the user. Nothing else this app does
/// is a notification: routine work tells nobody.
enum Refusals {
    static let category = "refused"
    static let allow = "allow"

    /// What Allow turns on for a refusal's word; nil for one the app cannot
    /// turn on (a quick action).
    enum Lift {
        case paste, enter, console, accessibility
    }

    static func lift(_ why: String) -> Lift? {
        switch why {
        case "paste_off": .paste
        case "enter_off": .enter
        case "console_off": .console
        case "app_closed": .accessibility
        default: nil
        }
    }

    /// The registered category, with Allow, which opens the app.
    static func register() {
        let allow = UNNotificationAction(identifier: allow, title: String(localized: "Allow"), options: [.foreground, .authenticationRequired])
        let c = UNNotificationCategory(identifier: category, actions: [allow], intentIdentifiers: [])
        UNUserNotificationCenter.current().setNotificationCategories([c])
    }

    /// The notices shown as notifications already, so that each is one
    /// notification only, also after the app starts again.
    private static let shownKey = "RefusalsNotified"

    /// Posts a notification for each refusal not posted before, and takes
    /// back those of notices gone (allowed or hidden here or in the window).
    static func notify(_ notices: [Cbb_Api_V1_Notice], names: [String: String]) {
        let refused = notices.filter { $0.kind == "refused" }
        let ids = Set(refused.map(\.id))
        let shown = Set(UserDefaults.standard.stringArray(forKey: shownKey) ?? [])
        let center = UNUserNotificationCenter.current()
        let gone = shown.subtracting(ids)
        if !gone.isEmpty { center.removeDeliveredNotifications(withIdentifiers: Array(gone)) }
        let new = refused.filter { !shown.contains($0.id) }
        UserDefaults.standard.set(Array(ids), forKey: shownKey)
        guard !new.isEmpty else { return }
        center.requestAuthorization(options: [.alert, .sound]) { yes, error in
            if let error { MacModel.log.error("notifications: \(String(describing: error), privacy: .public)") }
            guard yes else { return }
            for n in new {
                let content = UNMutableNotificationContent()
                content.body = refusedText(n, names: names, .main)
                content.userInfo = ["notice": n.id, "why": n.args["why"] ?? ""]
                if lift(n.args["why"] ?? "") != nil { content.categoryIdentifier = category }
                center.add(UNNotificationRequest(identifier: n.id, content: content, trigger: nil)) { error in
                    if let error { MacModel.log.error("notification: \(String(describing: error), privacy: .public)") }
                }
            }
        }
    }
}

/// Answers a refusal's notification: Allow turns the switch on, a click
/// opens the window.
final class RefusalAnswers: NSObject, UNUserNotificationCenterDelegate, @unchecked Sendable {
    static let shared = RefusalAnswers()
    weak var model: MacModel?

    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
        [.banner, .sound]
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse) async {
        let info = response.notification.request.content.userInfo
        guard let id = info["notice"] as? String, let why = info["why"] as? String else { return }
        let allow = response.actionIdentifier == Refusals.allow
        await MainActor.run {
            guard let model else { return }
            if allow {
                Task { await model.lift(why: why, notice: id) }
            } else {
                model.showWindow()
            }
        }
    }
}
