// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "../pages/devices.js" as Devices
import "../pages/logic.js" as Logic
import "../pages/screens.js" as S
import "../pages/text.js" as T

// The app's cover, Aurora's widget: whether CBB is on, how many devices are
// online, the last copy and the group's latest event; its action is CBB's own
// switch (docs/apps.md, the one-tap control).
CoverBackground {
    id: cover
    readonly property var screen: app.screens.HM || {}
    readonly property var home: screen.home || {}
    readonly property bool on: home.on !== false

    Column {
        anchors {
            left: parent.left; right: parent.right; top: parent.top
            margins: Theme.paddingLarge
        }
        spacing: Theme.paddingSmall

        Label {
            textFormat: Text.PlainText
            text: T.t("app_name")
            font.pixelSize: Theme.fontSizeLarge
            color: Theme.highlightColor
        }
        Label {
            objectName: "cover.state"
            textFormat: Text.PlainText
            width: parent.width
            wrapMode: Text.Wrap
            font.pixelSize: Theme.fontSizeSmall
            text: !app.flows.home ? T.t("widget_no_group")
                : !cover.on ? T.t("sync_off_2")
                : app.member.muted ? T.t("muted")
                : T.t("online_count", app.member.devices.filter(Devices.online).length, app.member.devices.length)
        }
        Label {
            textFormat: Text.PlainText
            visible: app.flows.home && text !== ""
            width: parent.width
            maximumLineCount: 3
            wrapMode: Text.Wrap
            elide: Text.ElideRight
            font.pixelSize: Theme.fontSizeExtraSmall
            color: Theme.secondaryColor
            text: app.member.last
        }
        Label {
            textFormat: Text.PlainText
            visible: app.events.recent.length > 0
            width: parent.width
            maximumLineCount: 2
            wrapMode: Text.Wrap
            elide: Text.ElideRight
            font.pixelSize: Theme.fontSizeExtraSmall
            color: Theme.secondaryHighlightColor
            text: app.events.recent.length > 0 ? app.events.recent[0] : ""
        }
    }

    CoverActionList {
        enabled: app.flows.home
        CoverAction {
            objectName: "cover.switch"
            iconSource: cover.on ? "image://theme/icon-cover-pause" : "image://theme/icon-cover-play"
            onTriggered: {
                var name = Logic.has(cover.screen, S.HM.on) ? S.HM.on : S.HM.off
                if (Logic.can(cover.screen, name))
                    app.screens.press(name, S.HM.screen, {})
            }
        }
    }
}
