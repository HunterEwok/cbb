// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// Takes its page off the stack once the page is the one in front and the stack
// takes a change.
Item {
    id: closer
    property var page
    property bool closing: false

    function close() {
        closing = true
        follow()
    }
    function follow() {
        if (!closing || pageStack.busy || pageStack.currentPage !== page)
            return
        closing = false
        pageStack.pop()
    }

    Connections {
        target: pageStack
        onBusyChanged: closer.follow()
        onCurrentPageChanged: closer.follow()
    }
}
