// SPDX-License-Identifier: AGPL-3.0-only

import UIKit

/// Keeps a phone's screen upright and lets a big one turn: an iPad, and the
/// inner screen of a foldable iPhone, where the system moves the toolbar to
/// the strip at the right edge in landscape. And hands push's device token
/// to PushSetup.
final class AppDelegate: NSObject, UIApplicationDelegate {
    func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        MainActor.assumeIsolated { PushSetup.shared.start() }
        return true
    }

    func application(_ application: UIApplication, didRegisterForRemoteNotificationsWithDeviceToken deviceToken: Data) {
        MainActor.assumeIsolated { PushSetup.shared.got(token: deviceToken) }
    }

    func application(_ application: UIApplication, didFailToRegisterForRemoteNotificationsWithError error: Error) {
        MainActor.assumeIsolated { PushSetup.shared.failed(error) }
    }

    /// A background push from the push service: a challenge ("k"), kept
    /// for this phone's send key so that the group registers again; or a
    /// body ("c") the sender marked silent, a copy or an event the person
    /// needs no notification for. For a body the app wakes its group for
    /// the half minute iOS gives it, takes what the group holds now, the
    /// copy among it, and hands over what it has itself not yet given: the
    /// next gesture finds the copy without waiting.
    func application(_ application: UIApplication, didReceiveRemoteNotification userInfo: [AnyHashable: Any],
                     fetchCompletionHandler completionHandler: @escaping (UIBackgroundFetchResult) -> Void) {
        let challenge = (userInfo["k"] as? String).flatMap { Data(base64Encoded: $0) }
        let body = userInfo["c"] is String
        guard challenge != nil || body else {
            completionHandler(.noData)
            return
        }
        MainActor.assumeIsolated {
            if let challenge { PushSetup.shared.challenge(challenge) }
            guard body else {
                completionHandler(.newData)
                return
            }
            Task { @MainActor in
                await AppModel.shared.refreshInBackground(wait: .seconds(20), records: .seconds(3))
                completionHandler(.newData)
            }
        }
    }

    /// The scene's delegate hears the long press on the icon's quick
    /// actions (QuickActions.swift).
    func application(_ application: UIApplication, configurationForConnecting connectingSceneSession: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let c = UISceneConfiguration(name: nil, sessionRole: connectingSceneSession.role)
        c.delegateClass = QuickActions.self
        return c
    }

    func application(_ application: UIApplication, supportedInterfaceOrientationsFor window: UIWindow?) -> UIInterfaceOrientationMask {
        guard let window else { return .portrait }
        return Self.mask(idiom: UIDevice.current.userInterfaceIdiom, regular: window.traitCollection.horizontalSizeClass == .regular)
    }

    /// Upright on a small screen, every way but upside down on a big one;
    /// an iPad turns every way.
    static func mask(idiom: UIUserInterfaceIdiom, regular: Bool) -> UIInterfaceOrientationMask {
        if idiom == .pad { return .all }
        return regular ? .allButUpsideDown : .portrait
    }
}
