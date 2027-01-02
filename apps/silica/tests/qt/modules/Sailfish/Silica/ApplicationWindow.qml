// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    id: window
    property var initialPage
    property var cover
    property int allowedOrientations: 15
    property int defaultAllowedOrientations: 15
    readonly property alias pageStack: stack
    property Item coverItem
    property int activations: 0
    width: 540
    height: 960
    function activate() {
        activations++
    }
    PageStack {
        id: stack
        anchors.fill: parent
    }
    Component.onCompleted: {
        stack.push(initialPage)
        stack.completeAnimation()
        if (cover)
            coverItem = cover.createObject(null)
    }
}
