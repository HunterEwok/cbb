// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI
import TipKit
import UserNotifications
import UIKit

/// The basic settings first: the look (theme, colour, language) as icons
/// without a heading, notifications, the watch, moving the group here on
/// a phone that is not the main device, the switch for the advanced ones, leaving the group, about. The
/// advanced ones: for admins, the group (copy lifetime, security level). No long
/// texts under the items: a hard one has a tip, shown until closed.
struct SettingsView: View {
    /// One part, as a big screen's sidebar opens it; nil for them all, as
    /// one page with the advanced ones behind their switch.
    var part: SettingsPart?
    @AppStorage(ThemeChoice.key) private var theme = Tokens.themes[0].name
    @AppStorage(Appearance.key) private var appearance = Appearance.system
    @AppStorage(LanguageChoice.key) private var language = LanguageChoice.system
    @Environment(\.palette) private var palette
    @Environment(\.openDevice) private var openDevice
    @EnvironmentObject private var model: AppModel
    /// Whether the change of the main device to this phone is showing.
    @State private var changeRoot = false
    /// Taps on the version; seven show the error details switch, as
    /// Android's build number shows its developer options.
    @State private var versionTaps = 0
    @AppStorage("ShowErrorDetails") private var errorDetails = AppModel.showsErrorDetails
    @AppStorage("ShowErrorDetailsSwitch") private var detailsSwitch = UserDefaults.standard.bool(forKey: "ShowErrorDetailsSwitch")
    @AppStorage("AdvancedSettings") private var advanced = false

