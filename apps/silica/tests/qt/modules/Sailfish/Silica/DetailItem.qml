// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    property string label
    property string value
    width: parent ? parent.width : 0
    height: Theme.fontSizeMedium + Theme.paddingMedium
    Label { x: Theme.horizontalPageMargin; text: parent.label + "  " + parent.value; font.pixelSize: Theme.fontSizeSmall }
}
