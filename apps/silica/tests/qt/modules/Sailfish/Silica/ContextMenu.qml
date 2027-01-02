// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    id: menu
    property bool active: false
    visible: false
    // Its items, as the Repeaters have them now.
    property var items: []
    function collect() {
        var all = []
        for (var i = 0; i < children.length; i++)
            if (children[i].menuItem === true)
                all.push(children[i])
        items = all
    }
    onChildrenChanged: collect()
    Component.onCompleted: collect()
}
