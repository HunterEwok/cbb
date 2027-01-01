// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T
import "why.js" as Why

// The screen WH (docs/scenario.md): why this phone does not sync, the reason
// that stops the most first, and the button that helps.
Column {
    id: section
    property var screen: app.screens.WH || { name: S.WH.screen }
    readonly property var reasons: (screen.why || {}).reasons || []
    // Everything syncs again, and the person pressed a button for it.
    readonly property bool over: screen.why !== undefined && screen.why.over === true

    width: parent ? parent.width : 0
    spacing: Theme.paddingLarge
    onVisibleChanged: came()
    Component.onCompleted: came()
    Component.onDestruction: app.screens.went(S.WH.screen, section)

    function came() {
        if (visible)
            app.screens.came({ screen: S.WH.screen }, section)
        else
            app.screens.went(S.WH.screen, section)
    }
    function press(name) {
        if (name === S.WH.server)
            app.flows.openServer()
        else if (name === S.WH.restore)
            app.flows.openMove()
        else if (name === S.WH.leave)
            app.flows.askToLeave()
        else
            app.screens.press(name, S.WH.screen, {})
    }
    function label(button) {
        return T.t(button === S.WH.on ? "away_turn_on" : button === S.WH.internetOn ? "turn_internet" : button === S.WH.server ? "kind_server"
                 : button === S.WH.trust ? "trust_network" : button === S.WH.restore ? "restore_group_2" : "settings_leave")
    }

    EngineAway { screen: section.screen }
    Waiting {
        text: section.screen.why === undefined && Logic.waits(section.screen) !== "ENGINE" ? Logic.waitText("MOMENT") : ""
    }
    Para {
        objectName: "WH.ok"
        visible: section.screen.why !== undefined && section.reasons.length === 0
        text: T.t("why_ok")
    }
    Repeater {
        model: section.reasons
        Column {
            id: row
            readonly property var why: modelData.why || {}
            readonly property string button: modelData.button || ""
            objectName: "why-" + why.code
            width: section.width
            spacing: Theme.paddingSmall

            SectionHeader {
                visible: index === 1
                text: T.t("why_also")
            }
            Para {
                kind: row.why.level === "STOP" ? "error" : ""
                font.pixelSize: index === 0 ? Theme.fontSizeLarge : Theme.fontSizeMedium
                text: Why.title(row.why, app.listed(Why.about(row.why)))
            }
            Para {
                kind: "hint"
                // The main device brings its group back instead of leaving it.
                text: row.button === S.WH.restore ? T.t("restore_group_device") : Why.action(row.why)
            }
            Para {
                kind: "hint"
                visible: app.errorDetails
                font.family: "monospace"
                text: [row.why.code, row.why.detail].filter(function(s) { return !!s }).join(": ")
            }
            LogicButton {
                // The store updates the app.
                visible: name !== "" && name !== S.WH.update
                screen: section.screen
                name: row.button
                danger: name === S.WH.leave
                text: section.label(name)
                onClicked: section.press(name)
            }
        }
    }
    Problem { screen: section.screen }
}
