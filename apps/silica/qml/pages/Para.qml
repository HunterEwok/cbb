// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A paragraph of a page, as wide as its column, gone while it is empty. kind:
// what the person reads first, a "hint" under it, or an "error".
Label {
    textFormat: Text.PlainText
    property string kind: ""
    property bool middle: false

    visible: text !== ""
    x: Theme.horizontalPageMargin
    width: parent ? parent.width - 2 * x : 0
    wrapMode: Text.Wrap
    horizontalAlignment: middle ? Text.AlignHCenter : Text.AlignLeft
    font.pixelSize: kind === "hint" ? Theme.fontSizeSmall : Theme.fontSizeMedium
    color: kind === "error" ? Theme.errorColor : kind === "hint" ? Theme.secondaryHighlightColor : Theme.highlightColor
}
