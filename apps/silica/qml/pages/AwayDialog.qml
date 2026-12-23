// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// The consent before Internet, sync over the internet, turns on (D-82): what
// goes where, as on the other phones; accepting turns it on.
Dialog {
    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            DialogHeader {
                title: qsTr("Turn Internet on?")
                acceptText: qsTr("Turn on")
            }
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: qsTr("When this device is not on the local network, it syncs through your group's own hub, encrypted end to end.")
            }
        }
        VerticalScrollDecorator {}
    }
}
