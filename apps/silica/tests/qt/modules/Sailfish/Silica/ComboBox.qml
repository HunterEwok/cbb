// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

MouseArea {
    id: box
    property string label
    property string description
    property var menu
    property int currentIndex: -1
    readonly property var items: menu ? menu.items : []
    readonly property string value: currentIndex >= 0 && currentIndex < items.length ? items[currentIndex].text : ""
    implicitHeight: Theme.itemSizeSmall
    width: parent ? parent.width : 0
    Label { x: Theme.horizontalPageMargin; text: box.label + "  " + box.value }
    Label { x: Theme.horizontalPageMargin; y: 40; text: box.description; font.pixelSize: Theme.fontSizeExtraSmall }

    // The person picks an item of the menu.
    function pick(index) {
        currentIndex = index
        items[index].clicked()
    }
}
