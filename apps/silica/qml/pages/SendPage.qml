// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The screen SF (docs/scenario.md): files that another app shared ask for
// their device. Going back would erase them unasked, so a button does it.
OverPage {
    id: page
    property var screen: app.screens.SF || { name: S.SF.screen }
    readonly property var send: screen.send || {}

    title: T.t("send_files")
    stays: true

    Problem { screen: page.screen }
    FilesSum { sum: page.send.sum || {} }
    Column {
        visible: page.send.step === "CHOOSE"
        width: parent.width

        SectionHeader { text: T.t("which_device_gets") }
        Repeater {
            model: page.send.devices || []
            BackgroundItem {
                id: row
                objectName: S.SF.device
                enabled: modelData.can === true && Logic.can(page.screen, S.SF.device)
                onClicked: app.screens.press(S.SF.device, S.SF.screen, { device: { device: modelData.device.id } })

                Label {
                    textFormat: Text.PlainText
                    anchors.verticalCenter: parent.verticalCenter
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * x - why.width
                    truncationMode: TruncationMode.Fade
                    text: modelData.device.name || ""
                    color: row.highlighted ? Theme.highlightColor : Theme.primaryColor
                    opacity: row.enabled ? 1 : 0.4
                }
                Label {
                    id: why
                    textFormat: Text.PlainText
                    anchors { verticalCenter: parent.verticalCenter; right: parent.right; rightMargin: Theme.horizontalPageMargin }
                    font.pixelSize: Theme.fontSizeSmall
                    color: Theme.secondaryColor
                    text: modelData.why === "offline" ? T.t("offline") : modelData.why === "waiting" ? T.t("busy_2") : ""
                }
            }
        }
        Para {
            kind: "hint"
            visible: (page.send.devices || []).length === 0
            text: T.t("device_group_takes")
        }
    }
    EngineAway { screen: page.screen }
    WideButton {
        objectName: "SF3"
        danger: true
        text: T.t("do_send")
        onClicked: app.files.leave()
    }
}
