// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "arrange.js" as Arrange
import "devices.js" as Devices
import "text.js" as T

// A collection's tile on the main page (docs/apps.md, "Collections and the
// order of the tiles"): up to four of its devices' icons, its name and
// how many are online.
BackgroundItem {
    id: tile
    // On a big screen a collection opens as the sidebar's section.
    property var open: null
    property var collection // an item of Member::tiles of kind "collection"

    objectName: "c." + collection.id

    height: Theme.itemSizeExtraLarge + Theme.paddingLarge

    Rectangle {
        id: glyph
        anchors.horizontalCenter: parent.horizontalCenter
        y: Theme.paddingMedium - Theme.paddingSmall
        width: Theme.iconSizeMedium + 2 * Theme.paddingSmall
        height: width
        radius: Theme.paddingSmall
        color: "transparent"
        border.width: 1
        border.color: Theme.secondaryColor

        Grid {
            anchors.centerIn: parent
            columns: 2
            Repeater {
                model: tile.collection.devices.slice(0, 4)
                Image {
                    width: Theme.iconSizeMedium / 2
                    height: width
                    source: Devices.icon(modelData) + "?" + (tile.highlighted ? Theme.highlightColor : Theme.primaryColor)
                    sourceSize.width: width
                    sourceSize.height: height
                }
            }
        }
    }

    Column {
        anchors.top: glyph.bottom
        anchors.topMargin: Theme.paddingSmall
        x: Theme.paddingSmall
        width: parent.width - 2 * Theme.paddingSmall

        Label {
            textFormat: Text.PlainText
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: tile.collection.name
            font.pixelSize: Theme.fontSizeSmall
            color: tile.highlighted ? Theme.highlightColor : Theme.primaryColor
            truncationMode: TruncationMode.Fade
        }
        Label {
            textFormat: Text.PlainText
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: T.t("collection_online", Arrange.online(tile.collection.devices), tile.collection.devices.length)
            font.pixelSize: Theme.fontSizeExtraSmall
            color: Theme.secondaryColor
            truncationMode: TruncationMode.Fade
        }
    }

    onClicked: tile.open ? tile.open(tile.collection.id) : pageStack.push(Qt.resolvedUrl("CollectionPage.qml"), { collection: tile.collection.id })
}
