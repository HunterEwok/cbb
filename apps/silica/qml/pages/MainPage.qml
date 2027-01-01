// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "arrange.js" as Arrange
import "devices.js" as Devices
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// Start, or Home once this phone is in a group (docs/scenario.md, ST and HM).
// On a big screen (docs/apps.md, "Big screens"), by the page's width alone, the
// chosen device's card stands beside the tiles while both fit, and the sidebar
// with the devices' sections before them while it fits too.
Page {
    id: page
    readonly property bool home: app.flows.home
    // The devices in the person's order and collections (Member::tiles).
    readonly property var view: app.member.tiles
    readonly property real unit: Theme.pixelRatio
    readonly property bool beside: home && width >= 760 * unit
    readonly property bool sidebar: home && width >= 1060 * unit
    property string chosen
    property string section: "all"   // "all" or "c:" and a collection's ID
    readonly property var sectionEntry: section.indexOf("c:") === 0 ? Arrange.find(view, section.substring(2)) : null
    readonly property var level: sectionEntry !== null ? Arrange.items(sectionEntry.devices) : view

    function openDevice(id) {
        if (beside)
            chosen = id
        else
            pageStack.push(Qt.resolvedUrl("DevicePage.qml"), { deviceId: id })
    }
    function open(s) {
        chosen = ""
        section = s
    }
    onBesideChanged: if (!beside) chosen = ""
    onSidebarChanged: if (!sidebar) section = "all"
    // A section that a move or ungroup ended.
    onSectionEntryChanged: if (section.indexOf("c:") === 0 && sectionEntry === null) section = "all"

    // The sidebar: the devices' sections, each with its count, and Settings.
    SilicaFlickable {
        id: side
        visible: page.sidebar
        anchors { top: parent.top; bottom: parent.bottom; left: parent.left }
        width: visible ? 300 * page.unit : 0
        contentHeight: sideColumn.height

        Column {
            id: sideColumn
            width: parent.width
            PageHeader { title: T.t("app_name") }
            SectionHeader { text: T.t("main_devices") }
            Repeater {
                model: [{ key: "all", title: T.t("all_devices"), count: app.member.devices.length }]
                       .concat(Arrange.collections(page.view).map(function(c) { return { key: "c:" + c.id, title: c.name, count: c.devices.length } }))
                ActionRow {
                    objectName: "side." + modelData.key
                    highlighted: down || page.section === modelData.key
                    text: modelData.title
                    value: modelData.count
                    onClicked: page.open(modelData.key)
                }
            }
            SectionHeader { text: T.t("settings_title") }
            ActionRow {
                objectName: "side.settings"
                text: T.t("settings_title")
                onClicked: pageStack.push(Qt.resolvedUrl("SettingsPage.qml"))
            }
        }
        VerticalScrollDecorator {}
    }
    Rectangle {
        visible: side.visible
        anchors.left: side.right
        width: 1
        height: parent.height
        color: Theme.rgba(Theme.primaryColor, 0.2)
    }

    // The chosen device's card, at the trailing edge.
    DeviceCard {
        id: card
        visible: page.beside && page.chosen !== ""
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
        width: visible ? 400 * page.unit : 0
        deviceId: page.chosen
        pane: true
        onClosed: page.chosen = ""
    }
    Rectangle {
        visible: card.visible
        anchors.right: card.left
        width: 1
        height: parent.height
        color: Theme.rgba(Theme.primaryColor, 0.2)
    }

    // Aurora lets an app read the clipboard only in the foreground: as the app
    // comes to the front, what the person copied goes to the group, or the
    // group's copy comes in (HM1).
    Connections {
        target: Qt.application
        onStateChanged: if (Qt.application.state === Qt.ApplicationActive) sendSoon.restart()
    }
    Timer {
        id: sendSoon
        interval: 300
        onTriggered: app.member.opened()
    }

    SilicaFlickable {
        anchors { top: parent.top; bottom: parent.bottom; left: side.right; right: card.left }
        clip: page.beside
        contentHeight: column.height + Theme.paddingLarge

        PullDownMenu {
            MenuItem {
                objectName: "type"
                visible: app.keyboard.state === "connected"
                text: app.keyboard.host !== "" ? T.t("keyboard_type_on", app.keyboard.host) : T.t("keyboard_type_clipboard")
                enabled: !app.keyboard.typing
                onClicked: app.keyboard.typeClipboard()
            }
            MenuItem {
                objectName: "key"
                visible: app.keyLevel === "none"
                text: T.t("key_check_again")
                enabled: !app.busy
                onClicked: app.setUpKey()
            }
            MenuItem {
                objectName: "settings"
                text: T.t("settings_title")
                onClicked: pageStack.push(Qt.resolvedUrl("SettingsPage.qml"))
            }
            MenuItem {
                objectName: "reset"
                visible: page.home && app.member.arranged
                text: T.t("main_reset_order")
                onClicked: app.member.arrange({ reset: {} })
            }
            MenuItem {
                objectName: "collection"
                visible: page.home
                text: T.t("collection_new")
                onClicked: pageStack.push(Qt.resolvedUrl("CollectionNameDialog.qml"))
            }
            MenuItem {
                objectName: "layout"
                visible: page.home
                text: T.t("view_next", T.t(app.deviceList ? "layout_tiles" : "layout_list"))
                onClicked: app.deviceList = !app.deviceList
            }
            MenuItem {
                objectName: "invite"
                visible: page.home && app.member.root
                text: T.t("main_invite")
                onClicked: app.flows.join(S.IN.screen)
            }
            MenuItem {
                objectName: "add"
                visible: page.home && app.member.admin
                text: T.t("admit_title")
                onClicked: app.flows.join(S.AD.screen)
            }
        }

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingMedium

            Loader {
                active: !page.home
                visible: active
                width: parent.width
                sourceComponent: Component { StartView {} }
            }
            Para {
                objectName: "key.none"
                kind: "error"
                visible: app.ready && app.keyLevel === "none" && !app.busy
                text: T.t("key_none_pull_down")
            }

            Column {
                visible: page.home
                width: parent.width
                spacing: Theme.paddingMedium

                PageHeader {
                    title: page.sectionEntry !== null ? page.sectionEntry.name : page.sidebar ? T.t("all_devices") : T.t("app_name")
                }
                HomeTop {}

                // Another device muted this phone; any device ends the mute,
                // this one too.
                Para {
                    objectName: "muted"
                    kind: "error"
                    readonly property string until: Devices.until(app.member.mutedUntil)
                    visible: app.member.muted
                    text: until !== "" ? T.t("why_muted_until_t", until) : T.t("why_muted_t")
                }
                WideButton {
                    objectName: "unmute"
                    visible: app.member.muted && (app.member.deviceOf(app.member.me).may || []).indexOf("unmute") >= 0
                    enabled: Logic.can(app.screens.HM, S.HM.mute)
                    text: T.t("device_unmute")
                    onClicked: app.mute(app.member.me, false)
                }

                Column {
                    objectName: "closed"
                    visible: app.member.closed
                    width: parent.width
                    spacing: Theme.paddingSmall
                    Para {
                        kind: "error"
                        text: T.t("why_group_closed_t")
                    }
                    Para {
                        kind: "hint"
                        text: T.t("why_group_closed_d")
                    }
                    LeaveButton { objectName: "closed.leave" }
                }
                Notices { onDevice: page.openDevice(id) }
                FilesCards {}
                Note {}
                Para {
                    objectName: "error"
                    kind: "error"
                    text: app.member.error
                }

                // Right after the group was made here it stands out (CR6),
                // until its first press; while there is no other device too.
                WideButton {
                    objectName: "add.first"
                    visible: app.member.admin && (app.flows.highlightAdd || app.member.devices.length === 1)
                    text: T.t("admit_title")
                    onClicked: app.flows.join(S.AD.screen)
                }

                // The last copy, and the one that came from another device,
                // with Copy.
                Para {
                    objectName: "last"
                    text: app.member.last
                }
                Item {
                    visible: app.member.lastFrom !== ""
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * x
                    height: Math.max(received.height, copyReceived.height)

                    Column {
                        id: received
                        anchors { left: parent.left; right: copyReceived.left; rightMargin: Theme.paddingMedium; verticalCenter: parent.verticalCenter }
                        Label {
                            textFormat: Text.PlainText
                            width: parent.width
                            text: T.t("last_received", app.member.lastFrom)
                            color: Theme.secondaryColor
                            font.pixelSize: Theme.fontSizeExtraSmall
                            truncationMode: TruncationMode.Fade
                        }
                        Label {
                            objectName: "last.text"
                            textFormat: Text.PlainText
                            visible: app.member.lastText !== ""
                            width: parent.width
                            text: app.member.lastText
                            maximumLineCount: 2
                            wrapMode: Text.Wrap
                            elide: Text.ElideRight
                            font.pixelSize: Theme.fontSizeSmall
                        }
                    }
                    Button {
                        id: copyReceived
                        objectName: "copy"
                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        text: T.t("main_copy_received")
                        enabled: app.member.running
                        onClicked: app.member.copyReceived()
                    }
                }
                Waiting { text: app.member.fetching ? T.t("main_fetching") : "" }

                // The group's devices, as tiles or as a list, in the person's
                // order and collections; a tap opens the device's card, a long
                // press arranges it.
                SectionHeader { text: T.t("main_devices") }
                DeviceItems {
                    level: page.level
                    view: page.view
                    inCollection: page.sectionEntry !== null ? page.sectionEntry.id : ""
                    choose: page.beside ? function(d) { page.chosen = d.id } : null
                    chosen: page.chosen
                    openCollection: page.sidebar ? page.open : null
                }
                LostPhone {}
                HomeFooter {}
            }
        }
        VerticalScrollDecorator {}
    }
}
