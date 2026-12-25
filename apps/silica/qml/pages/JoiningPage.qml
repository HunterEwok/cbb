// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices

// Adding a device on the group's main device, and joining a group on a new
// one (docs/scenario.md, AD and JN). The app reads no code with the camera:
// the phone shows its own, and the field takes what the other device shows.
// Leaving the page leaves the joining.
Page {
    id: page
    readonly property var joining: app.joining
    readonly property string step: joining.step
    // Whether the phone adds a device to its group, or joins one.
    readonly property bool adds: step === "idle" ? app.member.running : joining.adds
    property bool opened: false
    property bool gone: false

    // Opened once the page is in place: the page stack takes no dialog while
    // this page is still being pushed.
    onStatusChanged: {
        if (status === PageStatus.Active && !opened) {
            opened = true
            app.beginJoining()
        }
    }
    onStepChanged: {
        // The device is in the group: Home has it.
        if (step === "done" && !gone) {
            gone = true
            pageStack.pop(null)
        }
    }
    Component.onDestruction: joining.stop()

    function take(text) {
        if (text.trim() === "")
            return
        app.beginJoining(text)
        field.text = ""
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            PageHeader { title: page.adds ? qsTr("Add a device") : qsTr("Join a group") }

            Label {
                textFormat: Text.PlainText
                visible: page.step === "asks"
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeLarge
                color: Theme.highlightColor
                text: qsTr("Add %1?").arg(page.joining.name)
            }

            // Its own word, which nothing checks.
            Label {
                textFormat: Text.PlainText
                visible: page.step === "asks"
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeSmall
                color: Theme.secondaryHighlightColor
                text: qsTr("The device says: %1 · %2").arg(Devices.saidKind(page.joining.kind)).arg(Devices.keyPlace(page.joining.store))
            }

            // The QR code on white, with the quiet zone the scanners need.
            Rectangle {
                visible: page.step === "shows" && page.joining.modules.length > 0
                anchors.horizontalCenter: parent.horizontalCenter
                color: "white"
                property int count: page.joining.modules.length
                property real cell: Math.floor((page.width - 2 * Theme.horizontalPageMargin) / Math.max(count + 8, 1))
                width: cell * (count + 8)
                height: width

                Grid {
                    x: parent.cell * 4
                    y: parent.cell * 4
                    columns: parent.count
                    Repeater {
                        model: parent.parent.count * parent.parent.count
                        Rectangle {
                            property int row: Math.floor(index / parent.columns)
                            property int col: index % parent.columns
                            width: parent.parent.cell
                            height: width
                            color: page.joining.modules[row].charAt(col) === "1" ? "black" : "white"
                        }
                    }
                }
            }

            // A new device's digits, in two groups of four; the reason stands
            // in their place when they are of no use any more.
            Label {
                textFormat: Text.PlainText
                visible: page.step === "shows" && page.joining.digits !== "" && page.joining.error === ""
                anchors.horizontalCenter: parent.horizontalCenter
                text: page.joining.digits.substring(0, 4) + " " + page.joining.digits.substring(4)
                font.family: "monospace"
                font.pixelSize: Theme.fontSizeHuge
                font.bold: true
                font.letterSpacing: Theme.paddingSmall
            }

            Row {
                visible: page.step === "begins" || page.step === "looks" || page.step === "adds" || page.step === "waits"
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: Theme.paddingMedium
                BusyIndicator {
                    running: parent.visible
                    size: BusyIndicatorSize.Small
                    anchors.verticalCenter: parent.verticalCenter
                }
                Label {
                    textFormat: Text.PlainText
                    anchors.verticalCenter: parent.verticalCenter
                    color: Theme.secondaryHighlightColor
                    text: page.step === "looks" ? qsTr("Looking for the device…")
                        : page.step === "adds" ? qsTr("Waiting for %1…").arg(page.joining.name)
                        : page.step === "waits" ? qsTr("Confirm on the main device.") : ""
                }
            }

            Label {
                textFormat: Text.PlainText
                visible: page.joining.error !== ""
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                text: page.joining.error
                wrapMode: Text.Wrap
                color: Theme.errorColor
            }

            Button {
                visible: page.step === "asks"
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Add")
                onClicked: app.confirmJoining()
            }
            Button {
                visible: page.step === "asks"
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Cancel")
                onClicked: {
                    page.joining.stop()
                    app.beginJoining()
                }
            }
            Button {
                visible: page.step === "shows" && !page.adds && page.joining.error !== ""
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Show new digits")
                onClicked: page.joining.newDigits()
            }
            Button {
                visible: page.step === "failed"
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Show QR Code")
                onClicked: app.beginJoining()
            }
            Button {
                visible: page.step === "over"
                anchors.horizontalCenter: parent.horizontalCenter
                text: qsTr("Try again")
                onClicked: app.beginJoining()
            }

            Label {
                textFormat: Text.PlainText
                visible: page.step === "shows"
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                color: Theme.secondaryHighlightColor
                text: page.adds ? qsTr("On the new device, choose Join a group, then scan this code there. If it shows digits, type them here.")
                    : qsTr("On the group's main device, choose Add a device, then scan this code or type these digits. Keep this screen open.")
            }

            TextField {
                id: field
                visible: page.step === "shows" || page.step === "failed"
                width: parent.width
                label: page.adds ? qsTr("The digits or the code of the new device") : qsTr("The code of the main device")
                placeholderText: label
                inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
                EnterKey.enabled: text.trim() !== ""
                EnterKey.iconSource: "image://theme/icon-m-enter-accept"
                EnterKey.onClicked: page.take(text)
            }
        }
        VerticalScrollDecorator {}
    }
}
