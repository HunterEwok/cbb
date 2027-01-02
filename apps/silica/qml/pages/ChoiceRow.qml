// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A name with the value chosen now, and the others in a menu: values, of which
// current is one even when it is none of choices, and shown, the words of each.
ComboBox {
    id: row
    property var choices: []
    property double current: 0
    property var shown: function(value) { return String(value) }
    signal chosen(double value)

    readonly property var values: choices.indexOf(current) >= 0 ? choices
        : choices.concat([current]).sort(function(a, b) { return a - b })

    width: parent ? parent.width : 0
    // Its menu sets the index by itself: what the state says comes back with
    // each change of it, and when a choice was not taken.
    onValuesChanged: soon.restart()
    onCurrentChanged: soon.restart()
    onCurrentIndexChanged: if (currentIndex !== values.indexOf(current)) late.restart()
    Component.onCompleted: currentIndex = values.indexOf(current)
    Timer {
        id: soon
        interval: 1
        onTriggered: row.currentIndex = row.values.indexOf(row.current)
    }
    Timer {
        id: late
        interval: 2000
        onTriggered: row.currentIndex = row.values.indexOf(row.current)
    }
    menu: ContextMenu {
        Repeater {
            model: row.values
            MenuItem {
                text: row.shown(modelData)
                onClicked: if (modelData !== row.current) row.chosen(modelData)
            }
        }
    }
}
