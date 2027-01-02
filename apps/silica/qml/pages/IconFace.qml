// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic

// A button of a device's card: an icon over its name.
BackgroundItem {
    id: face
    property var screen
    property string name
    property string icon
    property string text

    objectName: name
    enabled: Logic.can(screen, name)
    height: words.y + words.height + Theme.paddingMedium
    Accessible.role: Accessible.Button
    Accessible.name: text

    Image {
        id: image
        anchors.horizontalCenter: parent.horizontalCenter
        y: Theme.paddingMedium
        width: Theme.iconSizeMedium
        height: width
        opacity: face.enabled ? 1 : 0.4
        source: face.icon + "?" + (face.highlighted ? Theme.highlightColor : Theme.primaryColor)
        sourceSize { width: width; height: width }
    }
    Label {
        id: words
        textFormat: Text.PlainText
        anchors.top: image.bottom
        width: parent.width
        horizontalAlignment: Text.AlignHCenter
        wrapMode: Text.Wrap
        font.pixelSize: Theme.fontSizeExtraSmall
        opacity: face.enabled ? 1 : 0.4
        color: face.highlighted ? Theme.highlightColor : Theme.primaryColor
        text: face.text
    }
}
