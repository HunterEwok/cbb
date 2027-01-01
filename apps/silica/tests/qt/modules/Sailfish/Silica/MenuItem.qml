// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    readonly property bool menuItem: true
    property string text
    property bool down: false
    signal clicked()
    width: parent ? parent.width : 0
    height: Theme.itemSizeExtraSmall
    Label { text: parent.text }
}
