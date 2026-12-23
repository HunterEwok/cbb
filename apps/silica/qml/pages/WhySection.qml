// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// "Why it does not sync" in the advanced settings (docs/apps.md): the core's
// reasons for this phone (the member's why), the one that stops the most
// first; the app only says each code in its words.
Column {
    id: section
    width: parent.width

    function title(r) {
        var names = (r.devices || []).join(", ")
        var date = r.until_ms ? Qt.formatDateTime(new Date(r.until_ms), Qt.DefaultLocaleShortDate) : ""
        switch (r.code) {
        case "not_in_group": return qsTr("This device is in no group.")
        case "removed": return qsTr("This device was removed from the group.")
        case "frozen": return qsTr("This device's rights as a trusted device are paused.")
        case "stopped": return qsTr("The group's records stop the exchange.")
        case "secrets_stopped": return qsTr("The group sends no secrets until its owner decides.")
        case "sync_off": return r.until_ms ? qsTr("Sync is off on this device until %1.").arg(date) : qsTr("Sync is off on this device.")
        case "only_device": return qsTr("This is the group's only device.")
        case "away_off": return qsTr("No device of the group is on this network.")
        case "new_network": return qsTr("The group's other computers cannot find this one on this network.")
        case "clock_off": return qsTr("The date or time is wrong on this device or on another one of the group.")
        case "no_proof": return qsTr("%1 is not a device of this group.").arg(r.value)
        case "not_met": return qsTr("Days since this device last met its group: %1.").arg(r.value)
        case "no_hub": return qsTr("Internet is on, but the group has no hub.")
        case "hub_not_met": return qsTr("Internet is on, but this device has not been on the hub's local network yet.")
        case "tunnel_blocked": return qsTr("The tunnel to the hub %1 does not get through.").arg(r.device)
        case "hub_unreachable": return qsTr("The hub %1 does not answer.").arg(r.device)
        case "host_silent": return qsTr("The group's main device %1 does not answer.").arg(r.device)
        case "broken": return qsTr("An error stopped the group on this device.")
        case "key_lost": return qsTr("This device's security chip does not have the key to its group.")
        case "alone": return qsTr("Connected, but no other device of the group is online.")
        case "relay_down": return qsTr("The relay does not answer.")
        case "hub_waiting": return qsTr("This device is the hub, and no device has connected yet.")
        case "muted": return r.until_ms ? qsTr("This device is muted until %1: its copies do not reach the group.").arg(date) : qsTr("This device is muted: its copies do not reach the group.")
        case "forwarder_down": return qsTr("The forwarder does not take this hub.")
        case "entries_stale": return qsTr("The list of the forwarders' entry points is out of date.")
        case "newer": return qsTr("The group has records of a newer version.")
        case "unreached": return qsTr("Devices on the local network cannot connect to this one: %1.").arg(names)
        case "devices_offline": return qsTr("Offline: %1.").arg(names)
        case "devices_sync_off": return qsTr("Sync is off on: %1.").arg(names)
        case "devices_muted": return qsTr("Muted: %1.").arg(names)
        case "update": return qsTr("CBB %1 is available.").arg(r.value)
        case "admins_conflict": return qsTr("Two admins disagree about a device: the group waits for its main device.")
        case "admits_conflict": return qsTr("Blocked until the main device decides: %1. Two admins admitted them differently.").arg(names)
        case "root_two_histories": return qsTr("The main device's key signed two different histories, so the group stopped.")
        case "recovery_fork": return qsTr("The group's recovery key was used twice, so the group stopped for good.")
        case "change_arriving": return qsTr("A change of the group's main device is on its way.")
        case "checkpoint_stuck": return qsTr("The main device's records wait for records no device has passed on.")
        case "owner_disagrees": return qsTr("This device and the group disagree about which device is the main one.")
        case "no_secrets_here": return qsTr("The group sends no secrets to this device.")
        case "nothing_here": return qsTr("The group sends nothing to this device.")
        case "copy_waits": return qsTr("A copy waits until this device learns which device sent it.")
        default: return r.code
        }
    }

    function action(r) {
        switch (r.code) {
        case "not_in_group": return qsTr("Start a group or join one.")
        case "removed": return qsTr("Leave the group on this device, then join again.")
        case "frozen": return qsTr("Ask the group's owner to restore its rights.")
        case "stopped": return qsTr("The group's owner decides on its alerts.")
        case "sync_off": return qsTr("Turn sync on.")
        case "only_device": return qsTr("Add a phone or a computer.")
        case "away_off": return qsTr("Turn on Internet.")
        case "new_network": return qsTr("If you trust this network, mark it as trusted.")
        case "clock_off": return qsTr("Set the date and time to automatic on both.")
        case "no_proof": return qsTr("Check the address.")
        case "not_met": return qsTr("Turn on another device of the group. If this device was removed, leave the group on it.")
        case "no_hub": return qsTr("Make one of your computers the hub, on its page in the app.")
        case "hub_not_met": return qsTr("Connect it once to the hub's local network while the hub is on: then it reaches the hub from anywhere.")
        case "tunnel_blocked": return qsTr("This network may block tunnels: turn on Strict networks on the hub.")
        case "hub_unreachable": return qsTr("Check that the hub is on and online.")
        case "host_silent": return qsTr("Turn it on and bring it to this network.")
        case "broken": return qsTr("Restart this device. To see the cause, turn on Show error details.")
        case "key_lost": return qsTr("Leave the group on this device, then join again.")
        case "alone": return qsTr("Turn on another device of the group.")
        case "relay_down": return qsTr("Check the internet connection; CBB tries again by itself.")
        case "hub_waiting": return qsTr("Devices reach it over the internet after they connect once to its local network with Internet on.")
        case "muted": return qsTr("Unmute it from a trusted device of the group.")
        case "forwarder_down": return qsTr("Devices that connect over the internet may not reach it; CBB tries again by itself.")
        case "entries_stale": return qsTr("Update CBB on a computer of the group.")
        case "newer": return qsTr("Update CBB on this device.")
        case "unreached": return qsTr("Let CBB through this computer's firewall.")
        case "admins_conflict": return qsTr("On the group's main device, decide in its alerts.")
        case "admits_conflict": return qsTr("On the main device, admit the device yourself, remove it, or remove one of the two admins.")
        case "root_two_histories": return qsTr("Move the group to a new main device with the group's recovery key.")
        case "recovery_fork": return qsTr("Make a new group and join your devices to it.")
        case "change_arriving": return qsTr("Keep this device on near the group's other devices until it arrives.")
        case "checkpoint_stuck": return qsTr("Turn on the group's other devices.")
        case "owner_disagrees": return qsTr("Leave the group on this device, then join again.")
        case "no_secrets_here": return qsTr("Ask the group's owner to let it have secrets.")
        case "nothing_here": return qsTr("Ask the group's owner to restore its rights.")
        default: return ""
        }
    }

    SectionHeader { text: qsTr("Why it does not sync") }

    Label {
        textFormat: Text.PlainText
        visible: app.member.why.length === 0
        x: Theme.horizontalPageMargin
        width: parent.width - 2 * Theme.horizontalPageMargin
        wrapMode: Text.Wrap
        color: Theme.highlightColor
        text: qsTr("Everything syncs.")
    }

    Repeater {
        model: app.member.why
        Column {
            width: section.width
            spacing: Theme.paddingSmall
            bottomPadding: Theme.paddingMedium

            Label {
                textFormat: Text.PlainText
                visible: index === 1
                x: Theme.horizontalPageMargin
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.secondaryHighlightColor
                text: qsTr("Also")
            }
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: index === 0 ? Theme.fontSizeLarge : Theme.fontSizeMedium
                color: modelData.level === "stop" ? Theme.errorColor : Theme.highlightColor
                text: section.title(modelData)
            }
            Label {
                textFormat: Text.PlainText
                visible: text !== ""
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.secondaryHighlightColor
                text: section.action(modelData)
            }
            Label {
                textFormat: Text.PlainText
                visible: app.errorDetails
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeExtraSmall
                font.family: "monospace"
                color: Theme.secondaryColor
                text: [modelData.code, modelData.detail || ""].filter(function (s) { return s !== "" }).join(": ")
            }
        }
    }
}
