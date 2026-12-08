// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import SwiftUI

/// One device's card: its name, marks and one line of what it is, a row of
/// icons (paste on it, mute, quick actions), the rest under More, and the
/// actions this phone may take on it now, as the engine lists them
/// (Device.actions): a paired action shows its opposite once taken, the
/// dangerous ones last and red (docs/apps.md, "The reference apps"). A
/// page of its own on a phone; on a big screen a pane beside the devices,
/// which close hides.
struct DeviceDetailView: View {
    let id: AppModel.Computer.ID
    var close: (() -> Void)?
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @Environment(\.dismiss) private var dismiss
    @State private var removing = false
    @State private var promoting = false
    @State private var demoting = false
    @State private var unhubbing = false
    @State private var copied = false
    @State private var thawing = false
    @State private var freezing = false
    @State private var hubbing = false
    @State private var renaming = false
    @State private var newName = ""
    @State private var pasting = false
    @State private var confirmingAction: String?
    @State private var turningOff = false
    /// The details under the buttons, open at first.
    @State private var more = true

    private var device: AppModel.Computer? { model.devices.first { $0.id == id } }

    var body: some View {
        ScrollView {
            if let d = device {
                VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
                    header(d)
                    mutedLine(d)
                    iconRow(d)
                    actions(d)
                    DisclosureGroup(isExpanded: $more) { summary(d).padding(.top, Tokens.spacingSmall) } label: { Text("More") }
                        .tint(palette.text)
                    if !model.isAdmin, !d.isSelf {
                        Text("This device is no admin of the group: the main device or an admin adds and removes devices.")
                            .font(.footnote).foregroundStyle(palette.textDim)
                    }
                    if let message = model.message {
                        Text(message).foregroundStyle(palette.textDim)
                    }
                }
                .padding(Tokens.spacingLarge)
            }
        }
        .background(AppBackground())
        .modifier(PageTitle(title: close == nil ? device?.name : nil))
        .onChange(of: device == nil) { _, gone in
            // Removed here or by another admin: back to the devices.
            if gone {
                if let close { close() } else { dismiss() }
            }
        }
        .alert(Text("Remove \(device?.name ?? "")?"), isPresented: $removing) {
            Button(role: .destructive) {
                Task { await model.remove(id) }
            } label: { Text("Remove") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("It will no longer sync with your devices. To add it again, scan its QR code again.")
        }
        .alert(Text("Make \(device?.name ?? "") an admin?"), isPresented: $promoting) {
            Button {
                Task { await model.makeAdmin(id) }
            } label: { Text("Make it an admin") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            // A key in a file is never an admin's (D-151): no such device
            // offers the action.
            device?.role == "phone"
                ? Text("It can then add and remove devices.")
                : Text("It can then add and remove devices with cbb pair and cbb remove. Its keys are in its hardware, which never lets them out.")
        }
        .alert(Text("Rename \(device?.name ?? "")"), isPresented: $renaming) {
            TextField(text: $newName) { Text("Name") }
            Button {
                Task { await model.rename(id, to: newName) }
            } label: { Text("Rename") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("Every device of the group shows the new name.")
        }
        .sheet(isPresented: $pasting) {
            if let d = device { PasteView(device: d) }
        }
        .alert(Text("\(confirmingAction.map(Self.actionName) ?? "") \(device?.name ?? "")?"),
               isPresented: Binding { confirmingAction != nil } set: { if !$0 { confirmingAction = nil } },
               presenting: confirmingAction) { name in
            Button(role: .destructive) {
                Task { await model.runAction(id, name: name) }
            } label: { Text(verbatim: Self.actionName(name)) }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: { _ in
            Text("It happens a minute from now; until then, Cancel the reboot or shutdown stops it.")
        }
        .alert(Text("Turn off the quick actions on \(device?.name ?? "")?"), isPresented: $turningOff) {
            Button(role: .destructive) {
                Task { await model.actionsOff(id) }
            } label: { Text("Turn all off") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("No admin can run them there until its user turns them on again on the device itself.")
        }
        .alert(Text("Unfreeze \(device?.name ?? "")?"), isPresented: $thawing) {
            Button {
                Task { await model.unfreeze(id) }
            } label: { Text("Unfreeze") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("Another admin froze this computer, as one does with a stolen one: it changes nothing and the others refuse it. Unfreeze it only if it is in safe hands; otherwise remove it.")
        }
        .alert(Text("Freeze \(device?.name ?? "")?"), isPresented: $freezing) {
            Button(role: .destructive) {
                Task { await model.freeze(id) }
            } label: { Text("Freeze") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("For a stolen admin: it changes nothing more and the others refuse it until an admin unfreezes or removes it.")
        }
        .alert(Text("Remove admin rights from \(device?.name ?? "")?"), isPresented: $demoting) {
            Button(role: .destructive) {
                Task { await model.takeAdmin(id) }
            } label: { Text("Remove admin rights") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("It stays in the group and syncs as before, but no longer adds or removes devices.")
        }
        .alert(Text("Stop \(device?.name ?? "") being a hub?"), isPresented: $unhubbing) {
            Button(role: .destructive) {
                Task { await model.stopHub(id) }
            } label: { Text("Stop being a hub") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            // Asked only of the last hub: said plainly, as the Mac app says it.
            Text("The group has no other hub: your devices that connect over the internet stop syncing until a device is a hub again. To keep them syncing, make another computer a hub first.")
        }
        .alert(Text("Make \(device?.name ?? "") a hub?"), isPresented: $hubbing) {
            Button {
                Task { await model.makeHub(id) }
            } label: { Text("Make it a hub") }
            Button(role: .cancel) {} label: { Text("Cancel") }
        } message: {
            Text("Your devices that connect over the internet then reach the group through it, through the project's forwarder at cbb.tools. Sync over the internet must be on there already; only its own user turns it on.")
        }
    }

    /// The name, badges and line, with the admin's menu; in a pane the
    /// menu and the cross stand on a row of their own above, so that the
    /// name has the pane's width.
    private func header(_ d: AppModel.Computer) -> some View {
        VStack(alignment: .leading, spacing: Tokens.spacingSmall) {
            if let close {
                HStack(spacing: Tokens.spacingSmall) {
                    Spacer()
                    Button(action: close) {
                        Image(systemName: "xmark").font(.body.weight(.semibold)).foregroundStyle(palette.text).glassCircle()
                    }
                    .accessibilityLabel(Text("Close"))
                    .accessibilityIdentifier("padCardClose")
                    // Escape on an iPad's keyboard closes the pane.
                    .keyboardShortcut(.cancelAction)
                }
            }
            title(d)
        }
    }

    private func title(_ d: AppModel.Computer) -> some View {
        HStack(alignment: .top, spacing: Tokens.spacingMedium) {
            DeviceIcon(device: d, size: 64)
            VStack(alignment: .leading, spacing: 4) {
                HStack(spacing: 6) {
                    Text(d.name).font(.system(.title2, design: .monospaced).weight(.bold)).lineLimit(2)
                    OnlineDot(online: d.online)
                }
                (d.throughHub ? Text("online through the hub") : d.online ? Text("online") : Text("offline"))
                    .font(.subheadline)
                    .foregroundStyle(d.online ? palette.accent : palette.textDim)
                DeviceChips(device: d, hub: model.hubMark(d) != nil)
                let line = [d.systemWithVersion, d.device?.version.map { "CBB " + $0 }, Self.keys(d)].compactMap { $0 }
                    .joined(separator: " · ")
                if !line.isEmpty {
                    Text(verbatim: line).font(.caption).foregroundStyle(palette.textDim)
                }
            }
            .accessibilityElement(children: .combine)
            .layoutPriority(1)
            Spacer()
        }
    }

    /// Where the device's keys are, as the group's records say.
    static func keys(_ d: AppModel.Computer) -> String? {
        switch d.keys {
        case "file": String(localized: "Keys in a file", bundle: .app)
        case "hardware": String(localized: "Keys in hardware", bundle: .app)
        case "proven": String(localized: "Keys in proven hardware", bundle: .app)
        default: nil
        }
    }

    /// Another device an admin muted: until when, and the way back, as
    /// Slack shows a pause. This phone's own sync is Home's On the local network
    /// switch.
    @ViewBuilder private func mutedLine(_ d: AppModel.Computer) -> some View {
        if !d.isSelf, model.shownMuted(d) {
            HStack(spacing: Tokens.spacingSmall) {
                Label {
                    if let until = d.muted?.until.flatMap({ MuteTime.until($0) }) {
                        Text("Muted until \(until)")
                    } else {
                        Text("Muted")
                    }
                } icon: { Image(systemName: "speaker.slash.fill") }
                    .foregroundStyle(palette.danger)
                Spacer(minLength: Tokens.spacingSmall)
                if d.may.contains("unmute") {
                    Button { Task { await model.setMuted(id, false) } } label: { Text("Unmute") }
                        .buttonStyle(.bordered)
                        .disabled(model.busy)
                }
            }
            .padding(Tokens.spacingMedium)
            .glassTile(.card)
        }
    }

    /// The row of icons an admin has for it: paste on it, mute, quick
    /// actions.
    @ViewBuilder private func iconRow(_ d: AppModel.Computer) -> some View {
        if model.isAdmin {
            HStack(spacing: Tokens.spacingSmall) {
                if d.takesPaste {
                    Button { pasting = true } label: { IconLabel(symbol: "keyboard", title: Text("Paste")) }
                        .buttonStyle(.plain)
                }
                muteIcon(d)
                // Members run quick actions.
                if !d.isSelf, d.online, d.role == "member" {
                    actionMenu(d)
                }
            }
            .foregroundStyle(palette.accent)
        }
    }

    /// The actions this phone may take on it now, as the engine lists
    /// them, a row each: a paired action shows its opposite once taken,
    /// the dangerous ones last and red, as Find My lists a device's.
    @ViewBuilder private func actions(_ d: AppModel.Computer) -> some View {
        let rows = actionRows(d)
        if model.isWaiting(d) {
            // Asked and not yet answered: whom it waits for, and nothing to
            // send again until the answer but Cancel, where the action has
            // a reverse (DC15, DC20).
            let w = model.waitingFor[d.id]
            HStack(spacing: 8) {
                ProgressView().controlSize(.small)
                if w?.cancelling == true {
                    Text("Cancelling…")
                        .font(.footnote)
                        .foregroundStyle(palette.textDim)
                } else {
                    Text("Waiting for \(d.name) to confirm…")
                        .font(.footnote)
                        .foregroundStyle(palette.textDim)
                    if w?.canCancel == true {
                        Spacer()
                        Button { Task { await model.cancelWaiting(d) } } label: { Text("Cancel") }
                            .font(.footnote.weight(.semibold))
                            .foregroundStyle(palette.accent)
                            .accessibilityIdentifier("cancel-waiting")
                    }
                }
            }
            .padding(.vertical, 4)
        }
        if !rows.isEmpty {
            VStack(alignment: .leading, spacing: 0) {
                ForEach(Array(rows.enumerated()), id: \.offset) { i, r in
                    if i > 0 { Divider().overlay(palette.line) }
                    r
                }
            }
            .glassTile(.card)
            .disabled(model.busy || model.isWaiting(d))
        }
    }

    private func actionRows(_ d: AppModel.Computer) -> [AnyView] {
        var rows: [AnyView] = []
        if d.may.contains("rename") {
            rows.append(AnyView(action("pencil", "Rename") { newName = d.name; renaming = true }))
        }
        if d.may.contains("make_admin") {
            rows.append(AnyView(action("star", "Make it an admin") { promoting = true }))
        } else if d.may.contains("take_admin") {
            rows.append(AnyView(action("star.slash", "Remove admin rights", danger: true) { demoting = true }))
        }
        if d.may.contains("stop_hub") {
            // A question only when it is the last hub (DC9).
            let other = model.devices.contains { $0.id != d.id && $0.hub }
            rows.append(AnyView(action("antenna.radiowaves.left.and.right.slash", "Stop being a hub", danger: true) {
                if other { Task { await model.stopHub(d.id) } } else { unhubbing = true }
            }))
        } else if d.may.contains("make_hub") {
            rows.append(AnyView(action("antenna.radiowaves.left.and.right", "Make it a hub") { hubbing = true }))
        }
        if d.may.contains("thaw") {
            rows.append(AnyView(action("snowflake", "Unfreeze") { thawing = true }))
        } else if d.may.contains("freeze") {
            rows.append(AnyView(action("snowflake", "Freeze", danger: true) { freezing = true }))
        }
        if d.may.contains("remove") {
            rows.append(AnyView(action("trash", "Remove", danger: true) { removing = true }))
        }
        return rows
    }

    private func action(_ symbol: String, _ title: LocalizedStringKey, danger: Bool = false, perform: @escaping () -> Void) -> some View {
        Button(action: perform) {
            Label(title, systemImage: symbol)
                .foregroundStyle(danger ? palette.danger : palette.accent)
                .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                .padding(.horizontal, Tokens.spacingMedium)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }

    /// What the group knows of it, a row each, one fact a row, on one
    /// line: a long value is cut in the middle.
    private func summary(_ d: AppModel.Computer) -> some View {
        VStack(spacing: 0) {
            row(Text("Type"), Text(d.kind.title))
            Divider().overlay(palette.line)
            row(Text("Role"), Text(d.roleTitle))
            if let mac = d.device?.mac {
                Divider().overlay(palette.line)
                row(Text("MAC address"), Text(verbatim: mac).monospaced())
            } else if d.kind == .phone || d.kind == .tablet {
                Divider().overlay(palette.line)
                row(Text("MAC address"), Text("hidden by the system").foregroundStyle(palette.textDim))
            }
            if d.forwardOnly {
                Divider().overlay(palette.line)
                row(Text("Copies"), Text("Passes them on, reads none"))
            }
            if let mark = model.hubMark(d) {
                Divider().overlay(palette.line)
                row(Text("Internet"), mark == .inUse ? Text("The group's hub, in use now") : Text("The group's hub"))
            }
            Divider().overlay(palette.line)
            deviceID(d)
        }
        .glassTile(.card)
    }

    /// The device ID on one line, cut in the middle; a tap copies it, and
    /// its menu shows it whole.
    private func deviceID(_ d: AppModel.Computer) -> some View {
        Button {
            UIPasteboard.general.string = d.id
            copied = true
            Task {
                try? await Task.sleep(for: .seconds(1.5))
                copied = false
            }
        } label: {
            HStack(spacing: Tokens.spacingSmall) {
                Text("Device ID").foregroundStyle(palette.textDim).fixedSize()
                Spacer(minLength: Tokens.spacingSmall)
                if copied {
                    Label { Text("Copied") } icon: { Image(systemName: "checkmark") }.foregroundStyle(palette.accent).fixedSize()
                } else {
                    Text(verbatim: d.id).monospaced().lineLimit(1).truncationMode(.middle).foregroundStyle(palette.text)
                    Image(systemName: "doc.on.doc").foregroundStyle(palette.textDim).accessibilityHidden(true)
                }
            }
            .padding(.horizontal, Tokens.spacingMedium)
            .frame(minHeight: 44)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .contextMenu { Text(verbatim: d.id) }
        .sensoryFeedback(.success, trigger: copied) { _, new in new }
        .accessibilityLabel(Text("Device ID"))
        .accessibilityValue(Text(verbatim: d.id))
        .accessibilityHint(Text("Copies it"))
    }

    private func row(_ label: Text, _ value: Text) -> some View {
        HStack(spacing: Tokens.spacingSmall) {
            label.foregroundStyle(palette.textDim).fixedSize()
            Spacer(minLength: Tokens.spacingSmall)
            value.lineLimit(1).truncationMode(.middle)
        }
        .padding(.horizontal, Tokens.spacingMedium)
        .frame(minHeight: 44)
        .accessibilityElement(children: .combine)
    }

    /// An admin mutes another device for the whole group, for a time or
    /// until turned back on, as Slack pauses notifications: its copies
    /// then reach no device of the group, and it still takes theirs. A
    /// muted device shows the way back above (mutedLine).
    @ViewBuilder private func muteIcon(_ d: AppModel.Computer) -> some View {
        if !d.isSelf, d.may.contains("mute"), !model.shownMuted(d) {
            if d.online {
                Menu {
                    Section {
                        ForEach(MuteTime.allCases) { t in
                            Button { Task { await model.setMuted(id, true, forMS: t.ms()) } } label: { Text(t.title) }
                        }
                    } header: {
                        Text("Its copies then reach no device of the group; it still takes theirs.")
                    }
                } label: {
                    IconLabel(symbol: "speaker.slash", title: Text("Mute"))
                }
            } else {
                // Out of reach for now: grey, with why.
                IconLabel(symbol: "speaker.slash", title: Text("Mute"))
                    .foregroundStyle(palette.textDim)
                    .accessibilityHint(Text("It is offline: mute it once it is online."))
            }
        }
    }

    /// The quick actions a device's hello says are on (docs/protocol.md,
    /// section 15): one runs at a tap, reboot and shut down ask again. The
    /// device defines each; its user turns them on there, and any admin
    /// turns them all off from here.
    private func actionMenu(_ d: AppModel.Computer) -> some View {
        Menu {
            Section {
                ForEach(d.actions, id: \.self) { name in
                    Button {
                        if name == "reboot" || name == "shutdown" {
                            confirmingAction = name
                        } else {
                            Task { await model.runAction(id, name: name) }
                        }
                    } label: { Text(verbatim: Self.actionName(name)) }
                }
            } header: {
                if d.actions.isEmpty {
                    Text("\(d.name) has no quick action turned on. Its user turns them on there, with sudo cbb action enable.")
                } else {
                    Text("The computer defines what each action does, and runs it only for the admins its user allowed.")
                }
            }
            Button(role: .destructive) { turningOff = true } label: { Text("Turn all off") }
        } label: {
            IconLabel(symbol: "bolt", title: Text("Quick actions"))
        }
    }

    /// The title of a quick action: the presets in words, the user's own by
    /// name.
    static func actionName(_ name: String) -> String {
        switch name {
        case "lock": String(localized: "Lock the screen", bundle: .app)
        case "sleep": String(localized: "Sleep", bundle: .app)
        case "reboot": String(localized: "Reboot", bundle: .app)
        case "shutdown": String(localized: "Shut down", bundle: .app)
        case "cancel-shutdown": String(localized: "Cancel the reboot or shutdown", bundle: .app)
        case "restart": String(localized: "Restart CBB", bundle: .app)
        case "keyboard-layout": String(localized: "Switch the keyboard's layout", bundle: .app)
        default: name
        }
    }
}

/// An icon over its name, a button of the card's row.
private struct IconLabel: View {
    let symbol: String
    let title: Text

    var body: some View {
        VStack(spacing: 4) {
            Image(systemName: symbol).font(.title3).accessibilityHidden(true)
            title.font(.caption).lineLimit(2).multilineTextAlignment(.center)
        }
        .frame(maxWidth: .infinity, minHeight: 64)
        .padding(.vertical, Tokens.spacingSmall)
        .glassTile(.card)
        .contentShape(Rectangle())
    }
}

/// The page's title on a phone; none in a pane, which leaves the page's.
private struct PageTitle: ViewModifier {
    let title: String?

    @ViewBuilder func body(content: Self.Content) -> some View {
        if let title {
            content.navigationTitle(Text(verbatim: title)).navigationBarTitleDisplayMode(.inline)
        } else {
            content
        }
    }
}
