// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A name and what it is, in one line.
Row {
    property alias name: first.text
    property alias value: second.text
    property bool bad: false

    x: Theme.horizontalPageMargin
    width: parent ? parent.width - 2 * x : 0
    spacing: Theme.paddingMedium

    Label {
        id: first
        textFormat: Text.PlainText
        width: (parent.width - parent.spacing) / 2
        wrapMode: Text.Wrap
        color: Theme.secondaryHighlightColor
    }
    Label {
        id: second
        textFormat: Text.PlainText
        width: first.width
        wrapMode: Text.Wrap
        color: bad ? Theme.errorColor : Theme.highlightColor
    }
}
