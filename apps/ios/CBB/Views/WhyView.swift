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
/// each code in its words. The iPhone app and the Mac app share this file.
struct WhyList: View {
    /// The reasons; nil while they are not known yet.
    let reasons: [WhyReason]?
    /// Whether the error details are on: then each reason shows its code and
    /// the member's own words.
    let details: Bool
    /// Names the networks this computer is on now as home, as cbb network
    /// does (the Mac); nil where no reason asks for it (the phone).
    var homeNetwork: (() -> Void)? = nil
    /// The button that does what a reason asks (WH1, WH2, WH5), as the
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
                Text(verbatim: [r.code, r.detail].compactMap { $0 }.joined(separator: ": "))
                    .font(.caption.monospaced()).foregroundStyle(palette.textDim).textSelection(.enabled)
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
        case "frozen": Text("This device's rights as a trusted device are paused.")
        case "stopped": Text("The group's records stop the exchange.")
        case "secrets_stopped": Text("The group sends no secrets until its owner decides.")
        case "sync_off": r.until == nil ? Text("Sync is off on this device.") : Text("Sync is off on this device until \(date).")
        case "only_device": Text("This is the group's only device.")
        case "away_off": Text("No device of the group is on this network.")
        case "new_network": Text("The group's other computers cannot find this one on this network.")
        case "clock_off": Text("The date or time is wrong on this device or on another one of the group.")
        case "no_proof": Text("\(value) is not a device of this group.")
        case "not_met": Text("Days since this device last met its group: \(value).")
        case "no_hub": Text("Internet is on, but the group has no hub.")
        case "hub_not_met": Text("Internet is on, but this device has not been on the hub's local network yet.")
        case "tunnel_blocked": Text("The tunnel to the hub \(device) does not get through.")
        case "hub_unreachable": Text("The hub \(device) does not answer.")
        case "host_silent": Text("The group's main device \(device) does not answer.")
        case "broken": Text("An error stopped the group on this device.")
        case "key_lost": Text("This device's security chip does not have the key to its group.")
        case "alone": Text("Connected, but no other device of the group is online.")
        case "relay_down": Text("The relay does not answer.")
        case "hub_waiting": Text("This device is the hub, and no device has connected yet.")
        case "muted": r.until == nil ? Text("This device is muted: its copies do not reach the group.") : Text("This device is muted until \(date): its copies do not reach the group.")
        case "forwarder_down": Text("The forwarder does not take this hub.")
        case "entries_stale": Text("The list of the forwarders' entry points is out of date.")
        case "newer": Text("The group has records of a newer version.")
        case "unreached": Text("Devices on the local network cannot connect to this one: \(names).")
        case "devices_offline": Text("Offline: \(names).")
        case "devices_sync_off": Text("Sync is off on: \(names).")
        case "devices_muted": Text("Muted: \(names).")
        case "update": Text("CBB \(value) is available.")
        case "admins_conflict": Text("Two admins disagree about a device: the group waits for its main device.")
        case "admits_conflict": Text("Blocked until the main device decides: \(names). Two admins admitted them differently.")
        case "root_two_histories": Text("The main device's key signed two different histories, so the group stopped.")
        case "recovery_fork": Text("The group's recovery key was used twice, so the group stopped for good.")
        case "change_arriving": Text("A change of the group's main device is on its way.")
        case "checkpoint_stuck": Text("The main device's records wait for records no device has passed on.")
        case "owner_disagrees": Text("This device and the group disagree about which device is the main one.")
        case "no_secrets_here": Text("The group sends no secrets to this device.")
        case "nothing_here": Text("The group sends nothing to this device.")
        case "copy_waits": Text("A copy waits until this device learns which device sent it.")
        default: Text(verbatim: r.code)
        }
    }

    /// What to do, nil when there is nothing to do.
    static func action(_ r: WhyReason) -> Text? {
        let device = r.device ?? ""
        _ = device
        return switch r.code {
        case "not_in_group": Text("Start a group or join one.")
        case "removed": Text("Leave the group on this device, then join again.")
        case "frozen": Text("Ask the group's owner to restore its rights.")
        case "stopped": Text("The group's owner decides on its alerts.")
        case "sync_off": Text("Turn sync on.")
        case "only_device": Text("Add a phone or a computer.")
        case "away_off": Text("Turn on the Internet switch.")
        case "new_network": Text("If you trust this network, mark it as trusted.")
        case "clock_off": Text("Set the date and time to automatic on both.")
        case "no_proof": Text("Check the address.")
        case "not_met": Text("Turn on another device of the group. If this device was removed, leave the group on it.")
        case "no_hub": Text("Make one of your computers the hub, on its page in the app.")
        case "hub_not_met": Text("Connect it once to the hub's local network while the hub is on: then it reaches the hub from anywhere.")
        case "tunnel_blocked": Text("This network may block tunnels: turn on Strict networks on the hub.")
        case "hub_unreachable": Text("Check that the hub is on and online.")
        case "host_silent": Text("Turn it on and bring it to this network.")
        case "broken": Text("Restart this device. To see the cause, turn on Show error details.")
        case "key_lost":
            #if os(macOS)
            Text("If its disk was in another computer, put it back there. Otherwise leave the group on this device, then join again.")
            #else
            Text("Leave the group on this device, then join again.")
            #endif
        case "alone": Text("Turn on another device of the group.")
        case "relay_down": Text("Check the internet connection; CBB tries again by itself.")
        case "hub_waiting": Text("Devices reach it over the internet after they connect once to its local network with Internet on.")
        case "muted": Text("Unmute it from a trusted device of the group.")
        case "forwarder_down": Text("Devices that connect over the internet may not reach it; CBB tries again by itself.")
        case "entries_stale": Text("Update CBB on a computer of the group.")
        case "newer": Text("Update CBB on this device.")
        case "unreached": Text("Let CBB through this computer's firewall.")
        case "admins_conflict": Text("On the group's main device, decide in its alerts.")
        case "admits_conflict": Text("On the main device, admit the device yourself, remove it, or remove one of the two admins.")
        case "root_two_histories": Text("Move the group to a new main device with the group's recovery key.")
        case "recovery_fork": Text("Make a new group and join your devices to it.")
        case "change_arriving": Text("Keep this device on near the group's other devices until it arrives.")
        case "checkpoint_stuck": Text("Turn on the group's other devices.")
        case "owner_disagrees": Text("Leave the group on this device, then join again.")
        case "no_secrets_here": Text("Ask the group's owner to let it have secrets.")
        case "nothing_here": Text("Ask the group's owner to restore its rights.")
        default: nil
        }
    }
}