    private var version: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
    }

    /// Whether the page shows a part.
    private func shows(_ p: SettingsPart) -> Bool { part == nil || part == p }

    var body: some View {
        Form {
            // What the last change made here said, a refusal above all:
            // Settings shows it, not only Home behind it.
            if let note = model.message {
                Section {
                    HStack(alignment: .top) {
                        Text(verbatim: note).textSelection(.enabled)
                        Spacer(minLength: 0)
                        Button { model.message = nil } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(palette.textDim) }
                            .buttonStyle(.plain)
                            .accessibilityLabel(Text("Close"))
                    }
                }
                .listRowBackground(palette.surface)
            }
            if shows(.look) { lookSection }
            // Out of a group only the look, the language and About (ST6).
            if model.phase == .home { groupSettings }
            if shows(.about) { aboutSections }
        }
        .scrollContentBackground(.hidden)
        .background(AppBackground())
        .navigationTitle(part?.title ?? Text("Settings"))
        .sheet(isPresented: $changeRoot) { MoveSheet(screens: model.screens) }
    }

    /// The settings that concern this phone in its group.
    @ViewBuilder private var groupSettings: some View {
        if shows(.notifications) {
            NotificationSettings()
            if part == .notifications { NotificationKinds() }
            if model.phase == .home, WatchLink.shared.watchApp {
                watchSection
            }
        }
        if part == nil { BackTapSection() }
        if part == nil {
            Section {
                Toggle(isOn: $advanced) {
                    // Its own height, so that a script with tall marks
                    // (Devanagari) is not cut at the line's edge.
                    Text("Advanced settings").fixedSize(horizontal: false, vertical: true)
                }
            }
            .listRowBackground(palette.surface)
        }
        if part == nil, advanced {
            NotificationKinds()
        }
        if part == nil ? advanced : part == .group, model.phase == .home {
            FileSizesSection(settings: { try await model.group.settings($0) }, describe: { AppModel.describe($0) })
                .listRowBackground(palette.surface)
        }
        if part == nil ? advanced : part == .group {
            if (model.isRoot && model.phase == .home) || model.keyLevel != nil {
                groupSection
                if model.phase == .home, let now = model.adminsAlone {
                    AdminsAloneSection(now: now) { on in Task { await model.setAdminsAlone(on) } }
                        .listRowBackground(palette.surface)
                }
            }
        }
        // Among the advanced ones (AV12): a rare step, for a lost main
        // device.
        if part == nil ? advanced : part == .recovery, !model.isRoot, model.phase == .home {
            Section {
                Button { changeRoot = true } label: { Text("Move the group to this phone") }
                    .accessibilityIdentifier("MV")
            } footer: {
                Text("With the group's recovery key, this phone becomes the main device, for example when the old one is lost.")
            }
            .listRowBackground(palette.surface)
        }
    }

    /// The theme, the language and the colour, as icons without a heading.
    private var lookSection: some View {
        Section {
            HStack(spacing: Tokens.spacingMedium) {
                Picker(selection: $appearance) {
                    ForEach(Appearance.allCases) { a in
                        Image(systemName: a.symbol).accessibilityLabel(Text(a.title)).tag(a)
                    }
                } label: {
                    Text("Theme")
                }
                .pickerStyle(.segmented)
                Menu {
                    Picker(selection: $language) {
                        ForEach(LanguageChoice.allCases) { Text(verbatim: $0.title).tag($0) }
                    } label: { Text("Language") }
                } label: {
                    Image(systemName: "globe").font(.title3)
                }
                .accessibilityLabel(Text("Language"))
                .accessibilityValue(Text(verbatim: language.title))
            }
            ThemeSwatches(selection: $theme)
        }
        .listRowBackground(palette.surface)
    }

    /// Leaving the group, and about the app.
    @ViewBuilder private var aboutSections: some View {
        if model.phase == .home {
            Section {
                LeaveButton()
            }
            .listRowBackground(palette.surface)
        }
        Section {
            LabeledContent {
                Text(verbatim: version).font(.system(.body, design: .monospaced))
            } label: {
                Text("Version")
            }
            .contentShape(Rectangle())
            .onTapGesture {
                versionTaps += 1
                if versionTaps >= 7 { detailsSwitch = true }
            }
            // One element, read as "Version" with the number as its value,
            // as on the Mac: the number alone is no label a reader can say
            // what it is.
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(Text("Version"))
            .accessibilityValue(Text(verbatim: version))
            .accessibilityIdentifier("version")
            .accessibilityAddTraits(.isButton)
            if detailsSwitch {
                Toggle(isOn: $errorDetails) {
                    Text("Show error details")
                }
                // The share extension reads it from the app group.
                .onChange(of: errorDetails, initial: true) { _, on in Shared.defaults.set(on, forKey: "ShowErrorDetails") }
            }
            Link(destination: Self.privacyPolicy) {
                Text("Privacy policy")
            }
            Link(destination: URL(string: "https://github.com/HunterEwok/cbb")!) {
                Text("Source code and license (AGPL-3.0)")
            }
        } header: {
            Text("About")
        }
        .listRowBackground(palette.surface)
    }

    /// The privacy policy on cbb.tools in the app's language, or in
    /// English where the site has no translation (App Review Guidelines
    /// 5.1.1: a link within the app).
    static var privacyPolicy: URL {
        let site = ["en", "ar", "es", "he", "hi", "ru", "sw", "zh"]
        let app = String((Bundle.main.preferredLocalizations.first ?? "en").prefix(2))
        return URL(string: "https://cbb.tools/\(site.contains(app) ? app : "en")/privacy.html")!
    }

    /// The group's rules, which its main device alone sets: how long a
    /// copy and a secret live, and whether the group requires attestation of
    /// its main device's and admins' keys (docs/guide/keys.md).
    private var groupSection: some View {
        Section {
            if model.isRoot, model.phase == .home {
                Picker(selection: Binding(get: { model.ttlMS }, set: { new in Task { await model.setTtl(ms: new, secretMS: nil) } })) {
                    ForEach(Self.choices(Self.ttlChoices, model.ttlMS), id: \.self) { ms in
                        Text(Self.lifetime(ms)).tag(ms)
                    }
                } label: {
                    Text("Copy lifetime")
                }
                Picker(selection: Binding(get: { model.secretTtlMS }, set: { new in Task { await model.setTtl(ms: nil, secretMS: new) } })) {
                    ForEach(Self.choices(Self.secretTtlChoices, model.secretTtlMS), id: \.self) { ms in
                        Text(Self.lifetime(ms)).tag(ms)
                    }
                } label: {
                    Text("Secret lifetime")
                }
                TipView(SettingTip.copyLifetime)
            }
            if let level = model.keyLevel {
                Toggle(isOn: Binding(get: { level == Records.proven }, set: { on in
                    Task { await model.setKeyLevel(on ? Records.proven : Records.hardware) }
                })) {
                    Text("Require attestation")
                }
            }
        } header: {
            Text("Group")
        } footer: {
            if model.keyLevel != nil {
                Text("Only a device whose maker proves that its key is in hardware may be the main device or an admin. Admins already in the group stay.")
            }
        }
        .listRowBackground(palette.surface)
    }

    /// The lifetimes the pickers offer, inside Records.ttlBounds and
    /// Records.secretTtlBounds.
    static let ttlChoices: [Int64] = [60_000, 300_000, 900_000, 1_800_000, 3_600_000]
    static let secretTtlChoices: [Int64] = [5_000, 15_000, 30_000, 60_000]

    /// The choices of a picker, with the group's own when it is none of them.
    static func choices(_ choices: [Int64], _ current: Int64) -> [Int64] {
        choices.contains(current) ? choices : (choices + [current]).sorted()
    }

    private static func lifetime(_ ms: Int64) -> String {
        Duration.milliseconds(ms).formatted(.units(allowed: [.hours, .minutes, .seconds], width: .wide))
    }

}

