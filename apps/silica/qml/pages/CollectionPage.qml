// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "arrange.js" as Arrange
import "text.js" as T

// A collection's page (docs/apps.md, "Collections and the order of the
// tiles"): its devices, a long press arranging each, and its name and
// ungrouping in the pull-down menu.
Page {
    id: page
    property string collection // its ID
    readonly property var view: app.member.tiles
    readonly property var entry: Arrange.find(view, collection)

    // Ungrouped, or its last device left: back to the main page.
    onEntryChanged: if (entry === null) closer.close()
    Closer {
        id: closer
        page: page
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        PullDownMenu {
            visible: page.entry !== null
            MenuItem {
                objectName: "ungroup"
                text: T.t("arrange_ungroup")
                onClicked: app.member.arrange({ ungroup: { collection: page.collection } })
            }
            MenuItem {
                objectName: "rename"
                text: T.t("arrange_rename")
                onClicked: pageStack.push(Qt.resolvedUrl("CollectionNameDialog.qml"),
                                          { collection: page.collection, name: page.entry.name })
            }
        }

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingMedium

            PageHeader {
                title: page.entry !== null ? page.entry.name : ""
                description: page.entry !== null
                             ? T.t("collection_online", Arrange.online(page.entry.devices), page.entry.devices.length)
                             : ""
            }
            DeviceItems {
                level: page.entry !== null ? Arrange.items(page.entry.devices) : []
                view: page.view
                inCollection: page.collection
            }
            Label {
                textFormat: Text.PlainText
                visible: page.entry !== null && page.entry.devices.length === 0
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                text: T.t("collection_no_devices")
                wrapMode: Text.Wrap
                color: Theme.highlightColor
            }
        }
        VerticalScrollDecorator {}
    }
}
