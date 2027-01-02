// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The screen MV (docs/scenario.md): the group moves to this phone, or comes
// back on it, with its recovery key. The new recovery key has a page of its
// own (RecoveryPage.qml).
OverPage {
    id: page
    property var screen: app.screens.MV || { name: S.MV.screen }
    readonly property var move: screen.move || {}
    readonly property string step: move.step || ""
    // The person adds the key of an earlier move, until one more was given or
    // another step came.
    property bool addsEarlier: false
    readonly property string stand: step + ":" + (move.again ? "again" : "")
    onStandChanged: addsEarlier = false

    function press(button, given) {
        app.screens.press(button, S.MV.screen, given || {})
    }

    // The device that had the copy, and when the main device made it.
    function copyOf() {
        var of = []
        if (move.from)
            of.push(move.from)
        if (move.madeMs > 0)
            of.push(T.dayAndTime(move.madeMs))
        return of.join(", ")
    }

    title: T.t(move.restores ? "restore_group" : "change_root")
    stays: !cancel.enabled

    Problem { screen: page.screen }
    Waits { screen: page.screen }

    KeysInFile {
        visible: page.step === "KEYS_IN_FILE"
        screen: page.screen
        name: S.MV.keysInFile
    }

    RecoveryKeyForm {
        visible: page.step === "KEY"
        page: page
        screen: page.screen
        sheet: S.MV.keySheet
        card: S.MV.keyCard
        onGiven: page.press(button, what)
    }

    // The key of an earlier move.
    Column {
        visible: page.step === "DEVICES" && page.addsEarlier && Logic.has(page.screen, S.MV.earlierSheet)
        width: parent.width
        spacing: parent.spacing

        Para { text: T.t("if_group_moved") }
        RecoveryKeyForm {
            page: page
            screen: page.screen
            sheet: S.MV.earlierSheet
            card: S.MV.earlierCard
            onGiven: page.press(button, what)
        }
        WideButton {
            objectName: "MV.back"
            text: T.t("back")
            onClicked: page.addsEarlier = false
        }
    }

    // Who stays. This phone is there without a choice.
    Column {
        visible: page.step === "DEVICES" && !(page.addsEarlier && Logic.has(page.screen, S.MV.earlierSheet))
        width: parent.width
        spacing: parent.spacing

        Para {
            objectName: "MV.older"
            visible: page.move.older === true
            text: T.t("group_changed_since")
        }
        Para {
            objectName: "MV.alone"
            visible: page.move.alone === true
            text: T.t("other_device_group")
        }
        Para {
            objectName: "MV.again"
            visible: page.move.again === true
            text: T.t("devices_lost_main")
        }
        SectionHeader { text: T.t("change_root_who_stays") }
        Repeater {
            model: page.move.devices || []
            TextSwitch {
                objectName: S.MV.device + "." + modelData.device.id
                text: modelData.device.name || modelData.device.id
                description: (modelData.main ? T.t("main_device_until") + "\n" : "")
                             + T.t(modelData.me ? "device" : modelData.stays ? "change_root_stays" : "change_root_out")
                automaticCheck: false
                checked: modelData.stays === true
                enabled: !modelData.me && Logic.can(page.screen, S.MV.device)
                onClicked: page.press(S.MV.device, { device: { device: modelData.device.id, stays: !checked } })
            }
        }
        Para {
            objectName: "MV.copy"
            kind: "hint"
            visible: page.copyOf() !== ""
            text: T.t("copy_group_2", page.copyOf())
        }
        Para {
            kind: "hint"
            text: T.t("unticked_device_removed")
        }
        LogicButton {
            visible: Logic.has(page.screen, name)
            screen: page.screen
            name: S.MV.moveAgain
            text: T.t("change_root_confirm")
            onClicked: page.press(name)
        }
        LogicButton {
            visible: Logic.has(page.screen, name)
            screen: page.screen
            name: S.MV.devicesNext
            text: T.t("join_notice_go")
            onClicked: page.press(name)
        }
        WideButton {
            objectName: "MV.earlier"
            visible: Logic.has(page.screen, S.MV.earlierSheet)
            enabled: Logic.can(page.screen, S.MV.earlierSheet)
            text: T.t("add_earlier_key")
            onClicked: page.addsEarlier = true
        }
    }

    LogicButton {
        visible: Logic.has(page.screen, name)
        screen: page.screen
        name: S.MV.retry
        text: T.t("try_again")
        onClicked: page.press(name)
    }
    LogicButton {
        id: cancel
        screen: page.screen
        name: S.MV.cancel
        text: T.t("cancel")
        onClicked: app.flows.leaveMove()
    }
}
