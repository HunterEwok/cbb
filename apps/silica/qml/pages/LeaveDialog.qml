// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// The question before the main device closes the group for the other devices,
// which Settings names from the list, or the engine named when it refused a
// leave; the admin PIN comes after. With no others: before the phone leaves
// the group that is closed.
Dialog {
    id: dialog
    // The devices for which the group ends.
    property var others: []
    property bool closes: others.length > 0

    onAccepted: app.leave(closes)

    Column {
        width: parent.width
        spacing: Theme.paddingMedium

        DialogHeader {
            title: dialog.closes ? qsTr("Close the group?") : qsTr("Leave the group?")
            acceptText: dialog.closes ? qsTr("Close the group") : qsTr("Leave the group")
        }
        Label {
            textFormat: Text.PlainText
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: dialog.closes
                ? qsTr("This is the group's main device, so the group ends for every device: %1. Devices that are on erase it now, those that are off when they next reach this device. Nothing undoes this. This device stays in the closed group until you leave it.").arg(dialog.others.join(", "))
                : qsTr("The group is closed. Devices that were off learn it only from this device: once it leaves, they do not. The keys and the group's data on this device are deleted; the settings stay.")
        }
    }
}
