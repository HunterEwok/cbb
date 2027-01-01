// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import CBBScreens
import ServiceManagement
import SwiftUI

/// The Mac app: a menu bar item and a window over the cbb service, which
/// syncs the clipboard by itself (docs/apps.md, The Mac app). Like the tray
/// app on Windows and Linux it lives in the menu bar: no Dock icon
/// (LSUIElement) and it starts at login. Opened by the person it shows its
/// window; at login it stays in the menu bar. Closing the window leaves it
/// there. While the window is open it is an ordinary app (MainView).
@main
struct CBBMacApp: App {
    @NSApplicationDelegateAdaptor(LaunchDelegate.self) private var launch
    @StateObject private var model = MacModel()

    var body: some Scene {
        Window(Text("CBB"), id: "main") {
            window.environmentObject(model).modifier(Themed())
        }
        .defaultSize(width: 920, height: 620)
        .commands {
            SettingsCommand(model: model)
            WindowCommands(model: model)
        }

        MenuBarExtra {
            MenuContent().environmentObject(model)
        } label: {
            TrayLabel().environmentObject(model)
                // cbb:// links the system opened in the app (MacModel.open).
                .onReceive(NotificationCenter.default.publisher(for: LaunchDelegate.openedLink)) { n in
                    if let url = n.object as? URL { model.open(url) }
                }
        }
    }
}

extension CBBMacApp {
    @ViewBuilder fileprivate var window: some View {
        #if DEBUG
        // The examples of the shared screens (docs/screens.md), when asked for.
        if let examples = ExamplesView(why: { MacModel.describe($0) }, newKey: { screen in
            let moves = screen.move.hasKey, key = moves ? screen.move.key : screen.create.key
            NewGroupSheet(sheet: .init(lines: key.text, qr: key.qr), moves: moves,
                          problem: screen.hasProblem ? MacModel.describe(ApiFailure(screen.problem)) : nil,
                          waits: screen.waits, name: screen.name, seal: { _ in false }, cancel: screen.can("MV7") ? {} : nil, done: { _ in })
        }) {
            examples
        } else {
            MainView()
        }
        #else
        MainView()
        #endif
    }
}

/// The app menu's "Settings…" (Command-comma): Settings are a sheet on the
/// window rather than a window of their own, so it opens the window with
/// them.
struct SettingsCommand: Commands {
    let model: MacModel
    @Environment(\.openWindow) private var openWindow

    var body: some Commands {
        CommandGroup(replacing: .appSettings) {
            Button {
                openWindow(id: "main")
                NSApp.activate(ignoringOtherApps: true)
                model.settingsShown = true
            } label: { Text("Settings…") }
                .keyboardShortcut(",")
        }
    }
}

/// The window's menu commands, as a Mac app keeps them: File, Add a Device
/// (Command-N); Edit, Find (Command-F); and in View how the devices show
/// (Command-1 to 3, as Finder's views) and the tiles' size, as Apple's
/// Home offers large and small tiles.
struct WindowCommands: Commands {
    @ObservedObject var model: MacModel
    @AppStorage(DeviceLayout.key) private var layout = DeviceLayout.tiles.rawValue
    @AppStorage(TileSize.key) private var tileSize = TileSize.automatic.rawValue

    var body: some Commands {
        CommandGroup(replacing: .newItem) {
            Button { model.joins = .init(screen: Screens.AD.name) } label: { Text("Add a Device…") }
                .keyboardShortcut("n")
                .disabled(!model.inGroup || !model.isAdmin)
        }
        CommandGroup(after: .textEditing) {
            Button { model.findAsked = true } label: { Text("Find Devices") }
                .keyboardShortcut("f")
                .disabled(!model.inGroup)
        }
        CommandGroup(before: .toolbar) {
            ForEach(DeviceLayout.allCases) { l in
                Toggle(isOn: Binding(get: { layout == l.rawValue }, set: { if $0 { layout = l.rawValue } })) { Text(l.title) }
                    .keyboardShortcut(l.shortcut)
            }
            Divider()
            ForEach(TileSize.allCases) { t in
                Toggle(isOn: Binding(get: { tileSize == t.rawValue }, set: { if $0 { tileSize = t.rawValue } })) { Text(t.title) }
                    .disabled(layout != DeviceLayout.tiles.rawValue)
            }
            Divider()
        }
    }
}

