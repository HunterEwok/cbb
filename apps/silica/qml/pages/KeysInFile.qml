// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import "text.js" as T

// May the keys of the group lie in a file? CR and MV ask it.
Column {
    id: column
    property var screen
    property string name

    width: parent ? parent.width : 0
    spacing: parent ? parent.spacing : 0

    Para { text: T.t("keep_groups_keys") }
    Para {
        kind: "hint"
        text: T.t("device_hardware_keeps")
    }
    LogicButton {
        screen: column.screen
        name: column.name
        text: T.t("join_notice_go")
        onClicked: app.screens.press(name, column.screen.name, {})
    }
}
