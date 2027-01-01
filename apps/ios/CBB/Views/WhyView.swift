// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#if canImport(CBBKit)
import CBBKit
#else
import CBBModel
#endif
import SwiftUI

/// The screen "Why it does not sync" in the advanced settings (docs/apps.md,
/// "Why it does not sync"): the reason that stops the most, large, with what
/// to do, then the others. The core decides the reasons; the app only says
/// each code in its words. The iPhone app, the Mac app and the watch share
/// this file.
struct WhyList: View {
    /// The reasons; nil while they are not known yet.
    let reasons: [WhyReason]?
    /// Whether the error details are on: then each reason shows its code and
    /// the member's own words.
    let details: Bool
    /// The button that does what a reason asks; nil for a reason with none.
    var button: (WhyReason) -> AnyView? = { _ in nil }
    /// What to do in other words than those of the reason; nil for these.
    var advice: (WhyReason) -> Text? = { _ in nil }
    @Environment(\.palette) private var palette
    @Environment(\.dynamicTypeSize) private var textSize

    var body: some View {
        if let reasons {
            if let first = reasons.first {
                Section {
                    row(first, main: true)
                }
                if reasons.count > 1 {
                    Section {
                        ForEach(reasons.dropFirst(), id: \.self) { row($0, main: false) }
                    } header: { Text("Also") }
                }
            } else {
                Section {
                    // The stack stays while `line` changes its layout with the text size,
                    // as it does for a reason: VoiceOver keeps one element.
                    VStack(alignment: .leading, spacing: 4) {
                        line(Text("Everything syncs.").font(.headline), Image(systemName: "checkmark.circle"))
                    }
                    .accessibilityElement(children: .combine)
                }
            }
        } else {
            Section { ProgressView() }
        }
    }

