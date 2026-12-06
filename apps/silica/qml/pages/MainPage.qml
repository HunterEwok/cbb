// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "arrange.js" as Arrange

Page {
    id: page
    // The devices in the user's order and collections (App::arranged).
    readonly property var view: app.arranged(app.member.devices, app.arrangement)

    // A big screen (docs/apps.md, "Big screens"), by the page's width alone:
    // the chosen device's card stands beside the tiles while both fit, and
    // the sidebar with the devices' sections before them while it fits too
    // (a tablet in landscape). Rights do not depend on it.
    readonly property real unit: Theme.pixelRatio
    readonly property bool home: app.group !== ""
    readonly property bool beside: home && width >= 760 * unit
    readonly property bool sidebar: home && width >= 1060 * unit
    property var chosen: null
    property string section: "all"   // "all", "attention" or "c:" and a collection's ID
    readonly property var attention: app.member.devices.filter(function(d) { return d.frozen })
    readonly property var sectionEntry: section.indexOf("c:") === 0 ? Arrange.find(view, section.substring(2)) : null
    readonly property var level: section === "attention" ? Arrange.items(attention)
                               : sectionEntry !== null ? Arrange.items(sectionEntry.devices) : view
    function choose(d) { chosen = d }
    function open(s) {
        chosen = null
        section = s
    }
    onBesideChanged: if (!beside) chosen = null
    onSidebarChanged: if (!sidebar) section = "all"
    // A section that a move or ungroup ended, or with nothing left to attend to.
    onSectionEntryChanged: if (section.indexOf("c:") === 0 && sectionEntry === null) section = "all"
    onAttentionChanged: if (section === "attention" && attention.length === 0) section = "all"
    // The chosen device's newest entry, or none once it left the group.
    Connections {
        target: app.member
        onDevicesChanged: {
            if (page.chosen === null)
                return
            var all = app.member.devices
            for (var i = 0; i < all.length; i++) {
                if (all[i].id === page.chosen.id) {
                    page.chosen = all[i]
                    return
                }
            }
            page.chosen = null
        }
    }

    // The sidebar: the devices' sections, each with its count, and Settings.
    SilicaFlickable {
        id: side
        visible: page.sidebar
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        width: visible ? 300 * page.unit : 0
        contentHeight: sideColumn.height

        Column {
            id: sideColumn
            width: parent.width
            PageHeader { title: "CBB" }
            SectionHeader { text: qsTr("Devices") }
            Repeater {
                model: [{ key: "all", title: qsTr("All devices"), count: app.member.devices.length }]
                       .concat(page.attention.length > 0 ? [{ key: "attention", title: qsTr("Needs attention"), count: page.attention.length }] : [])
                       .concat(Arrange.collections(page.view).map(function(c) { return { key: "c:" + c.id, title: c.name, count: c.devices.length } }))
                BackgroundItem {
                    width: sideColumn.width
                    highlighted: down || page.section === modelData.key
                    onClicked: page.open(modelData.key)
                    Label {
                        textFormat: Text.PlainText
                        x: Theme.horizontalPageMargin
                        anchors.right: count.left
                        anchors.rightMargin: Theme.paddingMedium
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.title
                        color: modelData.key === "attention" ? Theme.errorColor : parent.highlighted ? Theme.highlightColor : Theme.primaryColor
                        truncationMode: TruncationMode.Fade
                    }
                    Label {
                        id: count
                        textFormat: Text.PlainText
                        anchors.right: parent.right
                        anchors.rightMargin: Theme.horizontalPageMargin
                        anchors.verticalCenter: parent.verticalCenter
                        text: modelData.count
                        color: Theme.secondaryColor
                    }
                }
            }
            SectionHeader { text: qsTr("Settings") }
            BackgroundItem {
                width: sideColumn.width
                onClicked: pageStack.push(Qt.resolvedUrl("SettingsPage.qml"))
                Label {
                    textFormat: Text.PlainText
                    x: Theme.horizontalPageMargin
                    anchors.verticalCenter: parent.verticalCenter
                    text: qsTr("Settings")
                }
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
        visible: page.beside && page.chosen !== null
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        width: visible ? 400 * page.unit : 0
        device: page.chosen !== null ? page.chosen : ({ id: "" })
        pane: true
        onClosed: page.chosen = null
    }
    Rectangle {
        visible: card.visible
        anchors.right: card.left
        width: 1
        height: parent.height
        color: Theme.rgba(Theme.primaryColor, 0.2)
    }

    // A group just made: its recovery sheet, shown once (RecoveryPage).
    Connections {
        target: app
        onGroupMade: {
            pageStack.completeAnimation()
            pageStack.push(Qt.resolvedUrl("RecoveryPage.qml"))
        }
        // The main device's leave was refused for the other devices: the
        // person says whether all go.
        onLeaveRemovesChanged: {
            if (app.leaveRemoves.length === 0)
                return
            pageStack.completeAnimation()
            pageStack.push(Qt.resolvedUrl("LeaveDialog.qml"), { others: app.leaveRemoves })
        }
    }

    // Aurora lets an app read the clipboard only in the foreground: as the
    // app comes to the front, what the user copied goes to the group, or the
    // group's copy comes in (D-128).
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
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.left: side.right
        anchors.right: card.left
        clip: page.beside
        contentHeight: column.height

        PullDownMenu {
            MenuItem {
                visible: app.keyboard.state === "connected"
                text: qsTr("Type the clipboard on %1").arg(app.keyboard.host !== "" ? app.keyboard.host : qsTr("the keyboard's device"))
                enabled: !app.keyboard.typing
                onClicked: app.keyboard.typeClipboard()
            }
            MenuItem {
                visible: app.keyLevel === "none"
                text: qsTr("Check the key again")
                enabled: !app.busy
                onClicked: app.setUpKey()
            }
            MenuItem {
                text: qsTr("Settings")
                onClicked: pageStack.push(Qt.resolvedUrl("SettingsPage.qml"))
            }
            MenuItem {
                visible: app.hasArrangement
                text: qsTr("Back to the group's order")
                onClicked: app.arrange({ op: "reset" })
            }
            MenuItem {
                visible: app.member.devices.length > 0 && app.group !== ""
                text: qsTr("New collection…")
                onClicked: pageStack.push(Qt.resolvedUrl("CollectionNameDialog.qml"))
            }
            MenuItem {
                visible: app.member.devices.length > 0
                text: app.deviceList ? qsTr("Show the devices as tiles") : qsTr("Show the devices as a list")
                onClicked: app.deviceList = !app.deviceList
            }
            MenuItem {
                visible: app.admin && app.member.running
                text: qsTr("Send an invitation")
                onClicked: pageStack.push(Qt.resolvedUrl("InvitePage.qml"))
            }
            MenuItem {
                visible: app.admin && app.member.running
                text: qsTr("Add a device")
                onClicked: pageStack.push(Qt.resolvedUrl("WindowPage.qml"))
            }
        }

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingMedium

            PageHeader {
                visible: app.group !== ""
                title: page.section === "attention" ? qsTr("Needs attention")
                     : page.sectionEntry !== null ? page.sectionEntry.name
                     : page.sidebar ? qsTr("All devices") : "CBB"
            }

            // Start (docs/apps.md, Start): the name, then make a group or
            // join one; the settings and the language are in the pull-down
            // menu, as in every Silica app.
            Column {
                visible: app.group === "" && !app.before06
                width: parent.width
                spacing: Theme.paddingLarge

                Item { width: 1; height: Theme.itemSizeLarge }
                Label {
                    textFormat: Text.PlainText
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "CBB"
                    font.pixelSize: Theme.fontSizeHuge * 1.5
                    font.bold: true
                    color: Theme.highlightColor
                }
                Label {
                    textFormat: Text.PlainText
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "Connect Beyond Borders"
                    color: Theme.secondaryHighlightColor
                }
                Item { width: 1; height: Theme.paddingLarge }
                Button {
                    visible: app.keyLevel !== "none"
                    anchors.horizontalCenter: parent.horizontalCenter
                    preferredWidth: Theme.buttonWidthLarge
                    text: qsTr("Create a group")
                    enabled: !app.busy
                    onClicked: pageStack.push(Qt.resolvedUrl("NewGroupPage.qml"))
                }
                Button {
                    visible: app.keyLevel !== "none"
                    anchors.horizontalCenter: parent.horizontalCenter
                    preferredWidth: Theme.buttonWidthLarge
                    text: qsTr("Join a group")
                    onClicked: app.tipClosed("join_notice")
                        ? pageStack.push(Qt.resolvedUrl("JoinWindowPage.qml"))
                        : pageStack.push(Qt.resolvedUrl("JoinNoticeDialog.qml"), { next: "JoinWindowPage.qml" })
                }
                Button {
                    visible: app.keyLevel !== "none"
                    anchors.horizontalCenter: parent.horizontalCenter
                    preferredWidth: Theme.buttonWidthLarge
                    text: qsTr("Join with an invitation")
                    onClicked: app.tipClosed("join_notice")
                        ? pageStack.push(Qt.resolvedUrl("InvitationPage.qml"))
                        : pageStack.push(Qt.resolvedUrl("JoinNoticeDialog.qml"), { next: "InvitationPage.qml" })
                }
                Label {
                    textFormat: Text.PlainText
                    visible: app.keyLevel === "none" && !app.busy
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    horizontalAlignment: Text.AlignHCenter
                    text: qsTr("The phone has no key yet. Pull down to check it again.")
                    wrapMode: Text.Wrap
                    color: Theme.highlightColor
                }
            }

            // A group made before 0.6, which this version no longer runs
            // (D-126): a new group is needed, and Leave alone deletes its
            // files.
            Column {
                visible: app.before06
                width: parent.width
                spacing: Theme.paddingLarge

                RemorsePopup { id: leaving }

                Item { width: 1; height: Theme.itemSizeLarge }
                Label {
                    textFormat: Text.PlainText
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    text: qsTr("A group from before 0.6")
                    wrapMode: Text.Wrap
                    font.pixelSize: Theme.fontSizeLarge
                    color: Theme.highlightColor
                }
                Label {
                    textFormat: Text.PlainText
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    text: qsTr("This phone is in a group made before 0.6, which this version no longer runs. Leave it on this phone, then make a new group or join one. Nothing is deleted until you leave.")
                    wrapMode: Text.Wrap
                    color: Theme.secondaryHighlightColor
                }
                Button {
                    anchors.horizontalCenter: parent.horizontalCenter
                    preferredWidth: Theme.buttonWidthLarge
                    text: qsTr("Leave the group")
                    enabled: !app.busy
                    onClicked: leaving.execute(qsTr("Leaving the group"), function() { app.leave() })
                }
            }

            // Home's top (docs/apps.md, Home): how many devices are online,
            // and the two switches. The house: a tap turns sync off or on, a
            // long press picks for how long it stays off. The globe:
            // Everywhere, after its consent; it waits while sync is off.
            Item {
                id: summary
                visible: app.member.running
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                height: Math.max(house.height, words.height)

                Column {
                    id: words
                    anchors.left: parent.left
                    anchors.right: house.left
                    anchors.rightMargin: Theme.paddingMedium
                    anchors.verticalCenter: parent.verticalCenter
                    Label {
                        textFormat: Text.PlainText
                        width: parent.width
                        text: qsTr("%1 of %2 online").arg(app.member.devices.filter(function(d) { return d.online }).length)
                                                     .arg(app.member.devices.length)
                        color: Theme.highlightColor
                        truncationMode: TruncationMode.Fade
                    }
                    Label {
                        textFormat: Text.PlainText
                        width: parent.width
                        text: !app.member.paused ? qsTr("Sync is on")
                            : app.member.pausedUntil.getTime() > 0
                              ? qsTr("Sync is off until %1").arg(Qt.formatTime(app.member.pausedUntil, "hh:mm"))
                              : qsTr("Sync is off")
                        font.pixelSize: Theme.fontSizeSmall
                        color: Theme.secondaryHighlightColor
                        wrapMode: Text.Wrap
                    }
                    Label {
                        textFormat: Text.PlainText
                        width: parent.width
                        text: !app.member.awayOn ? qsTr("Everywhere is off")
                            : app.member.paused ? qsTr("Everywhere waits while sync is off")
                            : app.member.awayStatus === "home" ? qsTr("At home: syncing directly.")
                            : app.member.awayStatus === "connecting" ? qsTr("Connecting to the hub through the tunnel…")
                            : app.member.awayStatus === "connected"
                              ? (app.member.awayHub !== "" ? qsTr("Connected to the hub %1 through the tunnel.").arg(app.member.awayHub)
                                                           : qsTr("Connected to the hub through the tunnel."))
                            : qsTr("Waiting for the hub: open the app at home once, near a computer of the group.")
                        font.pixelSize: Theme.fontSizeExtraSmall
                        color: Theme.secondaryColor
                        wrapMode: Text.Wrap
                    }
                    Label {
                        textFormat: Text.PlainText
                        visible: app.member.awayError !== ""
                        width: parent.width
                        text: app.member.awayError
                        font.pixelSize: Theme.fontSizeExtraSmall
                        color: Theme.errorColor
                        wrapMode: Text.Wrap
                    }
                }
                SwitchFace {
                    id: house
                    anchors.right: globe.left
                    anchors.verticalCenter: parent.verticalCenter
                    glyph: "house"
                    on: !app.member.paused
                    action: on ? qsTr("Turn sync off") : qsTr("Turn sync on")
                    onClicked: app.member.paused ? app.member.resume() : app.member.pause(0)
                    onPressAndHold: if (!app.member.paused) syncMenu.open(summary)
                }
                SwitchFace {
                    id: globe
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    glyph: "globe"
                    on: app.member.awayOn
                    enabled: app.member.awayOn || !app.member.paused
                    action: on ? qsTr("Turn Everywhere off") : qsTr("Turn Everywhere on")
                    onClicked: {
                        if (app.member.awayOn)
                            app.member.setAway(false)
                        else
                            pageStack.push(Qt.resolvedUrl("AwayDialog.qml")).accepted.connect(function() { app.member.setAway(true) })
                    }
                }
            }

            Label {
                textFormat: Text.PlainText
                visible: app.member.muted
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: app.member.mutedUntil.getTime() > 0
                      ? qsTr("An admin muted this phone until %1: its copies do not reach the group.").arg(Qt.formatDateTime(app.member.mutedUntil, "d MMM hh:mm"))
                      : qsTr("An admin muted this phone: its copies do not reach the group until an admin unmutes it.")
                wrapMode: Text.Wrap
                color: Theme.errorColor
                font.pixelSize: Theme.fontSizeSmall
            }

            GroupNotices {}

            // "Lost phone?" on the group's only admin: how a second phone
            // becomes one. Closed once, it stays closed.
            BackgroundItem {
                id: lost
                property bool closed: app.tipClosed("lostPhone")
                visible: !closed && app.admin && app.member.running
                         && app.member.devices.filter(function(d) { return d.admin }).length === 1
                height: visible ? lostWords.height + 2 * Theme.paddingMedium : 0
                onClicked: {
                    app.closeTip("lostPhone")
                    closed = true
                }
                Column {
                    id: lostWords
                    x: Theme.horizontalPageMargin
                    width: parent.width - 2 * Theme.horizontalPageMargin
                    anchors.verticalCenter: parent.verticalCenter
                    Label {
                        textFormat: Text.PlainText
                        width: parent.width
                        text: qsTr("Lost phone?")
                        color: Theme.highlightColor
                    }
                    Label {
                        textFormat: Text.PlainText
                        width: parent.width
                        text: qsTr("Make a second phone an admin: add it to the group, then open it here and tap Make an admin. Tap to close.")
                        font.pixelSize: Theme.fontSizeExtraSmall
                        color: Theme.secondaryColor
                        wrapMode: Text.Wrap
                    }
                }
            }

            // The group's devices (docs/apps.md, "Screens", Home), as tiles
            // or as a list, in the user's order and collections; a tap opens
            // the device's page, a long press arranges it.
            SectionHeader {
                visible: app.member.devices.length > 0
                text: qsTr("Devices")
            }
            DeviceItems {
                level: page.level
                view: page.view
                inCollection: page.sectionEntry !== null ? page.sectionEntry.id : ""
                choose: page.beside ? page.choose : null
                chosen: page.chosen !== null ? page.chosen.id : ""
                openCollection: page.sidebar ? page.open : null
            }

            BusyIndicator {
                anchors.horizontalCenter: parent.horizontalCenter
                running: app.busy
                visible: running
                size: BusyIndicatorSize.Medium
            }

            // The last copy that came from another device, with Copy (D-128).
            Item {
                visible: app.member.lastFrom !== ""
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                height: visible ? Math.max(received.height, copyReceived.height) : 0

                Column {
                    id: received
                    anchors.left: parent.left
                    anchors.right: copyReceived.left
                    anchors.rightMargin: Theme.paddingMedium
                    anchors.verticalCenter: parent.verticalCenter

                    Label {
                        textFormat: Text.PlainText
                        width: parent.width
                        text: qsTr("Last received from %1").arg(app.member.lastFrom)
                        color: Theme.secondaryColor
                        font.pixelSize: Theme.fontSizeExtraSmall
                        truncationMode: TruncationMode.Fade
                    }
                    Label {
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
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    text: qsTr("Copy")
                    onClicked: app.member.copyReceived()
                }
            }

            Label {
                textFormat: Text.PlainText
                visible: app.member.error !== ""
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: app.member.error
                wrapMode: Text.Wrap
                color: Theme.errorColor
                font.pixelSize: Theme.fontSizeSmall
            }

            Label {
                textFormat: Text.PlainText
                visible: app.error !== ""
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: app.error
                wrapMode: Text.Wrap
                color: Theme.errorColor
                font.pixelSize: Theme.fontSizeSmall
            }
        }
        // The house's times, opened under Home's top by a long press.
        ContextMenu {
            id: syncMenu
            MenuItem { text: qsTr("Off for 15 minutes"); onClicked: app.member.pause(15) }
            MenuItem { text: qsTr("Off for an hour"); onClicked: app.member.pause(60) }
            MenuItem { text: qsTr("Off for 8 hours"); onClicked: app.member.pause(8 * 60) }
            MenuItem { text: qsTr("Off until I turn it on"); onClicked: app.member.pause(0) }
        }
        VerticalScrollDecorator {}
    }
}
