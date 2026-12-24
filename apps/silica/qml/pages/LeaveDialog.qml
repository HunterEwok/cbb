// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// The question before the main device closes the group for the other devices,
// which Settings names from the list, or the engine named when it refused a
// leave; the admin PIN comes after. With no others: before the phone leaves
// the group that is closed. With behind: before the main device, whose key for
// closing is gone, leaves the group to the others.
Dialog {
    id: dialog
    // The devices for which the group ends, or that keep it.
    property var others: []
    property bool behind: false
    property bool closes: others.length > 0 && !behind

    onAccepted: behind ? app.leaveWithoutClosing() : app.leave(closes)

    // What leaving without closing means. The recovery key comes first,
    // unless the group says that nobody kept one.
    function behindText() {
        var unsaved = app.member.notices.some(function(n) { return n.kind === "recovery_not_saved" })
        return [qsTr("The key that closes the group is gone from this device for good, so the group cannot be closed."),
                unsaved ? "" : qsTr("If you have the group's recovery key, use it first: with it, another device of the group becomes the main one, and the group goes on."),
                qsTr("If this device leaves now, the others do not hear of it. They keep the group, without a main device, until you leave it on each of them: %1.").arg(others.join(", "))]
            .filter(function(s) { return s !== "" }).join("\n\n")
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingMedium

            DialogHeader {
                title: dialog.behind ? qsTr("Leave the group without closing it?") : dialog.closes ? qsTr("Close the group?") : qsTr("Leave the group?")
                acceptText: dialog.behind ? qsTr("Leave without closing") : dialog.closes ? qsTr("Close the group") : qsTr("Leave the group")
            }
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: dialog.behind ? dialog.behindText() : dialog.closes
                    ? qsTr("This is the group's main device, so the group ends for every device: %1. Devices that are on erase it now, those that are off when they next reach this device. Nothing undoes this. This device stays in the closed group until you leave it.").arg(dialog.others.join(", "))
                    : qsTr("The group is closed. Devices that were off learn it only from this device: once it leaves, they do not. The keys and the group's data on this device are deleted; the settings stay.")
            }
        }
    }
}
