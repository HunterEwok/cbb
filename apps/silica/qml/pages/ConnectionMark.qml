// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// How the exchange stands, as one symbol on a circle: green signal bars, a
// yellow house while only the local network is on, Wi-Fi in a red prohibition
// sign while CBB is off, Wi-Fi with a red "!" while something is wrong. The
// colours are the same in every ambience, and in the other phones' apps.
Rectangle {
    id: sign
    property string mark
    // The mark in words.
    readonly property string title: T.t(mark === "LOCAL" ? "local_network_only" : mark === "OFF" ? "cbb_off" : mark === "TROUBLE" ? "connection_problem" : "lab_connected")
    readonly property bool signs: mark === "OFF" || mark === "TROUBLE"

    objectName: "mark-" + mark
    width: Theme.iconSizeSmallPlus
    height: width
    radius: width / 2
    color: mark === "LOCAL" ? "#FFF1C7" : signs ? "#FDE3E1" : "#DDF3E6"
    Accessible.role: Accessible.Graphic
    Accessible.name: title
    onMarkChanged: canvas.requestPaint()

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            var c = getContext("2d")
            // The signs draw in a box of 37, which the prohibition sign fills;
            // the bars and the house in a box of 24 inside it.
            var box = sign.signs ? 37 : 40.8
            c.reset()
            c.scale(width / box, width / box)
            c.translate(box / 2 - 12, box / 2 - 12)
            c.lineCap = "round"
            c.lineJoin = "round"
            function line(colour, thick, points) {
                c.strokeStyle = colour
                c.lineWidth = thick
                c.beginPath()
                c.moveTo(points[0][0], points[0][1])
                for (var i = 1; i < points.length; i++)
                    c.lineTo(points[i][0], points[i][1])
                c.stroke()
            }
            function dot(colour, radius, x, y) {
                c.fillStyle = colour
                c.beginPath()
                c.arc(x, y, radius, 0, 2 * Math.PI)
                c.fill()
            }
            function wifi() {
                c.strokeStyle = "#2B2F36"
                c.lineWidth = 2.2
                var arcs = [[3, 10, 13], [6.5, 13.5, 8], [9.5, 16.8, 3.5]]
                for (var i = 0; i < arcs.length; i++) {
                    // The arc of a radius over the middle, from x to its mirror
                    // at 24 - x, both ends at y.
                    var half = Math.asin((12 - arcs[i][0]) / arcs[i][2])
                    var y = arcs[i][1] + Math.sqrt(arcs[i][2] * arcs[i][2] - (12 - arcs[i][0]) * (12 - arcs[i][0]))
                    c.beginPath()
                    c.arc(12, y, arcs[i][2], -Math.PI / 2 - half, -Math.PI / 2 + half)
                    c.stroke()
                }
                dot("#2B2F36", 1.3, 12, 19.8)
            }
            var red = "#D92D20", yellow = "#7A5200"
            if (sign.mark === "LOCAL") {
                line(yellow, 2.2, [[3, 11], [12, 4], [21, 11]])
                line(yellow, 2.2, [[5, 10], [5, 20], [19, 20], [19, 10]])
            } else if (sign.mark === "OFF") {
                wifi()
                c.strokeStyle = red
                c.lineWidth = 2.6
                c.beginPath()
                c.arc(12, 12, 16.6, 0, 2 * Math.PI)
                c.stroke()
                line(red, 2.6, [[0.3, 23.7], [23.7, 0.3]])
            } else if (sign.mark === "TROUBLE") {
                wifi()
                dot(red, 6, 12, 5)
                line("#FFFFFF", 2, [[12, 1.9], [12, 5.8]])
                dot("#FFFFFF", 1.05, 12, 8.2)
            } else {
                var bars = [[4, 17], [9, 13], [14, 9], [19, 5]]
                for (var b = 0; b < bars.length; b++)
                    line("#0B6B3A", 2.2, [[bars[b][0], 20], [bars[b][0], bars[b][1]]])
            }
        }
    }
}
