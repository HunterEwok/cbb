// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices

// A device's card (docs/apps.md, "Screens", Devices): its marks, one line,
// the house, the rest under More, brought up to date while it is open; for
// an admin the device's actions in the pull-down menu, each confirmed
// before the admin key signs it. A page of its own (DevicePage), or on a
// big screen a pane beside the tiles (pane), which Close or removing the
// device closes.
Item {
    id: page
    property var device
    property bool pane: false
    signal closed()

    // The newest entry of the device, which the main page's list renews;
    // a pane's comes from the main page, which chose it.
    Connections {
        target: app.member
        onDevicesChanged: {
            if (page.pane)
                return
            var all = app.member.devices
            for (var i = 0; i < all.length; i++) {
                if (all[i].id === page.device.id) {
                    page.device = all[i]
                    return
                }
            }
        }
    }

    // Whether this phone may act on the device: an admin, not on itself.
    readonly property bool acts: app.admin && app.member.running && !page.device.self
    // It offered this phone an admin key when it paired and is no admin yet.
    readonly property bool offersAdmin: (app.member.groupState.offers_admin || []).indexOf(page.device.id) >= 0

    RemorsePopup { id: remorse }

    Connections {
        target: app
        onManaged: {
            if (ok && action === "remove" && device === page.device.id) {
                if (page.pane)
                    page.closed()
                else
                    pageStack.pop()
            }
        }
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        PullDownMenu {
            visible: page.pane || page.acts || (app.admin && app.member.running)
            busy: app.busy || app.waitingFor === page.device.id
            MenuItem {
                visible: page.pane
                text: qsTr("Close")
                onClicked: page.closed()
            }
            MenuItem {
                visible: page.acts && !page.device.root
                text: qsTr("Remove")
                onClicked: remorse.execute(qsTr("Removing %1").arg(Devices.name(page.device)),
                                           function() { app.manage("remove", page.device.id) })
            }
            MenuItem {
                // The admin key is the one the device offered this phone when
                // it paired, as the group view says (offers_admin).
                visible: page.acts && app.root && !page.device.admin && page.offersAdmin
                text: qsTr("Make an admin")
                onClicked: remorse.execute(qsTr("Making %1 an admin").arg(Devices.name(page.device)),
                                           function() { app.manage("make_admin", page.device.id) })
            }
            MenuItem {
                visible: page.acts && (page.device.may || []).indexOf("thaw") >= 0
                text: qsTr("Unfreeze")
                onClicked: remorse.execute(qsTr("Unfreezing %1").arg(Devices.name(page.device)),
                                           function() { app.manage("thaw", page.device.id) })
            }
            MenuItem {
                // What the engine says this phone may do (Device.actions);
                // the app warns when the group keeps no other hub.
                visible: page.acts && (page.device.may || []).indexOf("stop_hub") >= 0
                text: qsTr("Stop being a hub")
                onClicked: remorse.execute(app.member.devices.some(function(x) { return x.id !== page.device.id && x.hub_rank > 0 })
                                           ? qsTr("Stopping %1 being a hub").arg(Devices.name(page.device))
                                           : qsTr("The group then has no hub"),
                                           function() { app.manage("hub_off", page.device.id) })
            }
            MenuItem {
                // A hub is a computer, a router or a board, never a phone
                // (D-134): what the engine says this phone may do; the root
                // also names a computer with the cap hub among the hubs.
                visible: page.acts && (page.device.may || []).indexOf("make_hub") >= 0
                text: qsTr("Make it a hub")
                onClicked: remorse.execute(qsTr("Making %1 a hub").arg(Devices.name(page.device)),
                                           function() { app.manage("hub", page.device.id) })
            }
            MenuItem {
                // A stolen admin: any admin freezes it and unfreezes it
                // (D-148).
                visible: page.acts && (page.device.may || []).indexOf("freeze") >= 0
                text: qsTr("Freeze")
                onClicked: remorse.execute(qsTr("Freezing %1").arg(Devices.name(page.device)),
                                           function() { app.manage("freeze", page.device.id) })
            }
            MenuItem {
                // Members and Android and Aurora phones take pastes; iPhones cannot.
                visible: page.acts && Devices.takesPaste(page.device)
                text: qsTr("Paste on it…")
                onClicked: pageStack.push(Qt.resolvedUrl("PastePage.qml"), { device: page.device })
            }
            MenuItem {
                // Unmute for a muted device, Mute for a connected one, as on
                // the iPhone: how long on the next page.
                visible: page.acts && page.device.muted === true
                text: qsTr("Unmute")
                onClicked: app.manage("unmute", page.device.id)
            }
            MenuItem {
                visible: page.acts && page.device.muted !== true && page.device.online === true
                text: qsTr("Mute")
                onClicked: pageStack.push(Qt.resolvedUrl("MutePage.qml"), { device: page.device })
            }
            MenuItem {
                visible: app.admin && app.member.running
                text: qsTr("Rename")
                onClicked: pageStack.push(Qt.resolvedUrl("RenameDevicePage.qml"), { device: page.device })
            }
        }

        Column {
            id: column
            width: parent.width

            PageHeader {
                IconButton {
                    visible: page.pane
                    anchors.left: parent.left
                    anchors.leftMargin: Theme.paddingSmall
                    anchors.verticalCenter: parent.verticalCenter
                    icon.source: "image://theme/icon-m-dismiss"
                    onClicked: page.closed()
                }
                title: Devices.name(page.device)
                description: [Devices.mark(page.device), page.device.self ? "" : Devices.status(page.device)].filter(function(s) { return s !== "" }).join(" · ")
            }

            // Asked and not yet answered: whom it waits for; the menu stays
            // busy meanwhile, so nothing goes twice.
            Row {
                visible: app.waitingFor === page.device.id
                x: Theme.horizontalPageMargin
                spacing: Theme.paddingMedium
                BusyIndicator {
                    size: BusyIndicatorSize.ExtraSmall
                    running: parent.visible
                    anchors.verticalCenter: parent.verticalCenter
                }
                Label {
                    textFormat: Text.PlainText
                    width: column.width - 2 * Theme.horizontalPageMargin - Theme.iconSizeExtraSmall - Theme.paddingMedium
                    text: qsTr("Waiting for %1 to confirm…").arg(Devices.name(page.device))
                    color: Theme.secondaryHighlightColor
                    font.pixelSize: Theme.fontSizeSmall
                    wrapMode: Text.Wrap
                }
            }

            // One line: its system and its CBB version.
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: Devices.line(page.device)
                color: Theme.highlightColor
                truncationMode: TruncationMode.Fade
            }

            // The house (docs/apps.md, Devices): this phone's sync, or for an
            // admin another device's, through a mode command it signs.
            TextSwitch {
                visible: page.device.self ? app.member.running : page.acts && page.device.mode !== ""
                text: qsTr("Sync")
                description: page.device.self ? (app.member.paused ? qsTr("Sync is off") : qsTr("Sync is on"))
                                              : (page.device.mode === "shared" ? qsTr("Sync is on") : qsTr("Sync is off"))
                automaticCheck: false
                checked: page.device.self ? !app.member.paused : page.device.mode === "shared"
                onClicked: {
                    if (page.device.self)
                        app.member.paused ? app.member.resume() : app.member.pause(0)
                    else
                        app.manage(checked ? "sync_off" : "sync_on", page.device.id)
                }
            }

            // The rest under More.
            ExpandingSectionGroup {
                ExpandingSection {
                    title: qsTr("More")
                    content.sourceComponent: Column {
                        width: parent.width
                        DetailItem { label: qsTr("Type"); value: Devices.kind(page.device) }
                        DetailItem { label: qsTr("In the group"); value: Devices.role(page.device) }
                        DetailItem {
                            visible: value !== ""
                            label: qsTr("System version")
                            value: page.device.os_version || ""
                        }
                        DetailItem {
                            visible: value !== ""
                            label: qsTr("MAC address")
                            value: page.device.mac || ""
                        }
                        DetailItem { label: qsTr("Device ID"); value: page.device.id }
                    }
                }
            }
        }
        VerticalScrollDecorator {}
    }
}
