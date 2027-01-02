// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// What this phone may do to the device of the screen DC (docs/scenario.md):
// its mute, the row of icons, the actions a line each with the dangerous ones
// last and red, what waits and what came of the last one. What the device is,
// the card shows around it.
Column {
    id: card
    property var screen: ({})
    readonly property var at: screen.device || {}
    readonly property var standing: (at.device || {}).standing || {}
    readonly property string name: (at.device || {}).displayName || (at.device || {}).name || ""
    // Opens PS, and the choice of files (DC8).
    signal paste()
    signal files()

    width: parent ? parent.width : 0
    spacing: Theme.paddingLarge

    function press(button, given) {
        app.say("")
        app.screens.press(button, S.DC.screen, given || {})
    }

    // Why some buttons cannot be pressed now; what waits says so itself.
    function why() {
        var said = []
        var grey = (at.grey || []).map(function(g) { return g.why })
        if (grey.indexOf("offline") >= 0)
            said.push(T.t("offline_some_needs"))
        if (grey.indexOf("file_key") >= 0)
            said.push(T.t("cannot_admin_keys"))
        return said.join(" ")
    }

    // The question before a button does it: its dialog and what it says.
    function asked(name, title, body, yes, given) {
        return { page: question, given: { objectName: name, title: title, body: body, yes: yes, press: given } }
    }
    function ask(name, title, body, yes, given) {
        var q = asked(name, title, body, yes, given)
        pageStack.push(q.page, q.given)
    }

    function mutes() {
        pageStack.push(Qt.resolvedUrl("ChoicePage.qml"), {
            title: T.t("device_mute"), hint: T.t("device_mute_note"),
            choices: Devices.muteTimes().map(function(m) {
                return { name: "DC10." + m.ms, text: m.title, pick: function() { card.press(S.DC.mute, { forMs: m.ms }) } }
            })
        })
    }
    function actions() {
        var all = (at.actions || []).map(function(a) {
            var title = Devices.action(a.id)
            return a.twice
                ? { name: "DC5." + a.id, text: title,
                    next: card.asked("DC5.yes", T.t("action_confirm_title", title, card.name), T.t("action_confirm_body"), title, [S.DC.action, { action: a.id }]) }
                : { name: "DC5." + a.id, text: title, pick: function() { card.press(S.DC.action, { action: a.id }) } }
        })
        if (Logic.has(screen, S.DC.actionsOff))
            all.push({ name: S.DC.actionsOff, text: T.t("actions_off"), danger: true, able: Logic.can(screen, S.DC.actionsOff),
                       next: card.asked("DC5.off.yes", T.t("actions_off_title", card.name), T.t("actions_off_body"), T.t("actions_off"), [S.DC.actionsOff]) })
        pageStack.push(Qt.resolvedUrl("ChoicePage.qml"), { title: T.t("quick_actions_2"), hint: T.t("computer_runs_only"), choices: all })
    }

    Component {
        id: question
        AskDialog {
            // The button, and what goes with it.
            property var press
            onAccepted: card.press(press[0], press[1])
        }
    }
    Component {
        id: renames
        AskDialog {
            objectName: "DC9.yes"
            title: T.t("rename_title", card.name)
            body: T.t("rename_body")
            yes: T.t("device_rename")
            able: field.text.trim() !== ""
            onAccepted: card.press(S.DC.rename, { name: field.text })

            TextField {
                id: field
                objectName: "DC.name"
                width: parent.width
                focus: true
                label: T.t("device_name")
                placeholderText: label
                maximumLength: 64
                Component.onCompleted: text = card.name
            }
        }
    }

    EngineAway { screen: card.screen }

    // A muted device: until when, and the way back.
    Para {
        objectName: "DC.muted"
        kind: "error"
        readonly property string until: Devices.until(card.standing.mutedUntilMs)
        visible: card.standing.muted === true || Logic.has(card.screen, S.DC.unmute)
        text: until !== "" ? T.t("muted_until", until) : T.t("muted")
    }
    LogicButton {
        visible: Logic.has(card.screen, name)
        screen: card.screen
        name: S.DC.unmute
        text: T.t("device_unmute")
        onClicked: card.press(name)
    }

    // Whom the action waits for, and Cancel where it has a way back.
    Waiting {
        objectName: "DC.wait"
        text: !card.at.waits ? "" : card.at.waits.stage === "CANCELLING" ? T.t("cancelling") : T.t("waiting_confirm", card.name)
    }
    LogicButton {
        visible: Logic.has(card.screen, name)
        screen: card.screen
        name: S.DC.cancel
        text: T.t("cancel")
        onClicked: card.press(name)
    }

    Problem {
        id: problem
        screen: card.screen
    }
    Para {
        objectName: "DC.done"
        visible: !problem.visible && text !== ""
        text: card.at.done === S.DC.paste ? T.t("pasted") : card.at.done === S.DC.action ? T.t("action_done")
            : card.at.done === S.DC.actionsOff ? T.t("actions_off_done") : ""
    }

    Row {
        id: faces
        x: Theme.horizontalPageMargin - Theme.paddingSmall
        width: parent.width - 2 * x
        readonly property var all: [
            { name: S.DC.paste, icon: "image://theme/icon-m-clipboard", text: "paste", press: function() { card.paste() } },
            { name: S.DC.sendFiles, icon: "image://theme/icon-m-attach", text: "send_files", press: function() { card.files() } },
            { name: S.DC.mute, icon: "image://theme/icon-m-speaker-mute", text: "device_mute", press: function() { card.mutes() } },
            { name: S.DC.action, icon: "image://theme/icon-m-toy", text: "quick_actions_2", press: function() { card.actions() } }
        ].filter(function(f) { return Logic.has(card.screen, f.name) })

        Repeater {
            model: faces.all
            IconFace {
                width: faces.width / faces.all.length
                screen: card.screen
                name: modelData.name
                icon: modelData.icon
                text: T.t(modelData.text)
                // A model hands on no functions: the list itself does.
                onClicked: faces.all[index].press()
            }
        }
    }

    Column {
        id: rows
        width: parent.width
        readonly property var all: [
            { name: S.DC.rename, text: "device_rename", press: function() { pageStack.push(renames) } },
            { name: S.DC.makeAdmin, text: "device_make_admin", press: function() {
                card.ask("DC6.yes", T.t("make_admin_title", card.name), T.t("device_make_admin_phone_confirm"), T.t("device_make_admin"), [S.DC.makeAdmin]) } },
            { name: S.DC.askAgain, text: "ask_me_again", press: function() {
                card.ask("DC22.yes", T.t("ask_again_about", card.name), T.t("you_then_confirm"), T.t("ask_again"), [S.DC.askAgain]) } },
            { name: S.DC.takeAdmin, text: "device_take_admin", danger: true, press: function() {
                card.ask("DC7.yes", T.t("take_admin_title", card.name), T.t("device_take_admin_confirm"), T.t("device_take_admin"), [S.DC.takeAdmin]) } },
            { name: S.DC.remove, text: "device_remove", danger: true, press: function() {
                card.ask("DC12.yes", T.t("remove_title", card.name), T.t("will_no_longer_sync"), T.t("device_remove"), [S.DC.remove]) } }
        ]

        Repeater {
            model: rows.all
            ActionRow {
                objectName: modelData.name
                visible: Logic.has(card.screen, modelData.name)
                enabled: Logic.can(card.screen, modelData.name)
                danger: modelData.danger === true
                text: T.t(modelData.text)
                onClicked: rows.all[index].press()
            }
        }
    }

    Para {
        objectName: "DC.why"
        kind: "hint"
        text: card.why()
    }
    Para {
        kind: "hint"
        visible: card.screen.device !== undefined && !card.at.manages && !(card.at.device || {}).self
        text: T.t("device_admin_group")
    }
}
