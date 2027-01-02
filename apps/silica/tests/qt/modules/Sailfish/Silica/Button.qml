// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

MouseArea {
    property string text
    property bool down: pressed && containsMouse
    property color color: Theme.primaryColor
    property real preferredWidth: 200
    implicitWidth: Math.max(preferredWidth, label.implicitWidth + 2 * Theme.paddingLarge)
    implicitHeight: Theme.itemSizeExtraSmall
    opacity: enabled ? 1 : 0.4
    Rectangle {
        anchors.fill: parent
        color: Theme.rgba(parent.color, 0.2)
    }
    Label {
        id: label
        anchors.centerIn: parent
        color: parent.color
        text: parent.text
    }
}
