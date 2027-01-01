// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

BackgroundItem {
    property var menu
    property bool menuOpen: false
    property bool openMenuOnPressAndHold: true
    property real contentHeight: Theme.itemSizeSmall
    implicitHeight: contentHeight
}
