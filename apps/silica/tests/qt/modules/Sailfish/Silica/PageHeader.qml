// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    property string title
    property string description
    property int wrapMode
    width: parent ? parent.width : 0
    height: Theme.itemSizeLarge
    Label { objectName: "title"; text: parent.title }
    Label { y: 40; text: parent.description; font.pixelSize: Theme.fontSizeExtraSmall }
}
