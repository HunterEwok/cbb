// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// An action on a line of its own; danger: it has consequences. value: how it
// stands now, or nothing.
BackgroundItem {
    id: row
    property alias text: label.text
    property alias value: second.text
    property bool danger: false

    width: parent ? parent.width : 0
    height: Math.max(Theme.itemSizeSmall, label.height + 2 * Theme.paddingMedium)
    Accessible.role: Accessible.Button
    Accessible.name: value === "" ? text : text + ", " + value

    Label {
        id: label
        textFormat: Text.PlainText
        anchors.verticalCenter: parent.verticalCenter
        x: Theme.horizontalPageMargin
        width: (second.text === "" ? parent.width : parent.width / 2) - 2 * x
        wrapMode: Text.Wrap
        opacity: row.enabled ? 1 : 0.4
        color: row.danger ? Theme.errorColor : row.highlighted ? Theme.highlightColor : Theme.primaryColor
    }
    Label {
        id: second
        textFormat: Text.PlainText
        anchors { verticalCenter: parent.verticalCenter; right: parent.right; rightMargin: Theme.horizontalPageMargin }
        width: parent.width / 2 - Theme.horizontalPageMargin
        horizontalAlignment: Text.AlignRight
        truncationMode: TruncationMode.Fade
        color: Theme.secondaryHighlightColor
    }
}