    private func row(_ r: WhyReason, main: Bool) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            reason(r, main: main)
            if let b = button(r) { b }
        }
    }

    /// A symbol before its words; at the largest text sizes over them, so that they
    /// have the whole width.
    @ViewBuilder private func line(_ words: Text, _ symbol: some View) -> some View {
        if textSize.isAccessibilitySize {
            VStack(alignment: .leading, spacing: 4) {
                symbol.accessibilityHidden(true)
                words.fixedSize(horizontal: false, vertical: true)
            }
        } else {
            Label { words } icon: { symbol }
        }
    }

    private func reason(_ r: WhyReason, main: Bool) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            line(Self.title(r).font(main ? .headline : .body),
                 Image(systemName: Self.symbol(r)).foregroundStyle(r.level == "stop" ? palette.danger : palette.textDim))
            if let a = advice(r) ?? Self.action(r) {
                a.font(.subheadline).foregroundStyle(palette.textDim).fixedSize(horizontal: false, vertical: true)
            }
            if details {
                let words = Text(verbatim: [r.code, r.detail].compactMap { $0 }.joined(separator: ": "))
                    .font(.caption.monospaced()).foregroundStyle(palette.textDim)
                #if os(watchOS)
                words
                #else
                words.textSelection(.enabled)
                #endif
            }
        }
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("why-" + r.code)
    }

    static func symbol(_ r: WhyReason) -> String {
        switch r.level {
        case "stop": "xmark.octagon"
        case "warn": "exclamationmark.triangle"
        default: "info.circle"
        }
    }

    /// What is wrong, in the app's words.
    static func title(_ r: WhyReason) -> Text {
        let device = r.device ?? "", value = r.value ?? ""
        let names = ListFormatter.localizedString(byJoining: r.devices ?? [])
        let date = r.until?.formatted(date: .abbreviated, time: .shortened) ?? ""
        _ = (device, value, names, date)
        return switch r.code {
        case "not_in_group": Text("This device is in no group.")
        case "removed": Text("This device was removed from the group.")
        case "group_closed": Text("The group was closed.")
        case "key_copied": Text("This device's key was copied: another device uses it too.")
        case "behind": Text("This device was away for too long.")
        case "sync_off": r.until == nil ? Text("Sync is off on this device.") : Text("Sync is off on this device until \(date).")
        case "away_off": Text("No device of the group is on this network.")
        case "internet_off": Text("This watch does not sync over the internet.")
        case "new_network": Text("The group's other computers cannot find this one on this network.")
        case "clock_off": Text("The date or time is wrong on this device or on another one of the group.")
        case "no_proof": Text("\(value) is not a device of this group.")
        case "not_met": Text("Days since this device last met its group: \(value).")
        case "host_silent": device.isEmpty ? Text("The group's main device does not answer.") : Text("The group's main device \(device) does not answer.")
        case "broken": Text("An error stopped the group on this device.")
        case "key_lost": Text("This device's security chip does not have the key to its group.")
        case "damaged": Text("The saved group of this device is damaged.")
        case "disk_full": Text("This device's storage is full.")
        case "alone": Text("Connected, but no other device of the group is online.")
        case "muted": r.until == nil ? Text("This device is muted: its copies do not reach the group.") : Text("This device is muted until \(date): its copies do not reach the group.")
        case "group_older": Text("An earlier version of CBB made this group.")
        case "newer": Text("The group has records of a newer version.")
        case "devices_offline": Text("Offline: \(names).")
        case "devices_sync_off": Text("Sync is off on: \(names).")
        case "devices_muted": Text("Muted: \(names).")
        case "update": Text("CBB \(value) is available.")
        case "nothing_here": Text("The group sends nothing to this device.")
        // Without an address it is the project's own.
        case "server": value.isEmpty ? Text("cbb.tools does not answer.") : Text("The group's server \(value) does not answer.")
        case "server_certificate": Text("Apple Watch does not accept the certificate of \(value.isEmpty ? "cbb.tools" : value).")
        default: Text(verbatim: r.code)
        }
    }

    /// What to do, nil when there is nothing to do.
    static func action(_ r: WhyReason) -> Text? {
        switch r.code {
        case "not_in_group", "removed": Text("Start a group or join one.")
        case "group_closed":
            #if os(watchOS)
            nil
            #else
            Text("Devices that were off learn it from this device. When they have all been on, leave the group here.")
            #endif
        case "key_copied", "behind": Text("Leave the group here, and add this device again.")
        case "sync_off": Text("Turn sync on.")
        case "away_off": Text("Turn on the Internet switch.")
        case "internet_off": Text("Turn on the Internet switch on the iPhone and Sync without iPhone in this watch's settings.")
        case "new_network": Text("If you trust this network, mark it as trusted.")
        case "clock_off": Text("Set the date and time to automatic on both.")
        case "no_proof": Text("Check the address.")
        case "not_met": Text("Turn on another device of the group. If this device was removed, leave the group on it.")
        case "host_silent":
            #if os(watchOS)
            Text("Turn it on and connect it to the internet.")
            #else
            Text("Turn it on and bring it to this network.")
            #endif
        case "broken": Text("Restart this device. To see the cause, turn on Show error details.")
        case "damaged": Text("Leave the group on this device, then join again.")
        case "disk_full": Text("Free up some space, then restart this device.")
        case "key_lost":
            #if os(macOS)
            Text("If its disk was in another computer, put it back there. Otherwise leave the group on this device, then join again.")
            #else
            Text("Leave the group on this device, then join again.")
            #endif
        case "alone": Text("Turn on another device of the group.")
        case "muted": Text("Unmute it from a trusted device of the group.")
        case "group_older": Text("Leave the group on every device, then make a new one.")
        case "newer": Text("Update CBB on this device.")
        case "nothing_here": Text("Ask the group's owner to restore its rights.")
        // To a watch without its iPhone the server is the only way.
        case "server" where r.level == "stop": Text("Check that this device is online.")
        case "server": Text("On the local network your devices still sync.")
        case "server_certificate": Text("The server needs a certificate from a public authority, such as Let's Encrypt.")
        default: nil
        }
    }
}
