// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "screens.js" as S
import "text.js" as T

// Start (docs/apps.md, Start): the name, then make a group, join one, or bring
// one back on this phone; the settings with the language are in the pull-down
// menu, as in every Silica app.
Column {
    id: start

    spacing: Theme.paddingLarge

    // What a phone that joins allows, before the first way in.
    function join(screen) {
        if (app.tipClosed("join_notice"))
            app.flows.join(screen)
        else
            pageStack.push(Qt.resolvedUrl("JoinNoticeDialog.qml"), { screen: screen })
    }

    Item { width: 1; height: Theme.itemSizeLarge }
    Para {
        middle: true
        font { pixelSize: Theme.fontSizeHuge; bold: true }
        text: T.t("app_name")
    }
    Para {
        middle: true
        text: T.t("full_name")
    }
    Para {
        kind: "hint"
        middle: true
        text: T.t("tagline")
    }
    // Why the phone is here again.
    Para {
        objectName: "over"
        middle: true
        text: app.member.over === "removed" ? T.t("start_removed") : app.member.over === "group_closed" ? T.t("start_group_closed") : ""
    }
    FilesCards {}
    WideButton {
        objectName: "create"
        enabled: app.ready && app.keyLevel !== "file" && !app.flows.busy && !app.flows.creates
        text: T.t("start_new_group")
        onClicked: app.flows.createGroup()
    }
    // Keys in a file own no group (docs/bus-owner.md, "On a phone").
    Para {
        objectName: "file"
        kind: "hint"
        text: app.ready && app.keyLevel === "file" ? T.t("key_file_no_group") : ""
    }
    WideButton {
        objectName: "join"
        enabled: app.ready
        text: T.t("start_join")
        onClicked: start.join(S.JN.screen)
    }
    WideButton {
        objectName: "invitation"
        enabled: app.ready
        text: T.t("start_invitation")
        onClicked: start.join(S.JI.screen)
    }
    // The group comes back on this phone without joining it first (ST9).
    WideButton {
        objectName: "restore"
        enabled: app.ready && app.keyLevel !== "file" && !app.flows.busy
        text: T.t("restore_group")
        onClicked: app.flows.openMove()
    }
    Note {}
    Para {
        kind: "error"
        text: app.member.error
    }
}
