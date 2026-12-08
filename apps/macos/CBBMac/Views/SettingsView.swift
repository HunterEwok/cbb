// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import AppKit
import SwiftUI

/// The app's settings, laid out as the iPhone's (docs/apps.md, "The
/// reference apps"): the look (light or dark, the colour, the language) as
/// icons in a row, opening at sign-in, the advanced ones behind a switch
/// (remote paste, the group's lifetimes and admin keys, moving the group
/// here with its recovery key, and last, behind a switch of their
/// own for the root and the admins, the servers and strict networks), and
/// about, where seven clicks on the
/// version show the switch for error details. Why it does not sync is no
/// setting: the window shows it while something is wrong. A sheet
/// on the window, as the tray app's dialog, so that they belong to the app
/// rather than float on their own; every row fits its width, a long
/// version cut in the middle.
struct SettingsView: View {
    /// The sheet's width; its rows never ask for more.
    static let width: CGFloat = 460
    /// The window's height: a sheet taller than its window hangs past it,
    /// off the window's centre, so past it the form scrolls.
    var maxHeight: CGFloat = 0

    @EnvironmentObject private var model: MacModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.palette) private var palette
    @AppStorage(ThemeChoice.key) private var theme = Tokens.themes[0].name
    @AppStorage(Appearance.key) private var appearance = Appearance.system.rawValue
    @AppStorage("ShowErrorDetails") private var errorDetails = MacModel.showsErrorDetails
    @AppStorage("AdvancedSettings") private var advanced = false
    @AppStorage("RelaySettings") private var servers = false
    @State private var atLogin = LoginItem.isOn
    @State private var loginError: String?
    @State private var language = AppLanguage.chosen
    @State private var versionClicks = 0
    @State private var recovering = false
    @State private var leaving = false

    var body: some View {
        VStack(spacing: 0) {
            form
            HStack {
                Spacer()
                Button { dismiss() } label: { Text("Done") }
                    .keyboardShortcut(.defaultAction)
                    .accessibilityIdentifier("settingsDone")
            }
            .padding([.horizontal, .bottom], Tokens.spacingLarge)
        }
        .frame(width: Self.width)
        // Its own height up to the window's, less the room macOS keeps
        // around a sheet; the form scrolls past it.
        .frame(maxHeight: maxHeight > 0 ? max(maxHeight - 48, 320) : .infinity)
        .fixedSize(horizontal: false, vertical: true)
        .sheet(isPresented: $recovering) { RecoverySheet().environmentObject(model).modifier(Themed()) }
    }

    /// The choices of a lifetime, as on the phones (D-129).
    static let ttlChoices: [Int64] = [60_000, 300_000, 900_000, 1_800_000, 3_600_000]
    static let secretTTLChoices: [Int64] = [5_000, 15_000, 30_000, 60_000]

    /// The choices of a picker, with the group's own when it is none of them.
    static func choices(_ base: [Int64], _ current: Int64) -> [Int64] {
        base.contains(current) ? base : (base + [current]).sorted()
    }

    static func lifetime(_ ms: Int64) -> String {
        Duration.milliseconds(ms).formatted(.units(allowed: [.hours, .minutes, .seconds], width: .wide))
    }

    /// The group's settings, as the phones have them: how long a copy and a
    /// secret live, for an admin, and which keys may be admins, on the main
    /// device. Each choice signs a record through cbb.
    @ViewBuilder private var groupSection: some View {
        let ttl = model.status?.ttlMS ?? 300_000, secret = model.status?.secretTTLMS ?? 60_000
        Section {
            Picker(selection: Binding(get: { ttl }, set: { new in Task { await model.setTTL(copyMS: new, secretMS: nil) } })) {
                ForEach(Self.choices(Self.ttlChoices, ttl), id: \.self) { ms in Text(verbatim: Self.lifetime(ms)).tag(ms) }
            } label: { Text("Copy lifetime") }
            Picker(selection: Binding(get: { secret }, set: { new in Task { await model.setTTL(copyMS: nil, secretMS: new) } })) {
                ForEach(Self.choices(Self.secretTTLChoices, secret), id: \.self) { ms in Text(verbatim: Self.lifetime(ms)).tag(ms) }
            } label: { Text("Secret lifetime") }
            if model.isRoot {
                // D-151: an admin's key is always in hardware; the root may
                // require its maker's proof of it too.
                Toggle(isOn: Binding(get: { model.status?.keyLevel == .keyProven }, set: { on in
                    Task { await model.setKeyLevel(on ? .keyProven : .keyHardware) }
                })) { Text("Require attestation") }
            }
        } header: { Text("Group") } footer: {
            if model.isRoot {
                Text("Only a device whose maker proves that its key is in hardware may be the main device or an admin. Admins already in the group stay.")
            }
        }
        .disabled(model.busy)
    }

    private var form: some View {
        Form {
            // What the last change made here said, a refusal above all:
            // the sheet shows it, not only the window behind it.
            if let note = model.message {
                Section {
                    HStack(alignment: .top) {
                        Text(verbatim: note).textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
                        Spacer(minLength: 0)
                        Button { model.message = nil } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(palette.textDim) }
                            .buttonStyle(.plain)
                            .help(Text("Close"))
                            .accessibilityLabel(Text("Close"))
                    }
                }
            }
            Section {
                HStack(spacing: Tokens.spacingMedium) {
                    Picker(selection: $appearance) {
                        ForEach(Appearance.allCases) { a in
                            Image(systemName: a.macSymbol).accessibilityLabel(Text(a.title)).help(Text(a.title)).tag(a.rawValue)
                        }
                    } label: { Text("Appearance") }
                        .pickerStyle(.segmented)
                        .labelsHidden()
                        .fixedSize()
                    Spacer()
                }
                // Each look with its name under it, as on the iPhone.
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 72), spacing: Tokens.spacingSmall)], spacing: Tokens.spacingMedium) {
                    ForEach(Tokens.themes, id: \.name) { t in
                        let p = (Appearance(rawValue: appearance) ?? .system).palette(t.name, for: palette.dark ? .dark : .light)
                        let chosen = t.name == theme
                        Button { theme = t.name } label: {
                            VStack(spacing: 4) {
                                ThemeSwatch(palette: p).frame(width: 26, height: 26)
                                    .overlay(Circle().stroke(chosen ? palette.accent : palette.line, lineWidth: 2).padding(-3))
                                Text(ThemeChoice.title(t.name))
                                    .font(.caption).multilineTextAlignment(.center)
                                    .foregroundStyle(chosen ? palette.text : palette.textDim)
                                    .fixedSize(horizontal: false, vertical: true)
                            }
                            .frame(maxWidth: .infinity)
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text(ThemeChoice.title(t.name)))
                        .accessibilityAddTraits(chosen ? .isSelected : [])
                    }
                }
                // A row of its own with its word, as in System Settings,
                // rather than a bare menu beside the look.
                Picker(selection: Binding(get: { language }, set: { language = $0; AppLanguage.choose($0) })) {
                    Text("System language").tag("")
                    ForEach(AppLanguage.available, id: \.self) { l in Text(verbatim: AppLanguage.name(l)).tag(l) }
                } label: { Text("Language") }
                if language != AppLanguage.running {
                    LabeledContent {
                        Button { AppLanguage.reopen() } label: { Text("Reopen CBB") }
                    } label: {
                        Text("The new language shows once CBB opens again.").foregroundStyle(palette.textDim)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
            }
            Section {
                Toggle(isOn: Binding(get: { atLogin }, set: { on in
                    loginError = LoginItem.set(on)
                    atLogin = LoginItem.isOn
                })) { Text("Open at sign-in") }
                if let loginError {
                    Text(verbatim: loginError).foregroundStyle(palette.danger)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            // Out of a group no advanced settings (ST6).
            if model.inGroup {
                Section {
                    Toggle(isOn: $advanced) { Text("Advanced settings") }
                }
            }
            if advanced, model.inGroup {
                Section {
                    // The service's switches: each change is confirmed by
                    // this Mac's user, as the service asks.
                    if model.inGroup, let paste = model.status?.paste {
                        Toggle(isOn: Binding(get: { paste.on }, set: { on in Task { await model.setPaste(on) } })) {
                            Text("Paste from other devices")
                            Text("An admin's paste goes where this computer's keyboard focus is, while this app is open.")
                        }
                        .disabled(model.busy)
                        if paste.on {
                            Toggle(isOn: Binding(get: { paste.enter }, set: { on in Task { await model.setPaste(true, enter: on) } })) {
                                Text("Enter and line breaks")
                            }
                            .disabled(model.busy)
                        }
                    }
                    LabeledContent {
                        if model.pasteAllowed {
                            Text("Allowed")
                        } else {
                            Button { model.allowPaste() } label: { Text("Allow…") }
                        }
                    } label: {
                        Text("Accessibility")
                    }
                    .help(Text("CBB types an admin's paste with the keyboard, which macOS allows in System Settings, Privacy & Security, Accessibility."))
                    if model.inGroup, model.status?.paste != nil {
                        Toggle(isOn: Binding(get: { model.status?.hubAllow ?? false }, set: { on in Task { await model.setHubAllow(on) } })) {
                            Text("Hub")
                            Text("While Internet is on, the group's devices that connect over the internet reach each other through this computer. Stop being a hub turns this off.")
                        }
                        .disabled(model.busy)
                    }
                } header: { Text("Advanced") }
                if model.inGroup, model.isAdmin {
                    groupSection
                }
                // Among the advanced ones, as on the iPhone (AV12): the group
                // moves here with its recovery key, for example when the main
                // device is lost.
                if model.inGroup, !model.isRoot {
                    Section {
                        Button { recovering = true } label: { Text("Move the group to this Mac") }
                    } footer: {
                        Text("With the group's recovery key, this Mac becomes the main device, for example when the old one is lost.")
                            .foregroundStyle(palette.textDim)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                // Last of the advanced ones, behind a switch of their own, as
                // on the iPhone: the servers on the internet and the hub's strict
                // networks, which the root and the admins set.
                if model.inGroup, model.isAdmin {
                    Section {
                        Toggle(isOn: $servers) { Text("Servers and networks") }
                    }
                    if servers {
                        ServersSection()
                    }
                }
            }
            // Leaving is here, as on the phones (D-83); the main device of
            // a group with other devices removes them first, and the
            // dialog names them.
            if model.inGroup {
                Section {
                    Button(role: .destructive) { leaving = true } label: { Text("Leave the group") }
                        .disabled(model.busy)
                        .leaveDialog(isPresented: $leaving)
                } footer: {
                    (model.isRoot ? Text("This device is the group's main device: leaving removes every other device first.") : Text("Deletes this device's keys and the group's files here; the settings stay."))
                        .foregroundStyle(palette.textDim)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            Section {
                // The whole row takes the clicks, so that a short version
                // is as easy to hit as a long one.
                // A build's version is long (a pseudo-version and the
                // system): one line, cut in the middle, the whole of it on
                // hover.
                LabeledContent {
                    let version = model.status?.version ?? "–"
                    Text(verbatim: version).monospaced()
                        .lineLimit(1)
                        .truncationMode(.middle)
                        .help(Text(verbatim: version))
                } label: { Text("Version") }
                    .contentShape(Rectangle())
                    .onTapGesture { versionClicks += 1 }
                    .accessibilityElement(children: .combine)
                    .accessibilityIdentifier("version")
                    .accessibilityAddTraits(.isButton)
                // Seven clicks on the version show the switch, as on the
                // phones; it stays in sight while it is on.
                if versionClicks >= 7 || errorDetails {
                    Toggle(isOn: $errorDetails) { Text("Show error details") }
                        .accessibilityIdentifier("errorDetails")
                }
                Link(destination: URL(string: "https://github.com/HunterEwok/cbb")!) {
                    Text("Source code and license (AGPL-3.0)")
                }
            } header: { Text("About") }
        }
        .formStyle(.grouped)
        .frame(width: Self.width)
    }
}

extension Appearance {
    /// The appearance as an icon in Settings.
    var macSymbol: String {
        switch self {
        case .system: "circle.lefthalf.filled"
        case .dark: "moon"
        case .light: "sun.max"
        }
    }
}

/// The app's language: the system's, or one the user picks in Settings,
/// which macOS applies the next time the app opens (AppleLanguages, as
/// System Settings' per-app language does).
enum AppLanguage {
    static let key = "AppleLanguages"

    /// The languages the app is translated into.
    static var available: [String] {
        // The bundle lists each language twice, from its folder and from
        // CFBundleLocalizations, so each comes once.
        Array(Set(Bundle.main.localizations.filter { $0 != "Base" })).sorted()
    }

    /// The language the user picked, "" for the system's.
    static var chosen: String {
        guard UserDefaults.standard.persistentDomain(forName: Bundle.main.bundleIdentifier ?? "")?[key] != nil else { return "" }
        return (UserDefaults.standard.array(forKey: key) as? [String])?.first ?? ""
    }

    /// The language picked when the app opened.
    static let running = chosen

    static func choose(_ language: String) {
        if language.isEmpty {
            UserDefaults.standard.removeObject(forKey: key)
        } else {
            UserDefaults.standard.set([language], forKey: key)
        }
    }

    /// A language by its own name.
    static func name(_ language: String) -> String {
        let locale = Locale(identifier: language)
        let n = locale.localizedString(forLanguageCode: language) ?? language
        return n.prefix(1).uppercased(with: locale) + n.dropFirst()
    }

    /// Opens the app again, in its new language.
    static func reopen() {
        let config = NSWorkspace.OpenConfiguration()
        config.createsNewApplicationInstance = true
        NSWorkspace.shared.openApplication(at: Bundle.main.bundleURL, configuration: config) { _, _ in
            DispatchQueue.main.async { NSApp.terminate(nil) }
        }
    }
}

/// The menu bar item, as the tray app's menu: where the group stands, the
/// two switches (On the local network, with a time to turn sync off for, and Away from
/// home), the window, its settings, an update, quit (docs/apps.md, The Mac
/// app).
struct MenuContent: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        if let problem = model.problem {
            Text(verbatim: problem)
        } else if model.inGroup {
            Text("\(model.devices.filter { $0.online || $0.isSelf }.count) of \(model.devices.count) online")
        } else {
            Text("This device is in no group yet")
        }
        if let message = model.message { Text(verbatim: message) }
        if model.inGroup {
            Divider()
            Toggle(isOn: Binding(get: { !model.syncOff }, set: { on in Task { await model.turnSync(on) } })) {
                model.syncOff ? Text(verbatim: SyncSwitches.syncOffTitle(until: model.syncOffUntil)) : Text("Local network")
            }
            .disabled(model.busy)
            if !model.syncOff {
                Menu {
                    ForEach(MuteTime.allCases) { t in
                        Button { Task { await model.turnSync(false, forMS: t.ms()) } } label: { Text(t.title) }
                    }
                } label: { Text("Turn sync off") }
                    .disabled(model.busy)
            }
            Toggle(isOn: Binding(get: { model.awayOn }, set: { on in
                if on, model.internetConsented {
                    Task { await model.setAway(true) }
                } else if on {
                    // The window asks first, the first time only (HM8).
                    open()
                    model.askingAway = true
                } else {
                    Task { await model.setAway(false) }
                }
            })) { Text("Internet") }
                .disabled(model.busy || (model.syncOff && !model.awayOn))
        }
        Divider()
        Button { open() } label: { Text("Open CBB") }
            .keyboardShortcut("o")
        Button { open(); model.settingsShown = true } label: { Text("Settings…") }
            .keyboardShortcut(",")
        if model.problem == nil, let version = model.status?.update, !version.isEmpty {
            // Homebrew's copy updates through brew: the window's card shows
            // its command.
            if model.status?.updateCommand.isEmpty == false {
                Button { open() } label: { Text("Update to \(version)") }
            } else {
                Button { Task { await model.update() } } label: { Text("Update to \(version)") }
                    .disabled(model.busy)
            }
        }
        Divider()
        Button { NSApp.terminate(nil) } label: { Text("Quit") }.keyboardShortcut("q")
    }

    private func open() {
        openWindow(id: "main")
        NSApp.activate(ignoringOtherApps: true)
    }
}

/// "Why it does not sync" (docs/apps.md): the reasons the service's status
/// carries, as the model refreshes it.
struct WhySheet: View {
    @EnvironmentObject private var model: MacModel
    @Environment(\.dismiss) private var dismiss
    @AppStorage("ShowErrorDetails") private var errorDetails = MacModel.showsErrorDetails
    @State private var leaving = false

    var body: some View {
        VStack(spacing: 0) {
            Form {
                WhyList(reasons: model.status.map(\.why), details: errorDetails, homeNetwork: {
                    Task { await model.homeNetwork() }
                }, button: button)
            }
            .formStyle(.grouped)
            HStack {
                Spacer()
                Button { dismiss() } label: { Text("Done") }.keyboardShortcut(.defaultAction)
            }
            .padding()
        }
        .frame(width: 460, height: 420)
        .navigationTitle(Text("Why it does not sync"))
        .leaveDialog(isPresented: $leaving)
    }

    /// What a reason's button does: sync on (WH1), Internet on, asked the
    /// first time in the window (WH2, HM8), leave the group (WH5).
    private func button(_ r: WhyReason) -> AnyView? {
        switch r.code {
        case "sync_off":
            AnyView(Button { Task { await model.turnSync(true) } } label: { Text("Turn on") })
        case "away_off":
            AnyView(Button {
                if model.internetConsented {
                    Task { await model.setAway(true) }
                } else {
                    dismiss()
                    model.askingAway = true
                }
            } label: { Text("Turn on Internet") })
        case "removed":
            AnyView(Button(role: .destructive) { leaving = true } label: { Text("Leave the group") })
        default:
            nil
        }
    }
}
