// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// Joining by an invitation the user accepted (docs/protocol.md, section
// 12): the phone dials the invitation's server and shows the fingerprint the
// inviting admin compares. Joining on the local network is JoiningPage's.
Page {
    id: page
    property string invite: ""

    function start() {
        app.startJoinByInvite(invite)
    }

    // Started once the page is in place, as the page stack takes nothing
    // more while this page is still being pushed.
    property bool started: false
    onStatusChanged: {
        if (status === PageStatus.Active && !started) {
            started = true
            start()
        }
    }
    Component.onDestruction: if (app.join.state !== "joined") app.stopJoin()

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            PageHeader { title: qsTr("Join with an invitation") }

            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: app.join.state === "joined" ? qsTr("The phone is in the group now.")
                    : app.join.state === "failed" ? ""
                    : qsTr("Whoever invited you sees the same fingerprint on their device. Read it to them, so that they admit this phone. Keep this screen open.")
            }

            Label {
                textFormat: Text.PlainText
                visible: app.join.fingerprint !== "" && (app.join.state === "dialing" || app.join.state === "joining")
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                horizontalAlignment: Text.AlignHCenter
                text: app.join.fingerprint
                font.pixelSize: Theme.fontSizeExtraLarge
                font.bold: true
                wrapMode: Text.Wrap
            }

            Label {
                textFormat: Text.PlainText
                visible: app.join.state === "dialing"
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Connecting to the group's server…")
                color: Theme.secondaryHighlightColor
            }

            BusyIndicator {
                anchors.horizontalCenter: parent.horizontalCenter
                running: app.join.state === "joining" || app.join.state === "dialing" || app.busy
                visible: running
                size: BusyIndicatorSize.Medium
            }

            Label {
                textFormat: Text.PlainText
                visible: app.join.error !== "" && app.join.state !== "joined"
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: app.join.error
                wrapMode: Text.Wrap
                color: Theme.errorColor
            }

            Button {
                visible: app.join.state === "failed"
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Try again")
                onClicked: page.start()
            }
        }
        VerticalScrollDecorator {}
    }
}
