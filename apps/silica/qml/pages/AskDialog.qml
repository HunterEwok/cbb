// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A question before something happens: yes does it, going back does nothing.
// What the person gives with it stands under the question. Its name, for the
// tests, is that of the button that it presses.
Dialog {
    id: dialog
    property string title
    property string body
    property string yes
    property string no
    property bool able: true
    default property alias content: given.data

    canAccept: able

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            DialogHeader {
                acceptText: dialog.yes
                cancelText: dialog.no
            }
            Para {
                font.pixelSize: Theme.fontSizeExtraLarge
                text: dialog.title
            }
            Para {
                kind: "hint"
                text: dialog.body
            }
            Column {
                id: given
                width: parent.width
                spacing: Theme.paddingMedium
            }
        }
        VerticalScrollDecorator {}
    }
}