/// The themes as round swatches, each its background and its accent,
/// the chosen one ringed and ticked.
struct ThemeSwatches: View {
    @Binding var selection: String
    @Environment(\.palette) private var palette
    /// A swatch's least width, growing with the text size so that a
    /// theme's name ("Liquid Glass" and its longer translations) breaks between words,
    /// never inside one.
    @ScaledMetric(relativeTo: .caption2) private var width: CGFloat = 76
    /// The swatch grows with the text, as its name and checkmark do: at the
    /// largest sizes a fixed swatch left the checkmark wider than it.
    @ScaledMetric(relativeTo: .caption2) private var swatchSize: CGFloat = 36

    var body: some View {
        // Not a LazyVGrid: inside the list's row a lazy grid could leave a
        // cell undrawn while its text was already on screen, which the
        // accessibility audit reports as text no element carries.
        SwatchGrid(minimum: width, spacing: Tokens.spacingSmall, rowSpacing: Tokens.spacingMedium) {
            ForEach(Tokens.themes, id: \.name) { theme in
                let swatch = palette.dark ? theme.dark : theme.light
                let chosen = theme.name == selection
                Button { selection = theme.name } label: {
                    VStack(spacing: 6) {
                        ThemeSwatch(palette: swatch)
                            .frame(width: swatchSize, height: swatchSize)
                            .overlay {
                                if chosen {
                                    Image(systemName: "checkmark").font(.footnote.weight(.bold)).foregroundStyle(swatch.text)
                                }
                            }
                            .padding(3)
                            .overlay(Circle().stroke(chosen ? palette.accent : palette.line, lineWidth: 2))
                        // The Hindi names of Swiss and Hardware draw past their width.
                        Text.hairSpaced(Text(ThemeChoice.title(theme.name)))
                            .font(.caption2).multilineTextAlignment(.center)
                            .foregroundStyle(chosen ? palette.text : palette.textDim)
                    }
                    .frame(maxWidth: .infinity, minHeight: 44)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(ThemeChoice.title(theme.name)))
                .accessibilityAddTraits(chosen ? .isSelected : [])
            }
        }
        .padding(.vertical, Tokens.spacingSmall)
    }
}

/// Lays its views out in as many equal columns of at least `minimum` as
/// fit, row by row, as `GridItem(.adaptive(minimum:))` does, all at once.
struct SwatchGrid: Layout {
    var minimum: CGFloat
    var spacing: CGFloat
    var rowSpacing: CGFloat

    private func columns(_ width: CGFloat) -> (count: Int, width: CGFloat) {
        let n = max(1, Int(((width + spacing) / (minimum + spacing)).rounded(.down)))
        return (n, max(0, (width - spacing * CGFloat(n - 1)) / CGFloat(n)))
    }

    private func rows(_ subviews: Subviews, _ n: Int, _ column: CGFloat) -> [CGFloat] {
        stride(from: 0, to: subviews.count, by: n).map { start in
            subviews[start..<min(start + n, subviews.count)]
                .map { $0.sizeThatFits(ProposedViewSize(width: column, height: nil)).height }
                .max() ?? 0
        }
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? (minimum * 4 + spacing * 3)
        let (n, column) = columns(width)
        let heights = rows(subviews, n, column)
        return CGSize(width: width, height: heights.reduce(0, +) + rowSpacing * CGFloat(max(0, heights.count - 1)))
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        let (n, column) = columns(bounds.width)
        let heights = rows(subviews, n, column)
        var y = bounds.minY
        for (row, height) in heights.enumerated() {
            for i in 0..<n {
                let index = row * n + i
                guard index < subviews.count else { break }
                let x = bounds.minX + CGFloat(i) * (column + spacing)
                subviews[index].place(at: CGPoint(x: x, y: y), anchor: .topLeading,
                                      proposal: ProposedViewSize(width: column, height: height))
            }
            y += height + rowSpacing
        }
    }
}

