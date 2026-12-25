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
    /// Names the networks this computer is on now as home, as cbb network
    /// does (the Mac); nil where no reason asks for it (the phone).
    var homeNetwork: (() -> Void)? = nil
    /// The button that does what a reason asks (WH1, WH2), as the
    /// app does it; nil for a reason with none.
    var button: (WhyReason) -> AnyView? = { _ in nil }
    @Environment(\.palette) private var palette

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
                    Label { Text("Everything syncs.") } icon: { Image(systemName: "checkmark.circle") }
                }
            }
        } else {
            Section { ProgressView() }
        }
    }

    private func row(_ r: WhyReason, main: Bool) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            reason(r, main: main)
            if r.code == "new_network", let homeNetwork {
                Button(action: homeNetwork) { Text("Trust this network") }
                    .accessibilityIdentifier("why-local-network")
            }
            if let b = button(r) {
                b.accessibilityIdentifier("why-act-" + r.code)
            }
        }
    }

    private func reason(_ r: WhyReason, main: Bool) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Label {
                Self.title(r).font(main ? .headline : .body)
            } icon: {
                Image(systemName: Self.symbol(r)).foregroundStyle(r.level == "stop" ? palette.danger : palette.textDim)
            }
            if let a = Self.action(r) {
                a.font(.subheadline).foregroundStyle(palette.textDim)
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
        case "new_network": Text("The group's other computers cannot find this one on this network.")
        case "clock_off": Text("The date or time is wrong on this device or on another one of the group.")
        case "no_proof": Text("\(value) is not a device of this group.")
        case "not_met": Text("Days since this device last met its group: \(value).")
        case "no_hub": Text("Internet is on, but the group has no hub.")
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
        case "new_network": Text("If you trust this network, mark it as trusted.")
        case "clock_off": Text("Set the date and time to automatic on both.")
        case "no_proof": Text("Check the address.")
        case "not_met": Text("Turn on another device of the group. If this device was removed, leave the group on it.")
        case "no_hub": Text("Make one of your computers the hub, on its page in the app.")
        case "host_silent": Text("Turn it on and bring it to this network.")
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
        default: nil
        }
    }
}
