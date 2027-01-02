// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices
import "text.js" as T

// A device's row in the list view of the main page and a collection's
// page: a live dot, its name, its kind, system and mark.
BackgroundItem {
    id: row
    property var device
    // On a big screen the main page chooses the device (DeviceTile).
    property var choose: null
    property bool chosen: false

    objectName: "d." + device.id

    height: Theme.itemSizeMedium
    highlighted: down || chosen
    onClicked: row.choose ? row.choose(row.device) : pageStack.push(Qt.resolvedUrl("DevicePage.qml"), { deviceId: row.device.id })

    Rectangle {
        id: dot
        x: Theme.horizontalPageMargin
        anchors.verticalCenter: parent.verticalCenter
        width: Theme.paddingMedium
        height: width
        radius: width / 2
        color: row.device.online || row.device.self ? Theme.highlightColor : "transparent"
        border.color: Theme.secondaryColor
        border.width: row.device.online || row.device.self ? 0 : 1
    }
    Column {
        anchors.left: dot.right
        anchors.leftMargin: Theme.paddingMedium
        anchors.right: parent.right
        anchors.rightMargin: Theme.horizontalPageMargin
        anchors.verticalCenter: parent.verticalCenter
        Label {
            textFormat: Text.PlainText
            width: parent.width
            text: Devices.name(row.device)
            color: row.highlighted ? Theme.highlightColor : Theme.primaryColor
            truncationMode: TruncationMode.Fade
        }
        Label {
            textFormat: Text.PlainText
            width: parent.width
            text: [Devices.kind(row.device), Devices.system(row.device)].concat(Devices.marks(row.device)).concat(row.device.muted ? [T.t("muted_mark")] : []).filter(function(s) { return s !== "" }).join(" · ")
            font.pixelSize: Theme.fontSizeExtraSmall
            color: Theme.secondaryColor
            truncationMode: TruncationMode.Fade
        }
    }
}
