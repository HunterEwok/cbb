// SPDX-License-Identifier: AGPL-3.0-only

import CBBKit
import CBBScreens
import SwiftUI

/// One device's card: its name, marks and one line of what it is, what this
/// phone may do to it now (DeviceCard), and the rest under More (docs/apps.md,
/// "The reference apps"). A page of its own on a phone; on a big screen a pane
/// beside the devices, which close hides.
struct DeviceDetailView: View {
    let id: AppModel.Computer.ID
    var close: (() -> Void)?
    @EnvironmentObject private var model: AppModel
    @Environment(\.palette) private var palette
    @Environment(\.dismiss) private var dismiss
    @State private var copied = false
    @State private var pasting = false
    /// The details under the buttons, open at first.
    @State private var more = true

    private var device: AppModel.Computer? { model.devices.first { $0.id == id } }

    var body: some View {
        ScrollView {
            if let d = device {
                VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
                    header(d)
                    WithScreen(screens: model.screens, name: Screens.DC.name) { screen in
                        // The screen of the device that the pane showed before is not this one's.
                        if let screen, screen.device.device.id.hex == id {
                            DeviceCard(screen: screen, problem: model.problem(of: screen), bundle: .app, paste: { pasting = true }, press: press) { icon in
                                SendFilesMenu(device: id) { icon }
                            }
                        }
                    }
                    DisclosureGroup(isExpanded: $more) { summary(d).padding(.top, Tokens.spacingSmall) } label: { Text("More") }
                        .tint(palette.text)
                    if let message = model.message {
                        Text(message).foregroundStyle(palette.textDim)
                    }
                }
                .padding(Tokens.spacingLarge)
            }
        }
        .background(AppBackground())
        .modifier(PageTitle(title: close == nil ? device?.name : nil))
        .opens(Screens.DC.name, in: model.screens) { $0.device = Data(hex: id) ?? Data() }
        .onChange(of: device == nil) { _, gone in
            // Removed here or by another admin: back to the devices.
            if gone {
                if let close { close() } else { dismiss() }
            }
        }
        .sheet(isPresented: $pasting) {
            if let d = device { PasteView(device: d) }
        }
    }

    private func press(_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) {
        model.message = nil
        Task { await model.screens.press(button, on: Screens.DC.name, with: with) }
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
                Text(d.name).font(.system(.title2, design: .monospaced).weight(.bold)).lineLimit(2)
                (d.online ? Text("online") : Text("offline"))
                    .font(.subheadline)
                    .foregroundStyle(d.online ? palette.accent : palette.textDim)
                DeviceChips(device: d)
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

    /// Where the device's keys are, as the device said when it joined.
    static func keys(_ d: AppModel.Computer) -> String {
        switch d.keys {
        case "file": String(localized: "Keys in a file", bundle: .app)
        case "hardware": String(localized: "Keys in hardware", bundle: .app)
        case "proven": String(localized: "Keys in proven hardware", bundle: .app)
        default: String(localized: "Key location unknown", bundle: .app)
        }
    }

    /// What the group knows of it, a row each, one fact a row, on one
    /// line: a long value is cut in the middle.
    private func summary(_ d: AppModel.Computer) -> some View {
        VStack(spacing: 0) {
            row(Text("Type"), Text(d.kind.title))
            Divider().overlay(palette.line)
            row(Text("Role"), Text(d.roleTitle))
            if let copy = copyTitle(d.groupCopy) {
                Divider().overlay(palette.line)
                row(Text("Copy of the group"), copy)
            }
            if let mac = d.device?.mac {
                Divider().overlay(palette.line)
                row(Text("MAC address"), Text(verbatim: mac).monospaced())
            } else if d.kind == .phone || d.kind == .tablet {
                Divider().overlay(palette.line)
                row(Text("MAC address"), Text("hidden by the system").foregroundStyle(palette.textDim))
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
