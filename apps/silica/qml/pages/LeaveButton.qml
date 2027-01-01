// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// Closes the group, or leaves it, after the questions of LV.
WideButton {
    objectName: "LV.open"
    danger: true
    enabled: !app.flows.busy
    text: T.t(app.member.root ? "close_group" : "settings_leave")
    onClicked: app.flows.askToLeave()
}
