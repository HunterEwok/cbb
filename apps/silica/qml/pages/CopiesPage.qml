// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The screen GC (docs/scenario.md), on the main device: which other devices
// keep a copy of the group, from which the recovery key brings it back.
Page {
    id: page
    property var screen: app.screens.GC || { name: S.GC.screen }
    readonly property var copies: screen.copies || {}

    Component.onCompleted: app.screens.came({ screen: S.GC.screen }, page)
    Component.onDestruction: app.screens.went(S.GC.screen, page)

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            PageHeader { title: T.t("copy_group") }
            EngineAway { screen: page.screen }
            Para {
                kind: "hint"
                visible: page.screen.copies !== undefined && (page.copies.devices || []).length === 0
                text: T.t("other_computer_phone")
            }
            Repeater {
                model: page.copies.devices || []
                // The switch shows what the group says, which follows a press.
                TextSwitch {
                    objectName: modelData.keeps ? S.GC.drop : S.GC.keep
                    text: modelData.device.name || modelData.device.id
                    description: T.t(modelData.state === "PRESENT" ? "present_copy" : modelData.state === "OLD" ? "old_copy"
                                   : modelData.keeps ? "no_copy_yet" : "keeps_copy")
                    automaticCheck: false
                    checked: modelData.keeps === true
                    enabled: modelData.can === true && Logic.can(page.screen, objectName)
                    onClicked: app.screens.press(objectName, S.GC.screen, { device: { device: modelData.device.id } })
                }
            }
            Para {
                kind: "hint"
                text: T.t("if_device_lost")
            }
            Para {
                objectName: "GC.recovery"
                kind: "error"
                visible: page.screen.copies !== undefined && !page.copies.recovery
                text: T.t("group_recovery_key")
            }
            Para {
                objectName: "GC.alone"
                kind: "error"
                visible: page.copies.recovery === true && page.copies.alone === true
                text: T.t("other_device_present")
            }
            Problem { screen: page.screen }
        }
        VerticalScrollDecorator {}
    }
}