extension SettingsView {
    /// The root or an admin phone adds its paired watch to the group, with a key in the
    /// watch's Secure Enclave (docs/protocol.md, section 10), and the watch approves
    /// this iPhone's actions from then on; the watch's card makes it an admin, as any
    /// device's.
    @ViewBuilder var watchSection: some View {
        let watches = model.devices.filter { $0.role == "watch" }
        Section {
            // The watch's row opens its card, as its tile does.
            ForEach(watches) { w in
                if let openDevice {
                    Button { openDevice(w.id) } label: { Text(verbatim: w.name) }
                } else {
                    NavigationLink(value: w.id) { Text(verbatim: w.name) }
                }
            }
            if model.isAdmin, watches.isEmpty {
                Button { Task { await model.addWatch() } } label: { Text("Add Apple Watch") }
            }
            if model.isAdmin, model.group.keyHasPassword {
                Toggle(isOn: Binding(get: { model.group.watchActsNear }, set: { on in Task { await model.watchApproves(on) } })) {
                    Text("Approve with Apple Watch")
                }
                .disabled(model.watchWaiting)
                if model.watchWaiting {
                    HStack(spacing: Tokens.spacingSmall) {
                        ProgressView()
                        Text("Waiting for the watch…").foregroundStyle(palette.textDim)
                    }
                    .accessibilityElement(children: .combine)
                }
            }
            if let note = model.watchNote, !model.watchWaiting {
                Text(verbatim: note).font(.footnote).foregroundStyle(palette.textDim).textSelection(.enabled)
            }
        } header: {
            Text("Apple Watch")
        } footer: {
            if model.isAdmin, LiveGroup.secureEnclave {
                if model.group.keyHasPassword {
                    Text("Near this iPhone, your Apple Watch approves on your wrist what this iPhone may do in the group, even while this iPhone is locked. Turning it on asks for Face ID once.")
                } else {
                    Text("Your Apple Watch cannot approve this iPhone's actions yet: confirm them on the iPhone.")
                }
            }
        }
        .listRowBackground(palette.surface)
    }
}

/// A part of the settings, as a big screen's sidebar lists them: the look,
/// notifications (and the watch), moving the group here, the group's rules for
/// admins, and about (leaving the group too). Why it does not sync is no
/// setting: Home shows it when something is wrong.
enum SettingsPart: String, CaseIterable, Hashable {
    case look, notifications, recovery, group, about

    var title: Text {
        switch self {
        case .look: Text("Appearance")
        case .notifications: Text("Notifications")
        case .recovery: Text("Recovery key")
        case .group: Text("Group")
        case .about: Text("About")
        }
    }

    var symbol: String {
        switch self {
        case .look: "circle.lefthalf.filled"
        case .notifications: "bell"
        case .recovery: "key"
        case .group: "person.3"
        case .about: "info.circle"
        }
    }

    /// Whether the part has anything on this device.
    @MainActor func shown(_ model: AppModel) -> Bool {
        switch self {
        // Moving the group to this phone; the root's recovery key is
        // shown once, when the group is made, and Settings has nothing of it.
        case .recovery: !model.isRoot && model.phase == .home
        case .group: model.phase == .home || model.keyLevel != nil
        default: true
        }
    }
}

/// Notifications on the main page (SE3): "Turn on notifications" only
/// while iOS does not let the app notify. The first press asks iOS; after
/// a refusal it opens the app's page in iOS's settings, where they also
/// turn off. Push follows that permission by itself (LiveGroup.tellAbilities).
struct NotificationSettings: View {
    @Environment(\.palette) private var palette
    @Environment(\.openURL) private var openURL
    @Environment(\.scenePhase) private var phase
    @State private var status: UNAuthorizationStatus?

    var body: some View {
        Group {
            if let status, !Self.allows(status) {
                Section {
                    Button { Task { await turnOn(status) } } label: { Text("Turn on notifications") }
                        .accessibilityIdentifier("turn-on-notifications")
                } header: {
                    Text("Notifications")
                } footer: {
                    // What turning them on tells, before it is on.
                    if PushSetup.accessGroup != nil {
                        Text("A sealed notice goes through Apple's push service; only this phone opens it, and neither Apple nor CBB's service sees your copies. They learn this phone's push token, the address of the device that sends it and when.")
                    }
                }
                .listRowBackground(palette.surface)
            }
        }
        // Back from iOS's settings, the item shows or goes at once.
        .task(id: phase) { status = await Self.current() }
    }

    static func allows(_ s: UNAuthorizationStatus) -> Bool { s == .authorized || s == .provisional || s == .ephemeral }

