// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// Leaving the group (docs/scenario.md, LV), in Settings and on Home. The main
// device of a group with other devices closes the group instead, after the
// dialog that names them; leaving a closed group has a dialog too, which says
// what it means for the devices that were off (LeaveDialog). Any other leave
// waits a few seconds, for the person to undo it. What goes wrong shows on
// Home, and the button may be pressed again.
Button {
    id: button

    property var others: app.root && !app.member.closed
        ? app.member.devices.filter(function(d) { return !d.self }).map(function(d) { return d.name }) : []

    // The phone leaves now, without a dialog.
    signal leaves

    anchors.horizontalCenter: parent.horizontalCenter
    enabled: !app.busy
    text: others.length > 0 ? qsTr("Close the group") : qsTr("Leave the group")
    onClicked: {
        if (others.length > 0 || app.member.closed)
            pageStack.push(Qt.resolvedUrl("LeaveDialog.qml"), { others: others })
        else
            remorse.execute(app.root ? qsTr("Leaving the group and deleting the main device's key")
                                     : qsTr("Leaving the group"), function() { app.leave(); button.leaves() })
    }

    RemorsePopup { id: remorse }
}
