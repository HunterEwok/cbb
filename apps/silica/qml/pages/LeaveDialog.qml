// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// The main device of a group with other devices leaves only by removing
// them all (D-83): Settings names them from the list, or the engine named
// them when it refused a leave, and the person says whether all go. The
// admin PIN comes after.
Dialog {
    id: dialog
    // The devices the leave removes.
    property var others: []

    onAccepted: app.leave(true)

    Column {
        width: parent.width
        spacing: Theme.paddingMedium

        DialogHeader {
            title: qsTr("Remove every device and leave?")
            acceptText: qsTr("Remove all and leave")
        }
        Label {
            textFormat: Text.PlainText
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: qsTr("This device is the group's main device, so leaving removes every other device first: %1. Devices that are on and connected learn it now and stop syncing. Devices that are off keep the group until each one leaves it. Nothing undoes this.").arg(dialog.others.join(", "))
        }
    }
}