    private static func current() async -> UNAuthorizationStatus {
        await UNUserNotificationCenter.current().notificationSettings().authorizationStatus
    }

    private func turnOn(_ s: UNAuthorizationStatus) async {
        if s == .notDetermined {
            let granted = (try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])) ?? false
            if granted, PushSetup.accessGroup != nil { PushSetup.shared.set(on: true) }
        } else if let url = URL(string: UIApplication.openNotificationSettingsURLString) {
            openURL(url)
        }
        status = await Self.current()
    }
}

/// A switch for each kind of the group's events (GroupEvent.Kind), among
/// the advanced settings.
struct NotificationKinds: View {
    @Environment(\.palette) private var palette

    var body: some View {
        Section {
            ForEach(GroupEvent.Kind.allCases) { NotifyToggle(kind: $0) }
        } header: {
            Text("Notify me when")
        }
        .listRowBackground(palette.surface)
    }
}

private struct NotifyToggle: View {
    let kind: GroupEvent.Kind
    @AppStorage private var on: Bool

    init(kind: GroupEvent.Kind) {
        self.kind = kind
        _on = AppStorage(wrappedValue: true, kind.key)
    }

    var body: some View {
        Toggle(isOn: $on) { title }
    }

    private var title: Text {
        switch kind {
        case .devices: Text("A device joined or was removed")
        case .admins: Text("A device became an admin")
        case .takeover: Text("The group moved to another device")
        case .server: Text("The group's server does not answer")
        }
    }
}

extension Appearance {
    /// The theme as an icon in Settings.
    var symbol: String {
        switch self {
        case .system: "circle.lefthalf.filled"
        case .dark: "moon"
        case .light: "sun.max"
        }
    }
}

/// A tip at a hard setting, a couple of sentences, shown from the first
/// launch until the user closes it, then never again (TipKit).
struct SettingTip: Tip {
    let id: String
    let title: Text
    let message: Text?

    static let copyLifetime = SettingTip(id: "copyLifetime", title: Text("Copy lifetime"),
        message: Text("How long the latest copy shows as received, for the whole group. A secret also leaves the clipboard when its time is up."))
}

/// "Why it does not sync" (docs/apps.md): the core's reasons for this
/// phone, asked again every two seconds while the screen is open.
struct WhyScreen: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @AppStorage("ShowErrorDetails") private var errorDetails = AppModel.showsErrorDetails
    @State private var reasons: [WhyReason]?
    @State private var askingAway = false
    @AppStorage("InternetConsented") private var consented = false

    var body: some View {
        Form {
            WhyList(reasons: reasons, details: errorDetails, button: button)
                .listRowBackground(palette.surface)
            if let error = model.away?.error {
                Section {
                    Text(verbatim: error).textSelection(.enabled)
                } header: {
                    Text("Internet")
                }
                .listRowBackground(palette.surface)
            }
        }
        .scrollContentBackground(.hidden)
        .background(AppBackground())
        .navigationTitle(Text("Why it does not sync"))
        .task(id: model.warnings) { reasons = await model.why() }
        .alert(Text("Turn sync over the internet on?"), isPresented: $askingAway) {
            Button {
                consented = true
                Task { await internetOn() }
            } label: { Text("Turn on") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("When this device is not on the local network, it syncs through the group's server, encrypted end to end.")
        }
    }

    /// What a reason's button does: sync on (WH1), Internet on, asked the
    /// first time (WH2, HM8), leaving the closed group (LV3).
    private func button(_ r: WhyReason) -> AnyView? {
        switch r.code {
        case "sync_off":
            AnyView(Button {
                model.turnSync(true)
                Task { reasons = await model.why() }
            } label: { Text("Turn on") })
        case "away_off":
            AnyView(Button {
                if consented { Task { await internetOn() } } else { askingAway = true }
            } label: { Text("Turn on Internet") })
        case "group_closed":
            AnyView(LeaveButton())
        default:
            nil
        }
    }

    private func internetOn() async {
        await model.setAway(true)
        reasons = await model.why()
    }
}

private struct OpenDeviceKey: EnvironmentKey {
    static let defaultValue: (@MainActor (AppModel.Computer.ID) -> Void)? = nil
}

extension EnvironmentValues {
    /// Opens a device's card where Settings has no stack of its own to push
    /// it on, as beside the iPad's sidebar; nil where a NavigationLink does.
    var openDevice: (@MainActor (AppModel.Computer.ID) -> Void)? {
        get { self[OpenDeviceKey.self] }
        set { self[OpenDeviceKey.self] = newValue }
    }
}
