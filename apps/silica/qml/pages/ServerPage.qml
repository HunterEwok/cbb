// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The screen SV (docs/scenario.md): the server through which the group syncs
// over the internet, and on the main device its change, by the link that the
// server printed.
OverPage {
    id: page
    property var screen: app.screens.SV || { name: S.SV.screen }
    readonly property bool open: screen.server !== undefined
    readonly property var at: screen.server || {}
    readonly property var server: at.server || {}
    // The link that the system opened; another may come while the page is open.
    readonly property string link: app.flows.serverLink
    readonly property string project: "cbb.tools"

    title: T.t("kind_server")
    Component.onCompleted: came()
    onLinkChanged: came()
    Component.onDestruction: app.screens.went(S.SV.screen, page)

    function came() {
        app.screens.came({ screen: S.SV.screen, link: link }, page)
    }
    function press(button, given) {
        app.screens.press(button, S.SV.screen, given || {})
    }

    Waiting { text: page.open || Logic.waits(page.screen) !== "" || page.screen.said ? "" : Logic.waitText("MOMENT") }
    EngineAway { screen: page.screen }

    // The server of now, and how this phone stands with it.
    Column {
        visible: page.open
        width: parent.width
        spacing: parent.spacing

        Fact {
            name: T.t("kind_server")
            value: page.server.project || !page.server.endpoint ? page.project : page.server.endpoint
        }
        Fact {
            name: T.t("state")
            value: T.t(page.server.connected ? "lab_connected" : page.server.error ? "does_not_answer" : "connected_2")
            bad: !page.server.connected && !!page.server.error
        }
        Para {
            objectName: "SV.changed"
            visible: page.at.changed === true
            text: T.t("group_server_now")
        }
        Para {
            objectName: "SV.secret"
            kind: "hint"
            visible: page.server.secretPath === true
            text: T.t("link_server_secret")
        }
        Para {
            objectName: "SV.main"
            kind: "hint"
            visible: !page.at.main
            text: T.t("server_changed_groups")
        }
        Problem { screen: page.screen }
    }

    // What the change means, before the person says yes.
    Column {
        visible: page.at.next !== undefined
        width: parent.width
        spacing: parent.spacing

        SectionHeader { text: T.t("change_groups_server_2") }
        Fact {
            readonly property var next: page.at.next || {}
            name: T.t("new_server")
            value: next.project ? page.project : next.address || ""
        }
        Para { text: T.t("every_device_group") }
        Waiting {
            objectName: "SV.wait"
            readonly property string what: Logic.waits(page.screen)
            text: what === "SERVER" ? T.t("away_connecting") : what === "ENGINE" ? "" : Logic.waitText(what)
        }
        LogicButton {
            screen: page.screen
            name: S.SV.change
            text: T.t("change_server")
            onClicked: page.press(name)
        }
        LogicButton {
            screen: page.screen
            name: S.SV.stay
            text: T.t("cancel")
            onClicked: page.press(name)
        }
    }

    // The link of another server, and the way back to the project's.
    Column {
        visible: page.at.next === undefined && page.at.main === true
        width: parent.width
        spacing: parent.spacing

        SectionHeader { text: T.t("another_server") }
        Scanner {
            page: page
            able: Logic.can(page.screen, S.SV.link)
            onFound: page.press(S.SV.link, { code: code })
        }
        CodeArea {
            id: typed
            objectName: "SV.field"
            hint: T.t("servers_link")
        }
        LogicButton {
            screen: page.screen
            name: S.SV.link
            fits: typed.text.trim() !== ""
            text: T.t("join_notice_go")
            onClicked: {
                var text = typed.text
                typed.text = ""
                page.press(name, { code: text })
            }
        }
        LogicButton {
            visible: Logic.has(page.screen, name)
            screen: page.screen
            name: S.SV.project
            text: T.t("back_cbbtools")
            onClicked: page.press(name)
        }
        Para {
            kind: "hint"
            text: T.t("server_own_prints")
        }
    }
}
