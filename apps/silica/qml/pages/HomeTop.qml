// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// What the screen HM (docs/scenario.md) says at the top of Home: the mark of
// the connection, how many devices are online or that CBB is off here, and the
// two switches.
Column {
    id: top
    property var screen: app.screens.HM || { name: S.HM.screen }
    readonly property var home: screen.home || {}

    width: parent ? parent.width : 0
    spacing: Theme.paddingSmall

    function press(name) {
        app.say("")
        app.screens.press(name, S.HM.screen, {})
    }
    function said() {
        if (home.on !== false && screen.home) {
            var all = app.member.devices
            return T.t("online_count", all.filter(Devices.online).length, all.length)
        }
        var until = Devices.until(home.offUntilMs)
        return !screen.home ? "" : until === "" ? T.t("sync_off_2") : T.t("sync_off_until_2", until)
    }

    Item {
        visible: top.screen.home !== undefined
        x: Theme.horizontalPageMargin
        width: parent.width - 2 * x
        height: power.height

        ConnectionMark {
            id: mark
            anchors.verticalCenter: parent.verticalCenter
            mark: top.home.mark || ""
        }
        Label {
            objectName: "HM.said"
            textFormat: Text.PlainText
            anchors { left: mark.right; right: globe.left; margins: Theme.paddingMedium; verticalCenter: parent.verticalCenter }
            wrapMode: Text.Wrap
            color: Theme.secondaryHighlightColor
            text: top.said()
        }
        SwitchFace {
            id: globe
            objectName: top.home.internet ? S.HM.internetOff : S.HM.internetOn
            anchors.right: power.left
            glyph: "globe"
            title: T.t("main_switch_away")
            on: top.home.internet === true
            enabled: Logic.can(top.screen, objectName)
            onClicked: top.press(objectName)
        }
        SwitchFace {
            id: power
            objectName: Logic.has(top.screen, S.HM.on) ? S.HM.on : S.HM.off
            anchors.right: parent.right
            title: T.t("app_name")
            on: top.home.on === true
            enabled: Logic.can(top.screen, objectName)
            onClicked: top.press(objectName)
        }
    }
    Problem { screen: top.screen }
}
