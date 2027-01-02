// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// How this phone's exchange stands, always at the foot of Home. While CBB is
// off or something is wrong, a tap opens why, with what to do.
BackgroundItem {
    id: foot
    readonly property var home: (app.screens.HM || {}).home || {}
    readonly property bool explained: home.mark === "OFF" || home.mark === "TROUBLE"

    objectName: explained ? "why" : "connection"
    visible: app.screens.HM !== undefined
    width: parent ? parent.width : 0
    enabled: explained
    Accessible.role: explained ? Accessible.Button : Accessible.StaticText
    Accessible.name: mark.title
    onClicked: pageStack.push(Qt.resolvedUrl("WhyPage.qml"))

    ConnectionMark {
        id: mark
        anchors.verticalCenter: parent.verticalCenter
        x: Theme.horizontalPageMargin
        mark: foot.home.mark || ""
    }
    Label {
        textFormat: Text.PlainText
        anchors { left: mark.right; leftMargin: Theme.paddingMedium; right: more.left; verticalCenter: parent.verticalCenter }
        wrapMode: Text.Wrap
        font.pixelSize: Theme.fontSizeSmall
        color: foot.highlighted ? Theme.highlightColor : Theme.secondaryHighlightColor
        text: mark.title
    }
    Image {
        id: more
        visible: foot.explained
        anchors { verticalCenter: parent.verticalCenter; right: parent.right; rightMargin: Theme.horizontalPageMargin }
        source: "image://theme/icon-m-right"
    }
}
