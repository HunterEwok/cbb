// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// What this phone allows once it joins, before Join a group or Join with
// an invitation goes on: a notice, not a list of consents, with Don't show
// again (docs/apps.md, "Before you join"). Accepted, the way in opens in
// its place.
Dialog {
    id: dialog
    // The page the way in opens.
    property string next

    acceptDestination: Qt.resolvedUrl(next)
    acceptDestinationAction: PageStackAction.Replace
    onAccepted: if (hide.checked) app.closeTip("join_notice")

    Column {
        width: parent.width
        spacing: Theme.paddingMedium

        DialogHeader {
            title: qsTr("Before you join")
            acceptText: qsTr("Continue")
        }
        Label {
            textFormat: Text.PlainText
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: qsTr("All devices in your group are yours, so this one allows everything from the start: sync over the internet is on, and your other devices can manage it. You can turn any of this off in Settings.")
        }
        TextSwitch {
            id: hide
            text: qsTr("Don't show again")
        }
    }
}
