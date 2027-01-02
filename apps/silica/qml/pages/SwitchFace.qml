// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// One of Home's two switches (docs/apps.md, Home), which its name of
// docs/scenario.md is also the name of for the tests: the globe for sync over
// the internet, the power symbol for CBB on this phone. Off, its symbol is
// struck through.
BackgroundItem {
    id: face
    property string glyph: "power"
    property bool on: false
    property string title

    width: Theme.itemSizeSmall
    height: Theme.itemSizeSmall
    Accessible.role: Accessible.CheckBox
    Accessible.checkable: true
    Accessible.checked: on
    Accessible.name: title

    Rectangle {
        anchors.centerIn: parent
        width: parent.width - Theme.paddingSmall
        height: width
        radius: width / 2
        color: Theme.rgba(Theme.highlightBackgroundColor, Theme.highlightBackgroundOpacity)
        opacity: face.enabled ? 1 : 0.4
    }
    Canvas {
        anchors.centerIn: parent
        width: Theme.iconSizeSmall
        height: width
        opacity: face.enabled ? 1 : 0.4
        property color tint: face.highlighted ? Theme.highlightColor : Theme.primaryColor
        property string what: face.glyph + face.on
        onTintChanged: requestPaint()
        onWhatChanged: requestPaint()
        onPaint: {
            var c = getContext("2d")
            c.reset()
            c.scale(width / 24, width / 24)
            c.strokeStyle = tint
            c.lineWidth = 2
            c.lineCap = "round"
            function line(x1, y1, x2, y2) {
                c.beginPath()
                c.moveTo(x1, y1)
                c.lineTo(x2, y2)
                c.stroke()
            }
            c.beginPath()
            if (face.glyph === "power") {
                // A circle of 8 around (12, 12.3), open at the top.
                var gap = Math.asin(5.6 / 8)
                c.arc(12, 12.3, 8, -Math.PI / 2 + gap, 1.5 * Math.PI - gap)
                c.stroke()
                line(12, 3, 12, 12)
            } else {
                c.arc(12, 12, 9, 0, 2 * Math.PI)
                c.stroke()
                c.beginPath()
                c.ellipse(8, 3, 8, 18)
                c.stroke()
                line(3, 12, 21, 12)
            }
            if (!face.on)
                line(4, 4, 20, 20)
        }
    }
}
