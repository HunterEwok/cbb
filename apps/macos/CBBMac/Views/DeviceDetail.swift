// SPDX-License-Identifier: AGPL-3.0-only

import CBBAPI
import CBBModel
import CBBScreens
import SwiftUI

/// One device beside the devices, always there: this Mac's at first, then
/// the one chosen last, and this Mac's again once that one leaves the
/// group. What this Mac may do to it now (DeviceCard), each step confirmed with
/// macOS's prompt, between what it is and the rest under More (docs/apps.md,
/// "The reference apps").
struct DeviceDetail: View {
    let id: String
    @EnvironmentObject private var model: MacModel
    @Environment(\.palette) private var palette
    @Environment(\.themeStyle) private var style
    /// The details under the buttons, open at first.
    @State private var more = true
    @State private var copied = false

    private var device: Device? { model.devices.first { $0.id == id } }

    var body: some View {
        ScrollView {
            if let d = device {
                VStack(alignment: .leading, spacing: Tokens.spacingLarge) {
                    header(d)
                    WithScreen(screens: model.screens, name: Screens.DC.name) { screen in
                        // The screen of the device chosen before is not this one's.
                        if let screen, screen.device.device.id.hex == id {
                            DeviceCard(screen: screen, problem: model.problem(of: screen), bundle: .main, paste: nil, press: press) { icon in
                                Button(action: send) { icon }
                            }
                        }
                    }
                    if let message = model.message {
                        Text(verbatim: message).font(.callout).foregroundStyle(palette.textDim).textSelection(.enabled)
                    }
                    DisclosureGroup(isExpanded: $more) { summary(d) } label: { Text("More") }
                }
                .padding(Tokens.spacingLarge)
            }
        }
        // A panel beside the tiles: the window's own color, without its
        // grid, framed as a tile is, inset from the window's edges.
        .background(palette.background, in: RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous).strokeBorder(palette.line, lineWidth: max(style.stroke, 1)))
        .clipShape(RoundedRectangle(cornerRadius: style.radiusCard, style: .continuous))
        .shadow(color: .black.opacity(palette.dark ? 0.3 : 0.12), radius: 10, y: 4)
        .padding([.top, .bottom, .trailing], Tokens.spacingMedium)
        .opens(Screens.DC.name, in: model.screens) { $0.device = Data(hex: id) ?? Data() }
    }

    private func press(_ button: String, _ with: Cbb_Api_V1_ScreenPress.OneOf_With?) {
        model.message = nil
        Task { await model.screens.press(button, on: Screens.DC.name, with: with) }
    }

    /// Chooses files for the device (DC8).
    private func send() {
        Task {
            let urls = await FileSender.pick(for: NSApp.keyWindow)
            if !urls.isEmpty { await model.send(urls, to: id) }
        }
    }

    /// Its icon, name and whether it is online, its marks and, in one
    /// line, its system and CBB's version.
    private func header(_ d: Device) -> some View {
        HStack(alignment: .top, spacing: Tokens.spacingMedium) {
            DeviceIcon(device: d, size: 56)
            VStack(alignment: .leading, spacing: 4) {
                Text(verbatim: d.name).font(.system(.title2, design: .monospaced).weight(.bold)).lineLimit(2)
                (d.online ? Text("online") : Text("offline"))
                    .font(.subheadline)
                    .foregroundStyle(d.online ? palette.accent : palette.textDim)
                DeviceChips(device: d)
                let line = [d.systemWithVersion, d.version.map { "CBB " + $0 }, Self.keys(d)].compactMap { $0 }
                    .joined(separator: " · ")
                if !line.isEmpty {
                    Text(verbatim: line).font(.caption).foregroundStyle(palette.textDim).lineLimit(2)
                }
            }
            .accessibilityElement(children: .combine)
            Spacer()
        }
    }

    /// Where the device's keys are, as the device said when it joined.
    static func keys(_ d: Device) -> String {
        switch d.key {
        case .keyFiles: String(localized: "Keys in a file")
        case .keyHardware: String(localized: "Keys in hardware")
        case .keyProven: String(localized: "Keys in proven hardware")
        default: String(localized: "Key location unknown")
        }
    }

    /// What the group knows of it, a row each, one fact a row, on one
    /// line: a long value is cut in the middle and shown whole on the
    /// pointer's help.
    private func summary(_ d: Device) -> some View {
        VStack(spacing: 0) {
            row(Text("Type"), Text(d.kind.title))
            line
            row(Text("Role"), Text(d.roleTitle))
            if let copy = copyTitle(d.groupCopy) {
                line
                row(Text("Copy of the group"), copy)
            }
            if let mac = d.mac {
                line
                row(Text("MAC address"), Text(verbatim: mac).monospaced(), help: mac)
            } else if d.kind == .phone || d.kind == .tablet {
                line
                row(Text("MAC address"), Text("hidden by the system").foregroundStyle(palette.textDim))
            }
            if !d.online, !d.isSelf, d.lastSeenMS > 0 {
                line
                row(Text("Last seen"), Text(Date(timeIntervalSince1970: Double(d.lastSeenMS) / 1000), style: .relative))
            }
            line
            deviceID(d)
        }
        .glassTile(.card)
    }

    /// The device ID on one line, cut in the middle: the pointer shows it
    /// whole, a click copies it.
    private func deviceID(_ d: Device) -> some View {
        Button {
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(d.id, forType: .string)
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
                    Text(verbatim: d.id).monospaced().lineLimit(1).truncationMode(.middle)
                    Image(systemName: "doc.on.doc").foregroundStyle(palette.textDim).accessibilityHidden(true)
                }
            }
            .padding(.horizontal, Tokens.spacingMedium)
            .frame(minHeight: 36)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(Text(verbatim: d.id))
        .accessibilityLabel(Text("Device ID"))
        .accessibilityValue(Text(verbatim: d.id))
        .accessibilityHint(Text("Copies it"))
    }

    private var line: some View { Divider().overlay(palette.line) }

    private func row(_ label: Text, _ value: Text, help: String? = nil) -> some View {
        HStack(spacing: Tokens.spacingSmall) {
            label.foregroundStyle(palette.textDim).fixedSize()
            Spacer(minLength: Tokens.spacingSmall)
            value.lineLimit(1).truncationMode(.middle)
        }
        .padding(.horizontal, Tokens.spacingMedium)
        .frame(minHeight: 36)
        .help(help.map { Text(verbatim: $0) } ?? Text(verbatim: ""))
        .accessibilityElement(children: .combine)
    }
}
