// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Page {
    id: dialog
    property bool canAccept: true
    property var acceptDestination
    property int result: 0
    signal accepted()
    signal rejected()
    signal acceptBlocked()
    signal opened()
    signal done()

    function accept() {
        if (!canAccept) {
            acceptBlocked()
            return
        }
        if (pageContainer.busy)
            return
        result = 1
        pageContainer.leave(dialog)
        accepted()
        done()
    }
    function reject() {
        if (pageContainer.busy)
            return
        pageContainer.pop()
    }
}
