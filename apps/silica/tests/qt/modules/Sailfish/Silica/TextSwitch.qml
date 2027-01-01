// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

MouseArea {
    id: area
    property string text
    property string description
    property bool checked
    property bool automaticCheck: true
    property bool busy
    property bool highlighted: pressed
    width: parent ? parent.width : 0
    implicitHeight: Theme.itemSizeSmall + (words.visible ? words.height : 0)
    onClicked: if (automaticCheck) checked = !checked
    Label {
        x: 60
        width: parent.width - x - Theme.horizontalPageMargin
        wrapMode: Text.Wrap
        text: (area.checked ? "[x] " : "[ ] ") + area.text
        opacity: area.enabled ? 1 : 0.4
    }
    Label {
        id: words
        visible: text !== ""
        x: 60
        y: 40
        width: parent.width - x - Theme.horizontalPageMargin
        wrapMode: Text.Wrap
        font.pixelSize: Theme.fontSizeExtraSmall
        color: Theme.secondaryColor
        text: area.description
    }
}
