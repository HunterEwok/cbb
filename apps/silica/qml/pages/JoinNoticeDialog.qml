// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// What a phone that joins a group allows, before the first way in: from a
// button of Start, or from a link that the system opened (screen is empty).
AskDialog {
    property string screen

    objectName: "notice.go"
    title: T.t("join_notice_title")
    body: T.t("join_notice")
    yes: T.t("join_notice_go")
    onAccepted: {
        if (hide.checked)
            app.closeTip("join_notice")
        if (screen === "")
            app.flows.joinLinked()
        else
            app.flows.join(screen)
    }

    TextSwitch {
        id: hide
        objectName: "notice.hide"
        text: T.t("dont_show_again")
    }
}
