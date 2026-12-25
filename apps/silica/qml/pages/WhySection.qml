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
        case "group_closed": return qsTr("The group was closed.")
        case "key_copied": return qsTr("This device's key was copied: another device uses it too.")
        case "behind": return qsTr("This device was away for too long.")
        case "sync_off": return r.until_ms ? qsTr("Sync is off on this device until %1.").arg(date) : qsTr("Sync is off on this device.")
        case "away_off": return qsTr("No device of the group is on this network.")
        case "new_network": return qsTr("The group's other computers cannot find this one on this network.")
        case "clock_off": return qsTr("The date or time is wrong on this device or on another one of the group.")
        case "no_proof": return qsTr("%1 is not a device of this group.").arg(r.value)
        case "not_met": return qsTr("Days since this device last met its group: %1.").arg(r.value)
        case "no_hub": return qsTr("Internet is on, but the group has no hub.")
        case "host_silent": return r.device ? qsTr("The group's main device %1 does not answer.").arg(r.device) : qsTr("The group's main device does not answer.")
        case "broken": return qsTr("An error stopped the group on this device.")
        case "key_lost": return qsTr("This device's security chip does not have the key to its group.")
        case "damaged": return qsTr("The saved group of this device is damaged.")
        case "disk_full": return qsTr("This device's storage is full.")
        case "alone": return qsTr("Connected, but no other device of the group is online.")
        case "muted": return r.until_ms ? qsTr("This device is muted until %1: its copies do not reach the group.").arg(date) : qsTr("This device is muted: its copies do not reach the group.")
        case "group_older": return qsTr("An earlier version of CBB made this group.")
        case "newer": return qsTr("The group has records of a newer version.")
        case "devices_offline": return qsTr("Offline: %1.").arg(names)
        case "devices_sync_off": return qsTr("Sync is off on: %1.").arg(names)
        case "devices_muted": return qsTr("Muted: %1.").arg(names)
        case "update": return qsTr("CBB %1 is available.").arg(r.value)
        case "nothing_here": return qsTr("The group sends nothing to this device.")
        default: return r.code
        }
    }

    function action(r) {
        switch (r.code) {
        case "not_in_group":
        case "removed": return qsTr("Start a group or join one.")
        case "group_closed": return qsTr("Devices that were off learn it from this device. When they have all been on, leave the group here.")
        case "key_copied":
        case "behind": return qsTr("Leave the group here, and add this device again.")
        case "sync_off": return qsTr("Turn sync on.")
        case "away_off": return qsTr("Turn on Internet.")
        case "new_network": return qsTr("If you trust this network, mark it as trusted.")
        case "clock_off": return qsTr("Set the date and time to automatic on both.")
        case "no_proof": return qsTr("Check the address.")
        case "not_met": return qsTr("Turn on another device of the group. If this device was removed, leave the group on it.")
        case "no_hub": return qsTr("Make one of your computers the hub, on its page in the app.")
        case "host_silent": return qsTr("Turn it on and bring it to this network.")
        case "broken": return qsTr("Restart this device. To see the cause, turn on Show error details.")
        case "key_lost": return qsTr("Leave the group on this device, then join again.")
        case "damaged": return qsTr("Leave the group on this device, then join again.")
        case "disk_full": return qsTr("Free up some space, then restart this device.")
        case "alone": return qsTr("Turn on another device of the group.")
        case "muted": return qsTr("Unmute it from a trusted device of the group.")
        case "group_older": return qsTr("Leave the group on every device, then make a new one.")
        case "newer": return qsTr("Update CBB on this device.")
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