/// The menu bar item's glyph. It is drawn at launch, the menu only when it
/// opens, so it starts the model, and it opens the window once when the
/// first status says this Mac is in no group, so that the start window
/// greets the user after the install.
struct TrayLabel: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.openWindow) private var openWindow
    @State private var checked = false

    var body: some View {
        Image(model.trayImage)
            .onAppear { model.start() }
            // A click on a refusal's notification asks for the window.
            // Opened again while it runs (LaunchDelegate).
            .onReceive(NotificationCenter.default.publisher(for: LaunchDelegate.reopened)) { _ in
                model.showWindow()
            }
            .onChange(of: model.windowAsked) { _, asked in
                guard asked else { return }
                model.windowAsked = false
                openWindow(id: "main")
                NSApp.activate(ignoringOtherApps: true)
            }
            .onChange(of: model.status) { _, status in
                guard !checked, let status else { return }
                checked = true
                if status.group.isEmpty {
                    openWindow(id: "main")
                    NSApp.activate(ignoringOtherApps: true)
                }
            }
    }
}

/// Shows the window when the person opens the app (Finder, Launchpad,
/// Spotlight, or the app again while it runs), as menu bar apps such as
/// Dropbox and Tailscale do, and keeps it closed when macOS starts the app
/// at login; makes the app a login item the first time it runs. The
/// argument -WindowAtLaunch YES, for the UI tests, keeps the window and a
/// Dock icon with the menu bar, as an ordinary app, and leaves the login
/// items alone.
final class LaunchDelegate: NSObject, NSApplicationDelegate {
    /// Posted with each cbb:// link the system hands the app.
    static let openedLink = Notification.Name("tools.cbb.mac.openedLink")
    /// Posted when the person opens the app again while it runs.
    static let reopened = Notification.Name("tools.cbb.mac.reopened")

    func application(_ application: NSApplication, open urls: [URL]) {
        for url in urls { NotificationCenter.default.post(name: Self.openedLink, object: url) }
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        if UserDefaults.standard.bool(forKey: "WindowAtLaunch") {
            NSApp.setActivationPolicy(.regular)
            NSApp.activate(ignoringOtherApps: true)
            return
        }
        AppUpdate.watch()
        if Self.launchedAtLogin(notification) || UserDefaults.standard.bool(forKey: AppUpdate.quietKey) {
            DispatchQueue.main.async {
                for w in NSApp.windows where w.identifier?.rawValue.hasPrefix("main") == true {
                    w.close()
                }
            }
        } else {
            NSApp.activate(ignoringOtherApps: true)
        }
        LoginItem.registerOnce()
    }

    /// The Dock, Finder or Spotlight opened the app while it runs with no
    /// window: the window comes back.
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag { NotificationCenter.default.post(name: Self.reopened, object: nil) }
        return true
    }

    /// Whether macOS started the app as a login item: the launch's Apple
    /// event says so.
    static func launchedAtLogin(_ notification: Notification) -> Bool {
        if let launch = notification.userInfo?[NSApplication.launchIsDefaultUserInfoKey] as? Bool, !launch {
            return false
        }
        guard let event = NSAppleEventManager.shared().currentAppleEvent else { return false }
        return event.eventID == kAEOpenApplication
            && event.paramDescriptor(forKeyword: keyAEPropData)?.enumCodeValue == keyAELaunchedAsLogInItem
    }
}

/// The app as a login item (SMAppService), on by default; Settings turns
/// it off and on.
enum LoginItem {
    static let askedKey = "LoginItemSet"

    static var isOn: Bool { SMAppService.mainApp.status == .enabled }

    /// Registers the app once, on its first run; later the user's choice
    /// in Settings, or in System Settings, Login Items, stands.
    static func registerOnce() {
        guard !UserDefaults.standard.bool(forKey: askedKey) else { return }
        UserDefaults.standard.set(true, forKey: askedKey)
        set(true)
    }

    /// Turns the login item on or off; nil when it worked, else why not.
    @discardableResult
    static func set(_ on: Bool) -> String? {
        do {
            if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
            return nil
        } catch {
            return error.localizedDescription
        }
    }
}
