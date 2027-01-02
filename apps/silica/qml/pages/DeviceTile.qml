// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// A device's tile on the main page (docs/apps.md, "Screens", Home): its
// icon, a live dot, its name, its system and, on a line of its own, its
// mark, so a narrow tile cuts neither.
BackgroundItem {
    id: tile
    property var device
    // On a big screen the main page chooses the device, whose card stands
    // beside the tiles, and outlines its tile; elsewhere a tap opens its page.
    property var choose: null
    property bool chosen: false

    objectName: "d." + device.id

    highlighted: down || chosen
    Rectangle {
        visible: tile.chosen
        anchors.fill: parent
        color: "transparent"
        radius: Theme.paddingSmall
        border.width: 2
        border.color: Theme.highlightColor
    }

    height: words.y + nameLabel.height + 2 * systemLabel.height + Theme.paddingMedium

    Item {
        id: glyph
        anchors.horizontalCenter: parent.horizontalCenter
        y: Theme.paddingMedium
        width: Theme.iconSizeMedium
        height: Theme.iconSizeMedium

        Image {
            id: image
            anchors.fill: parent
            source: Devices.icon(tile.device) + "?" + (tile.highlighted ? Theme.highlightColor : Theme.primaryColor)
            sourceSize.width: width
            sourceSize.height: height
        }
        Label {
            textFormat: Text.PlainText
            visible: image.status !== Image.Ready
            anchors.centerIn: parent
            text: Devices.name(tile.device).charAt(0).toUpperCase()
            font.pixelSize: Theme.fontSizeLarge
            color: tile.highlighted ? Theme.highlightColor : Theme.primaryColor
        }
        Rectangle {
            visible: !!(tile.device.online || tile.device.self)
            anchors.right: parent.right
            anchors.top: parent.top
            width: Theme.paddingMedium
            height: width
            radius: width / 2
            color: Theme.highlightColor
        }
    }

    Column {
        id: words
        anchors.top: glyph.bottom
        anchors.topMargin: Theme.paddingSmall
        x: Theme.paddingSmall
        width: parent.width - 2 * Theme.paddingSmall

        Label {
            id: nameLabel
            textFormat: Text.PlainText
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: Devices.name(tile.device)
            font.pixelSize: Theme.fontSizeSmall
            color: tile.highlighted ? Theme.highlightColor : Theme.primaryColor
            truncationMode: TruncationMode.Fade
        }
        Label {
            id: systemLabel
            textFormat: Text.PlainText
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: Devices.system(tile.device) || Devices.kind(tile.device)
            font.pixelSize: Theme.fontSizeExtraSmall
            color: Theme.secondaryColor
            truncationMode: TruncationMode.Fade
        }
        Label {
            textFormat: Text.PlainText
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: Devices.marks(tile.device).concat(tile.held === "" ? [] : [tile.held]).join(" · ")
            font.pixelSize: Theme.fontSizeExtraSmall
            color: Theme.secondaryColor
            truncationMode: TruncationMode.Fade
        }
    }

    onClicked: tile.choose ? tile.choose(tile.device) : pageStack.push(Qt.resolvedUrl("DevicePage.qml"), { deviceId: tile.device.id })

    // The corner that mutes another device for the group or unmutes it (HM11),
    // while the engine lets this phone do it. A tap mutes until it is undone, a
    // long press picks a time.
    readonly property bool muted: device.muted === true
    readonly property bool cornered: Devices.may(device, "mute") || Devices.may(device, "unmute")
    // Another device is muted, or CBB is off on this one.
    readonly property string held: {
        var home = device.self && app.screens.HM ? app.screens.HM.home : undefined
        if (home && home.on === false) {
            var until = Devices.until(home.offUntilMs)
            return until === "" ? T.t("sync_off_2") : T.t("sync_off_until_2", until)
        }
        return muted ? T.t("muted_mark") : ""
    }

    // Muted, the tile's line turns dashed in the warning colour.
    Canvas {
        id: dashes
        anchors.fill: parent
        visible: tile.muted
        onVisibleChanged: requestPaint()
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
        onPaint: {
            var c = getContext("2d")
            c.reset()
            c.strokeStyle = Theme.errorColor
            c.lineWidth = 2
            // Dashes drawn one by one: Qt 5.6's canvas has no line dash.
            function dashed(x1, y1, x2, y2) {
                var len = Math.sqrt((x2 - x1) * (x2 - x1) + (y2 - y1) * (y2 - y1))
                c.beginPath()
                for (var t = 0; t < len; t += 14) {
                    var e = Math.min(t + 8, len)
                    c.moveTo(x1 + (x2 - x1) * t / len, y1 + (y2 - y1) * t / len)
                    c.lineTo(x1 + (x2 - x1) * e / len, y1 + (y2 - y1) * e / len)
                }
                c.stroke()
            }
            var r = width - 1, b = height - 1
            dashed(1, 1, r, 1); dashed(r, 1, r, b); dashed(r, b, 1, b); dashed(1, b, 1, 1)
        }
    }

    BackgroundItem {
        id: corner
        objectName: "mute." + tile.device.id
        visible: tile.cornered
        enabled: Logic.can(app.screens.HM, S.HM.mute)
        anchors.right: parent.right
        anchors.top: parent.top
        width: Theme.itemSizeSmall
        height: width
        Accessible.role: Accessible.CheckBox
        Accessible.checkable: true
        Accessible.checked: tile.muted
        Accessible.name: T.t(tile.muted ? "device_unmute" : "device_mute")
        Accessible.description: Devices.name(tile.device)

        Rectangle {
            anchors.centerIn: parent
            width: Theme.iconSizeSmall + Theme.paddingSmall
            height: width
            radius: Theme.paddingSmall / 2
            color: tile.muted ? Theme.errorColor : "transparent"
            border.width: 1
            border.color: tile.muted ? Theme.errorColor : Theme.secondaryColor
        }
        Canvas {
            id: speaker
            anchors.centerIn: parent
            width: Theme.iconSizeSmall * 0.75
            height: width
            property color tint: tile.muted ? Theme.highlightDimmerColor : corner.highlighted ? Theme.highlightColor : Theme.secondaryColor
            property bool off: tile.muted
            onTintChanged: requestPaint()
            onOffChanged: requestPaint()
            onPaint: {
                var c = getContext("2d")
                var u = width / 24
                c.reset()
                c.strokeStyle = tint
                c.lineWidth = 2 * u
                c.lineCap = "round"
                c.lineJoin = "round"
                c.beginPath()
                c.moveTo(4 * u, 9 * u); c.lineTo(8 * u, 9 * u); c.lineTo(13 * u, 5 * u)
                c.lineTo(13 * u, 19 * u); c.lineTo(8 * u, 15 * u); c.lineTo(4 * u, 15 * u)
                c.closePath()
                c.stroke()
                c.beginPath()
                if (off) {
                    c.moveTo(16 * u, 9 * u); c.lineTo(21 * u, 15 * u)
                    c.moveTo(21 * u, 9 * u); c.lineTo(16 * u, 15 * u)
                } else {
                    c.arc(16.5 * u, 12 * u, 4 * u, -Math.PI / 3, Math.PI / 3)
                }
                c.stroke()
            }
        }

        onClicked: app.mute(tile.device.id, !tile.muted)
        onPressAndHold: if (!tile.muted) pageStack.push(Qt.resolvedUrl("ChoicePage.qml"), {
            title: T.t("device_mute"), hint: T.t("device_mute_note"),
            choices: Devices.muteTimes().map(function(m) {
                return { name: "mute." + m.ms, text: m.title, pick: function() { app.mute(tile.device.id, true, m.ms) } }
            })
        })
    }
}
