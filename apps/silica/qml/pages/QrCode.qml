// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A QR code of the core's modules, rows of "1" (dark) and "0", black on white
// with its quiet zone of four modules. A screen reader says what.
Rectangle {
    id: code
    property var modules: []
    property string what

    readonly property int count: modules ? modules.length : 0
    readonly property int cell: count > 0 ? Math.floor(Math.min(parent.width - 2 * Theme.horizontalPageMargin, Theme.itemSizeHuge * 4) / (count + 8)) : 0

    visible: count > 0
    anchors.horizontalCenter: parent.horizontalCenter
    width: cell * (count + 8)
    height: width
    color: "white"
    Accessible.role: Accessible.Graphic
    Accessible.name: what

    Canvas {
        id: canvas
        anchors.fill: parent
        onPaint: {
            var ctx = getContext("2d")
            ctx.fillStyle = "white"
            ctx.fillRect(0, 0, width, height)
            ctx.fillStyle = "black"
            for (var row = 0; row < code.count; row++)
                for (var col = 0; col < code.count; col++)
                    if (code.modules[row].charAt(col) === "1")
                        ctx.fillRect((col + 4) * code.cell, (row + 4) * code.cell, code.cell, code.cell)
        }
        Connections {
            target: code
            onModulesChanged: canvas.requestPaint()
            onCellChanged: canvas.requestPaint()
        }
    }
}
