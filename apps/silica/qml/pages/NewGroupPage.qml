// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// Making a group of the phone's own (docs/apps.md, "Screens", Start): the
// phone becomes the group's root, its owner's keys behind the TEE, and adds the
// computers and phones by their QR codes.
Dialog {
    id: dialog
    // Keys in a file own no group (docs/bus-owner.md, "On a phone").
    canAccept: !app.busy && app.keyLevel === "hardware"

    onAccepted: app.makeGroup()

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            DialogHeader {
                title: qsTr("Make a group")
                acceptText: qsTr("Make")
            }
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: qsTr("This phone becomes the group's main device: it adds the other devices by their QR codes and makes the phones that ask admins.")
            }
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.secondaryHighlightColor
                text: app.keyLevel === "hardware"
                      ? qsTr("The main device's key is made in the phone's secure element and never leaves it.")
                      : qsTr("This device keeps its keys in a file, so it cannot make a group.")
            }
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.secondaryHighlightColor
                text: qsTr("Save the group's recovery key soon: if this phone is lost, another phone moves the group to itself with it.")
            }
            // The rights follow how the keys are kept (docs/apps.md, "Big
            // screens"): Aurora gives an app no fingerprint, so its keys
            // wait for the app's own PIN only, which guards less than a phone
            // with a strong fingerprint or face sensor.
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.errorColor
                text: qsTr("This device has no secure key chip or no strong fingerprint or face sensor: as the group's main device it guards the group less well than a phone that has both.")
            }
        }
    }
}
