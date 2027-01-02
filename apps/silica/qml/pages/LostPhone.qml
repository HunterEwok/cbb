// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// "Lost a phone?" on the main device: only the recovery key moves the group to
// another one. Closed once, it stays closed.
Column {
    id: lost
    property bool closed: app.tipClosed("tip_lost_phone")

    visible: !closed && app.member.root
    width: parent ? parent.width : 0

    Para { text: T.t("lost_phone") }
    Para {
        kind: "hint"
        text: T.t("lost_phone_note")
    }
    // The guide on cbb.tools, in the app's language (NT7).
    ActionRow {
        objectName: "lost.guide"
        text: T.t("if_device_lost_stolen")
        onClicked: Qt.openUrlExternally(T.site("docs/guide/lost-device.html"))
    }
    ActionRow {
        objectName: "lost.close"
        text: T.t("close")
        onClicked: {
            app.closeTip("tip_lost_phone")
            lost.closed = true
        }
    }
}
