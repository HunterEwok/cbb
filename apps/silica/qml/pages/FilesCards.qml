// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// What the screen FL says over the devices: the files that came for the
// person, those on their way, and those that did not go. Start shows them too:
// some may have come before the phone left its group.
Column {
    id: cards
    property var screen: app.screens.FL || { name: S.FL.screen }
    readonly property var at: screen.files || {}

    width: parent ? parent.width : 0
    spacing: Theme.paddingMedium

    Waiting { text: app.files.copying ? T.t("reading_files") : "" }
    Problem {
        screen: cards.screen
        visible: cards.at.opened === undefined && text !== ""
    }

    Repeater {
        model: cards.at.came || []
        BackgroundItem {
            objectName: S.FL.open
            width: cards.width
            height: words.height + 2 * Theme.paddingSmall
            enabled: Logic.can(cards.screen, S.FL.open)
            opacity: enabled ? 1 : 0.4
            onClicked: app.files.open(modelData.id)
            Column {
                id: words
                y: Theme.paddingSmall
                width: parent.width
                Para { text: T.t("files", (modelData.origin || {}).name || "") }
                FilesSum { sum: modelData.sum || {} }
            }
        }
    }
    Repeater {
        model: (cards.at.coming || []).map(function(m) { return { text: T.t("way", (m.device || {}).name || ""), done: m.done, total: m.total } })
               .concat((cards.at.going || []).filter(function(g) { return !g.problem })
                       .map(function(g) { return { text: T.t("way_2", (g.device || {}).name || ""), sum: g.sum, done: g.done, total: g.total } }))
        Column {
            objectName: "FL8"
            width: cards.width
            Para { text: modelData.text }
            FilesSum {
                visible: modelData.sum !== undefined
                sum: modelData.sum || {}
            }
            ProgressBar {
                width: parent.width
                // The first bytes are not there yet.
                indeterminate: !(modelData.total > 0)
                maximumValue: modelData.total > 0 ? modelData.total : 1
                value: Math.min(modelData.done || 0, maximumValue)
                label: indeterminate ? "" : T.t("of", T.size(value), T.size(maximumValue))
            }
        }
    }
    Repeater {
        model: (cards.at.going || []).filter(function(g) { return !!g.problem })
        Column {
            width: cards.width
            spacing: Theme.paddingSmall
            Para { text: T.t("sent_2", (modelData.device || {}).name || "") }
            FilesSum { sum: modelData.sum || {} }
            Para {
                objectName: "FL9.problem"
                kind: "error"
                text: app.errorWords(modelData.problem, (modelData.device || {}).name || "")
            }
            LogicButton {
                screen: cards.screen
                name: S.FL.sendAgain
                text: T.t("send_again")
                onClicked: app.screens.press(name, S.FL.screen, { going: modelData.number })
            }
            LogicButton {
                screen: cards.screen
                name: S.FL.drop
                danger: true
                text: T.t("do_send")
                onClicked: app.screens.press(name, S.FL.screen, { going: modelData.number })
            }
        }
    }
}
