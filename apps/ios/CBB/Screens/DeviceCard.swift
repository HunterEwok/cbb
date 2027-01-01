// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// What this device may do to the one of the screen DC (docs/scenario.md): its
/// mute, the row of icons, the actions a row each with the dangerous ones last
/// and red, what waits and what came of the last one. What the device is, each
/// app shows around it. The iPhone app and the Mac app share this file.
struct DeviceCard<Files: View>: View {
    let screen: SharedScreen
    /// Why the last step did not work, in the app's words.
    let problem: String?
    let bundle: Bundle
    /// Opens PS, and nil where the app pastes on no device: then the card has
    /// no quick actions either (docs/parity.md).
    let paste: (() -> Void)?
    let press: (String, Cbb_Api_V1_ScreenPress.OneOf_With?) -> Void
    /// The way to choose files for the device (DC8), around this label.
    @ViewBuilder let files: (DeviceCardIcon) -> Files

    @Environment(\.palette) private var palette
    @Environment(\.dynamicTypeSize) private var textSize
    @State private var asks: Asks?
    @State private var renaming = false
    @State private var newName = ""

    private typealias Name = Screens.DC
    private var card: Cbb_Api_V1_DeviceScreen { screen.device }
    private var name: String { screen.about }

    /// What the person is asked before the press.
    private enum Asks {
        case makeAdmin, takeAdmin, askAgain, remove, actionsOff
        case action(String)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Tokens.spacingMedium) {
            EngineAway(screen: screen)
            muted
            if card.hasWaits { waits }
            if let problem {
                Text(verbatim: problem)
                    .foregroundStyle(palette.danger)
                    .textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("DC.problem")
            } else if let done {
                Label { done } icon: { Image(systemName: "checkmark") }
                    .foregroundStyle(palette.accent)
                    .accessibilityIdentifier("DC.done")
            }
            icons
            rows
            if let why {
                why.font(.footnote).foregroundStyle(palette.textDim)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("DC.why")
            }
            if !card.manages, !card.device.self_p {
                Text("This device is no admin of the group: only the main device and admins add devices.")
                    .font(.footnote).foregroundStyle(palette.textDim)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .alert(Text("Rename \(name)"), isPresented: $renaming) {
            TextField(text: $newName) { Text("Name") }
            Button { press(Name.rename, .name(newName)) } label: { Text("Rename") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("Every device of the group shows the new name.")
        }
        .alert(title, isPresented: Binding { asks != nil } set: { if !$0 { asks = nil } }, presenting: asks) { asked in
            yes(asked)
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: { message($0) }
    }

    // MARK: The mute

    /// A muted device: until when, and the way back.
    @ViewBuilder private var muted: some View {
        if card.device.standing.muted || screen.button(Name.unmute) != nil {
            HStack(spacing: Tokens.spacingSmall) {
                Label {
                    if let until = MuteTime.until(ms: card.device.standing.mutedUntilMs) {
                        Text("Muted until \(until)")
                    } else {
                        Text("Muted")
                    }
                } icon: { Image(systemName: "speaker.slash.fill") }
                    .foregroundStyle(palette.danger)
                Spacer(minLength: Tokens.spacingSmall)
                if screen.button(Name.unmute) != nil {
                    Button { press(Name.unmute, nil) } label: { Text("Unmute") }
                        .buttonStyle(.bordered)
                        .fixedSize()
                        .disabled(!screen.can(Name.unmute))
                        .accessibilityIdentifier(Name.unmute)
                }
            }
            .padding(Tokens.spacingMedium)
            .glassTile(.card)
        }
    }

    // MARK: What waits, and what came of it

    /// Whom the action waits for, and Cancel where it has a way back.
    private var waits: some View {
        HStack(spacing: Tokens.spacingSmall) {
            ProgressView().controlSize(.small)
            (card.waits.stage == .cancelling ? Text("Cancelling…") : Text("Waiting for \(name) to confirm…"))
                .font(.footnote)
                .foregroundStyle(palette.textDim)
                .fixedSize(horizontal: false, vertical: true)
                .accessibilityIdentifier("DC.wait")
            if screen.button(Name.cancel) != nil {
                Spacer(minLength: Tokens.spacingSmall)
                Button { press(Name.cancel, nil) } label: { Text("Cancel") }
                    .font(.footnote.weight(.semibold))
                    .disabled(!screen.can(Name.cancel))
                    .accessibilityIdentifier(Name.cancel)
            }
        }
    }

    private var done: Text? {
        switch card.done {
        case Name.paste: Text("Pasted.")
        case Name.action: Text("Done.")
        case Name.actionsOff: Text("The quick actions are off there.")
        default: nil
        }
    }

    /// Why some buttons cannot be pressed now; what waits says so itself.
    private var why: Text? {
        let offline = card.grey.contains { $0.why == "offline" && drawn($0.button) }, file = card.grey.contains { $0.why == "file_key" }
        let parts = [offline ? Text("It is offline: some of this needs it online.") : nil,
                     file ? Text("It cannot be an admin: its keys are in a file, which anybody can copy.") : nil].compactMap { $0 }
        return parts.first.map { first in parts.dropFirst().reduce(first) { $0 + Text(verbatim: " ") + $1 } }
    }

    // MARK: The buttons

    /// Whether this app has the button.
    private func drawn(_ name: String) -> Bool { paste != nil || ![Name.paste, Name.action, Name.actionsOff].contains(name) }

    @ViewBuilder private var icons: some View {
        let names = [Name.paste, Name.sendFiles, Name.mute, Name.action].filter { screen.button($0) != nil && drawn($0) }
        if !names.isEmpty {
            // At the largest text sizes four words have no room side by side.
            let row = textSize.isAccessibilitySize ? AnyLayout(VStackLayout(spacing: Tokens.spacingSmall)) : AnyLayout(HStackLayout(spacing: Tokens.spacingSmall))
            row {
                ForEach(names, id: \.self) { name in
                    icon(name).buttonStyle(.plain).disabled(!screen.can(name)).accessibilityIdentifier(name)
                }
            }
            .foregroundStyle(palette.accent)
        }
    }

    @ViewBuilder private func icon(_ name: String) -> some View {
        switch name {
        case Name.paste:
            Button { paste?() } label: { DeviceCardIcon(symbol: "keyboard", title: Text.hairSpaced(Text("Paste"))) }
        case Name.sendFiles:
            files(DeviceCardIcon(symbol: "paperplane", title: Text.hairSpaced(Text("Send files"))))
        case Name.mute:
            Menu {
                Section {
                    ForEach(MuteTime.allCases) { t in
                        Button { press(Name.mute, .forMs(UInt64(t.ms()))) } label: { Text(t.title) }
                    }
                } header: {
                    Text("Its copies then reach no device of the group; it still takes theirs.")
                }
            } label: {
                DeviceCardIcon(symbol: "speaker.slash", title: Text("Mute"))
            }
            .menuIndicator(.hidden)
        default:
            Menu {
                Section {
                    ForEach(card.actions, id: \.id) { a in
                        Button { if a.twice { asks = .action(a.id) } else { press(Name.action, .action(a.id)) } } label: {
                            Text(verbatim: actionTitle(a.id, bundle))
                        }
                    }
                } header: {
                    Text("The computer runs only the actions that its user turned on there, and only for the devices its user allowed.")
                }
                if screen.button(Name.actionsOff) != nil {
                    Button(role: .destructive) { asks = .actionsOff } label: { Text("Turn all off") }
                        .disabled(!screen.can(Name.actionsOff))
                }
            } label: {
                DeviceCardIcon(symbol: "bolt", title: Text("Quick actions"))
            }
            .menuIndicator(.hidden)
        }
    }

    @ViewBuilder private var rows: some View {
        let names = [Name.rename, Name.makeAdmin, Name.askAgain, Name.takeAdmin, Name.remove].filter { screen.button($0) != nil }
        if !names.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(names, id: \.self) { name in
                    if name != names.first { Divider().overlay(palette.line) }
                    row(name)
                }
            }
            .glassTile(.card)
        }
    }

    @ViewBuilder private func row(_ name: String) -> some View {
        switch name {
        case Name.rename:
            row(name, "pencil", Text.hairSpaced(Text("Rename"))) { (newName, renaming) = (self.name, true) }
        case Name.makeAdmin:
            row(name, "star", Text("Make it an admin")) { asks = .makeAdmin }
        case Name.askAgain:
            row(name, "questionmark.circle", Text("Ask me again about its devices")) { asks = .askAgain }
        case Name.takeAdmin:
            row(name, "star.slash", Text("Remove admin rights"), danger: true) { asks = .takeAdmin }
        default:
            row(name, "trash", Text("Remove"), danger: true) { asks = .remove }
        }
    }

    private func row(_ name: String, _ symbol: String, _ title: Text, danger: Bool = false, act: @escaping () -> Void) -> some View {
        Button(action: act) {
            Label { title } icon: { Image(systemName: symbol) }
                .foregroundStyle(danger ? palette.danger : palette.accent)
                .padding(.vertical, 6)
                .frame(maxWidth: .infinity, minHeight: Self.height, alignment: .leading)
                .padding(.horizontal, Tokens.spacingMedium)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(!screen.can(name))
        .opacity(screen.can(name) ? 1 : 0.5)
        .accessibilityIdentifier(name)
    }

    /// What a finger hits, or the pointer.
    private static var height: CGFloat {
        #if os(iOS)
        44
        #else
        36
        #endif
    }

    // MARK: The questions

    private var title: Text {
        switch asks {
        case .makeAdmin: Text("Make \(name) an admin?")
        case .takeAdmin: Text("Remove admin rights from \(name)?")
        case .askAgain: Text("Ask again about the devices that \(name) adds?")
        case .actionsOff: Text("Turn off the quick actions on \(name)?")
        case let .action(id): Text("\(actionTitle(id, bundle)) \(name)?")
        case .remove, nil: Text("Remove \(name)?")
        }
    }

    @ViewBuilder private func yes(_ asked: Asks) -> some View {
        switch asked {
        case .makeAdmin: Button { press(Name.makeAdmin, nil) } label: { Text("Make it an admin") }
        case .takeAdmin: Button(role: .destructive) { press(Name.takeAdmin, nil) } label: { Text("Remove admin rights") }
        case .askAgain: Button { press(Name.askAgain, nil) } label: { Text("Ask again") }
        case .actionsOff: Button(role: .destructive) { press(Name.actionsOff, nil) } label: { Text("Turn all off") }
        case let .action(id): Button(role: .destructive) { press(Name.action, .action(id)) } label: { Text(verbatim: actionTitle(id, bundle)) }
        case .remove: Button(role: .destructive) { press(Name.remove, nil) } label: { Text("Remove") }
        }
    }

    private func message(_ asked: Asks) -> Text {
        switch asked {
        case .makeAdmin: Text("It can then start adding devices; you confirm each one on the main device.")
        case .takeAdmin: Text("It stays in the group and syncs as before, but no longer adds devices.")
        case .askAgain: Text("You then confirm here each device that it adds.")
        case .actionsOff: Text("No device can run them there until its user turns them on again on the device itself.")
        case .action: Text("It happens a minute from now; until then, Cancel the reboot or shutdown stops it.")
        case .remove: Text("It will no longer sync with your devices. To use it in the group again, add it again.")
        }
    }
}

/// An icon over its name, a button of the card's row; at the largest text sizes
/// the icon stands beside the name, in a row of its own.
struct DeviceCardIcon: View {
    let symbol: String
    let title: Text
    @Environment(\.isEnabled) private var enabled
    @Environment(\.dynamicTypeSize) private var textSize
    /// The width of every icon in a column, so that the names begin in one line.
    @ScaledMetric(relativeTo: .title3) private var slot = 28.0

    var body: some View {
        let large = textSize.isAccessibilitySize
        let stack = large ? AnyLayout(HStackLayout(spacing: Tokens.spacingMedium)) : AnyLayout(VStackLayout(spacing: 4))
        stack {
            Image(systemName: symbol).font(.title3).frame(width: large ? slot : nil).accessibilityHidden(true)
            title.font(.caption).lineLimit(large ? nil : 2).multilineTextAlignment(large ? .leading : .center)
        }
        .padding(.horizontal, large ? Tokens.spacingMedium : 4)
        .frame(maxWidth: .infinity, minHeight: 64, alignment: large ? .leading : .center)
        .padding(.vertical, Tokens.spacingSmall)
        .glassTile(.card)
        .opacity(enabled ? 1 : 0.5)
        .contentShape(Rectangle())
    }
}

/// The copy of the group that a device keeps, in a word; nil for none.
func copyTitle(_ present: Bool?) -> Text? {
    present.map { $0 ? Text("Up to date") : Text("Out of date") }
}
