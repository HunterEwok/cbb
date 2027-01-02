// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "notices.js" as Words
import "screens.js" as S
import "text.js" as T

// The notices of the screen NT (docs/scenario.md), over the devices on Home:
// each in a sentence, with what it leads to.
Column {
    id: notices
    property var screen: app.screens.NT || { name: S.NT.screen }

    // Opens the page of a device.
    signal device(string id)

    width: parent ? parent.width : 0
    spacing: Theme.paddingMedium

    function title(name, n) {
        switch (name) {
        case S.NT.notMe: return T.t("root_changed_not_me")
        case S.NT.answer: return T.t("answer")
        case S.NT.erase: return T.t("erase_yubikey")
        case S.NT.gone: return T.t((n.args || {}).yubikey !== undefined ? "yubikey_gone" : "sheet_destroyed")
        case S.NT.move: return T.t("move_group")
        case S.NT.close: return T.t("close")
        default: return T.t("open_device")
        }
    }
    function press(name, n) {
        var args = n.args || {}
        switch (name) {
        case S.NT.close: app.screens.press(name, S.NT.screen, { notice: { id: n.id } }); break
        case S.NT.answer: app.flows.join(S.AD.screen, "", args.request || ""); break
        case S.NT.move: app.flows.openMove(); break
        case S.NT.notMe: pageStack.push(notMe); break
        case S.NT.erase: pageStack.push(erase, { of: n }); break
        case S.NT.gone: pageStack.push(gone, { of: n }); break
        default: notices.device(args.device || "")
        }
    }

    Component {
        id: notMe
        AskDialog {
            objectName: S.NT.notMe + ".yes"
            title: T.t("root_changed_not_me_title")
            body: T.t("root_changed_not_me_body")
            yes: T.t("settings_leave")
            onAccepted: app.flows.leaveAtOnce()
        }
    }
    Component {
        id: erase
        AskDialog {
            property var of: ({})
            objectName: S.NT.erase + ".yes"
            title: T.t("erase_recovery_key")
            body: T.t("recovery_key_you_used_goes", (of.args || {}).yubikey || "")
            yes: T.t("erase")
            able: pin.fits
            onAccepted: {
                var text = pin.text
                pin.text = ""
                app.screens.press(S.NT.erase, S.NT.screen, { notice: { id: of.id, card: { pin: text } } })
            }
            PinField {
                id: pin
                objectName: "NT.pin"
                focus: true
            }
        }
    }
    Component {
        id: gone
        AskDialog {
            property var of: ({})
            objectName: S.NT.gone + ".yes"
            title: T.t("recovery_key_you_used_gone")
            body: T.t("cbb_asks_about")
            yes: notices.title(S.NT.gone, of)
            onAccepted: app.screens.press(S.NT.gone, S.NT.screen, { notice: { id: of.id } })
        }
    }

    Repeater {
        model: (notices.screen.notices || {}).notices || []
        Column {
            id: row
            readonly property var notice: modelData.notice || {}
            width: notices.width

            Para {
                objectName: "notice"
                text: Words.text(modelData, app.refusedWords, app.member.deviceName)
            }
            Repeater {
                model: modelData.buttons || []
                ActionRow {
                    objectName: modelData
                    enabled: Logic.can(notices.screen, modelData)
                    text: notices.title(modelData, row.notice)
                    onClicked: notices.press(modelData, row.notice)
                }
            }
        }
    }
    Waits {
        screen: notices.screen
        visible: Logic.waits(screen) === "CARD"
    }
    Problem { screen: notices.screen }
}
