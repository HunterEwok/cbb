// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    property string title
    property string acceptText
    property string cancelText
    width: parent ? parent.width : 0
    height: Theme.itemSizeLarge
    Label { text: parent.cancelText }
    Label { objectName: "accept"; anchors.right: parent.right; text: parent.acceptText }
    Label { y: 40; text: parent.title }
}
