// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A text beside a turning circle, gone while it is empty.
Row {
    property alias text: label.text

    visible: text !== ""
    x: Theme.horizontalPageMargin
    width: parent ? parent.width - 2 * x : 0
    spacing: Theme.paddingLarge

    BusyIndicator {
        id: circle
        anchors.verticalCenter: parent.verticalCenter
        size: BusyIndicatorSize.Small
        running: parent.visible
    }
    Label {
        id: label
        textFormat: Text.PlainText
        anchors.verticalCenter: parent.verticalCenter
        width: parent.width - circle.width - parent.spacing
        wrapMode: Text.Wrap
        color: Theme.highlightColor
    }
}
