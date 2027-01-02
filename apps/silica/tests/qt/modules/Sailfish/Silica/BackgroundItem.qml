// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

MouseArea {
    property bool down: pressed && containsMouse
    property bool highlighted: down
    property color highlightedColor
    property alias contentItem: content
    default property alias _content: content.data
    implicitHeight: Theme.itemSizeSmall
    width: parent ? parent.width : 0
    Item {
        id: content
        anchors.fill: parent
    }
}
