// SPDX-License-Identifier: AGPL-3.0-only

import AppKit

/// The app after its own update. cbb update puts the new CBB.app in place
/// while the old one runs (docs/design.md, "Updates"); the app notices that
/// the bundle on disk is of another version than itself and opens anew.
@MainActor
enum AppUpdate {
    /// The launch argument (-QuietLaunch YES) of an app that opened itself
    /// anew: it stays in the menu bar, as at login.
    static let quietKey = "QuietLaunch"

    /// How often the app looks at its bundle; one small file is read.
    private static let every: TimeInterval = 600
    private static let running = version(Bundle.main.infoDictionary ?? [:])
    private static var timer: Timer?
    private static var opening = false

    /// The version and build an Info.plist names; nil without them.
    nonisolated static func version(_ info: [String: Any]) -> String? {
        guard let version = info["CFBundleShortVersionString"] as? String,
              let build = info["CFBundleVersion"] as? String else { return nil }
        return "\(version) (\(build))"
    }

    /// Whether the app in the bundle at url is another one than running. A
    /// bundle that cannot be read, as while it is being replaced, is not.
    nonisolated static func replaced(_ running: String?, at url: URL) -> Bool {
        let plist = url.appendingPathComponent("Contents/Info.plist")
        guard let running, let data = try? Data(contentsOf: plist),
              let info = try? PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any],
              let now = version(info) else { return false }
        return now != running
    }

    /// Looks for an update made in the background, by cbb update's daily
    /// check, from now on.
    static func watch() {
        guard timer == nil, running != nil else { return }
        let t = Timer(timeInterval: every, repeats: true) { _ in
            Task { @MainActor in
                // The person is not interrupted: with the window open, the
                // next look after it closes does it.
                if !inUse { openAnew(quietly: true) }
            }
        }
        t.tolerance = every / 2
        RunLoop.main.add(t, forMode: .common)
        timer = t
    }

    private static var inUse: Bool {
        NSApp.isActive || NSApp.windows.contains { $0.isVisible && $0.canBecomeMain }
    }

    /// Opens the new app and ends this one, when the bundle was replaced.
    /// When macOS does not open it, this one goes on.
    static func openAnew(quietly: Bool) {
        let url = Bundle.main.bundleURL
        guard !opening, replaced(running, at: url) else { return }
        opening = true
        let how = NSWorkspace.OpenConfiguration()
        how.createsNewApplicationInstance = true
        how.activates = !quietly
        if quietly { how.arguments = ["-\(quietKey)", "YES"] }
        NSWorkspace.shared.openApplication(at: url, configuration: how) { _, error in
            Task { @MainActor in
                opening = false
                if let error {
                    MacModel.log.error("the updated app did not open: \(String(describing: error), privacy: .public)")
                } else {
                    NSApp.terminate(nil)
                }
            }
        }
    }
}
