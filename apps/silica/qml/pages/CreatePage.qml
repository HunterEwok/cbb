// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import "screens.js" as S
import "text.js" as T

// The screen CR (docs/scenario.md) until the recovery key is there, which has
// a page of its own (RecoveryPage.qml).
OverPage {
    id: page
    property var screen: app.screens.CR || { name: S.CR.screen }
    readonly property string step: screen.create ? screen.create.step : ""

    title: T.t("start_new_group")
    stays: !cancel.enabled

    Problem { screen: page.screen }
    Waits { screen: page.screen }
    LogicButton {
        visible: page.step === "BEGIN"
        screen: page.screen
        name: S.CR.create
        text: T.t("start_new_group")
        onClicked: app.screens.press(name, S.CR.screen, {})
    }
    KeysInFile {
        visible: page.step === "KEYS_IN_FILE"
        screen: page.screen
        name: S.CR.keysInFile
    }
    LogicButton {
        id: cancel
        screen: page.screen
        name: S.CR.cancel
        text: T.t("cancel")
        onClicked: app.flows.leaveCreate()
    }
}
