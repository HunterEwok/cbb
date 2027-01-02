// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// A device (docs/scenario.md, DC): what it is, what may be done with it
// (DeviceActions.qml), and the rest of what the group knows of it. A page of
// its own on a phone (DevicePage.qml); on a big screen a pane beside the
// devices, with its own close.
SilicaFlickable {
    id: card
    property string deviceId
    property bool pane: false
    readonly property var device: known()
    function known() {
        var all = app.member.devices
        for (var i = 0; i < all.length; i++)
            if (all[i].id === deviceId)
                return all[i]
        return undefined
    }
    readonly property var d: device || { id: "" }
    // The screen of this device, and not of the one that the pane showed
    // before.
    readonly property var screen: {
        var s = app.screens.DC
        return s && s.device && s.device.device && s.device.device.id === deviceId ? s : undefined
    }

    // Back to the devices: the person closed the pane, or the device left the
    // group.
    signal closed()

    contentHeight: column.height + Theme.paddingLarge
    onDeviceIdChanged: came()
    Component.onCompleted: came()
    Component.onDestruction: app.screens.went(S.DC.screen, card)
    onDeviceChanged: if (device === undefined && deviceId !== "") closed()

    property string open
    function came() {
        if (open === deviceId)
            return
        open = deviceId
        // The property follows the new ID only after this.
        if (known() !== undefined)
            app.screens.came({ screen: S.DC.screen, device: deviceId }, card)
        else
            app.screens.went(S.DC.screen, card)
    }

    Column {
        id: column
        width: parent.width
        spacing: Theme.paddingLarge

        PageHeader {
            title: Devices.name(card.d)
            description: [T.t(Devices.online(card.d) ? "device_status_online" : "device_status_offline")].concat(Devices.marks(card.d)).join(" · ")
        }
        Para {
            kind: "hint"
            text: Devices.line(card.d)
        }
        DeviceActions {
            visible: card.screen !== undefined
            screen: card.screen || {}
            onPaste: pageStack.push(Qt.resolvedUrl("PastePage.qml"), { deviceId: card.deviceId })
            onFiles: {
                var to = card.deviceId
                pageStack.push(Qt.resolvedUrl("../system/PickFiles.qml"), { picked: function(files) { app.sendFiles(to, files) } })
            }
        }
        Waiting { text: app.files.copying ? T.t("reading_files") : "" }
        Note {}

        SectionHeader { text: T.t("more") }
        Column {
            width: parent.width
            DetailItem { label: T.t("device_type"); value: Devices.kind(card.d) }
            DetailItem { label: T.t("device_in_group"); value: Devices.role(card.d) }
            DetailItem {
                visible: card.d.groupCopy !== undefined
                label: T.t("copy_group")
                value: T.t(card.d.groupCopy ? "up_date" : "out_date")
            }
            DetailItem {
                // A phone hides its MAC address from its apps.
                visible: value !== ""
                label: T.t("device_mac")
                value: card.d.mac ? card.d.mac : card.d.role === "phone" ? T.t("hidden_by_system") : ""
            }
            DetailItem { label: T.t("device_id"); value: card.d.id }
        }
        WideButton {
            visible: card.pane
            text: T.t("close")
            onClicked: card.closed()
        }
    }
    VerticalScrollDecorator {}
}
