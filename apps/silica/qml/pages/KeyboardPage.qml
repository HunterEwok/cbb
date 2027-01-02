// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// The phone as a Bluetooth keyboard (docs/apps.md, "Bluetooth keyboard"),
// as on Android: it types the clipboard, at a tap, into a TV, a tablet, a
// console or a computer that paired with it, which needs nothing installed. Aurora's own pairing dialog asks the user about a new device.
Page {
    id: page
    readonly property var kb: app.keyboard

    // Ticks the time left while the phone is visible.
    Timer {
        id: clock
        property date now: new Date()
        interval: 1000
        repeat: true
        running: page.kb.visibleUntil.getTime() > 0
        onTriggered: now = new Date()
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width

            PageHeader { title: T.t("keyboard") }

            TextSwitch {
                objectName: "keyboard.on"
                text: T.t("keyboard_switch")
                description: T.t("keyboard_body")
                automaticCheck: false
                checked: page.kb.on
                onClicked: page.kb.on = !page.kb.on
            }

            Label {
                objectName: "keyboard.state"
                textFormat: Text.PlainText
                visible: page.kb.on
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: page.kb.state === "failed" ? Theme.errorColor : Theme.highlightColor
                text: page.kb.state === "starting" ? T.t("keyboard_starting")
                    : page.kb.state === "failed" ? page.kb.error
                    : page.kb.state === "connected"
                        ? (page.kb.host !== "" ? T.t("keyboard_connected", page.kb.host) : T.t("keyboard_device_connected"))
                    : T.t("keyboard_no_host")
            }

            Item { width: 1; height: Theme.paddingMedium }

            Button {
                visible: page.kb.on && page.kb.state !== "failed"
                anchors.horizontalCenter: parent.horizontalCenter
                enabled: page.kb.visibleUntil.getTime() === 0
                text: page.kb.visibleUntil.getTime() > 0
                      ? T.t("keyboard_visible", Math.max(0, Math.round((page.kb.visibleUntil.getTime() - clock.now.getTime()) / 1000)))
                      : T.t("keyboard_make_visible")
                onClicked: page.kb.makeVisible()
            }
            Label {
                textFormat: Text.PlainText
                visible: page.kb.on && page.kb.state !== "failed"
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                font.pixelSize: Theme.fontSizeExtraSmall
                color: Theme.secondaryColor
                text: T.t("keyboard_find_visible")
            }

            Button {
                visible: page.kb.on && page.kb.state === "failed"
                anchors.horizontalCenter: parent.horizontalCenter
                text: T.t("keyboard_retry")
                onClicked: { page.kb.on = false; page.kb.on = true }
            }

            ComboBox {
                objectName: "keyboard.layout"
                label: T.t("keyboard_layout")
                property var codes: ["us", "ru"]
                currentIndex: Math.max(codes.indexOf(page.kb.layout), 0)
                menu: ContextMenu {
                    MenuItem { text: T.t("keyboard_layout_us") }
                    MenuItem { text: T.t("keyboard_layout_ru") }
                }
                onCurrentIndexChanged: if (codes[currentIndex] !== page.kb.layout) page.kb.layout = codes[currentIndex]
            }

            // As on Android: slow devices drop keys typed too fast.
            ComboBox {
                objectName: "keyboard.rate"
                label: T.t("keyboard_rate")
                property var rates: [10, 20, 40]
                currentIndex: Math.max(rates.indexOf(page.kb.rate), 0)
                menu: ContextMenu {
                    Repeater {
                        model: [10, 20, 40]
                        MenuItem { text: T.t("keyboard_rate_value", modelData) }
                    }
                }
                onCurrentIndexChanged: if (rates[currentIndex] !== page.kb.rate) page.kb.rate = rates[currentIndex]
            }

            Button {
                visible: page.kb.on
                anchors.horizontalCenter: parent.horizontalCenter
                enabled: page.kb.state === "connected" && !page.kb.typing
                text: page.kb.typing ? T.t("keyboard_typing") : T.t("keyboard_type_clipboard")
                onClicked: page.kb.typeClipboard()
            }
            Label {
                textFormat: Text.PlainText
                visible: page.kb.typed !== "" && page.kb.typed !== "typed"
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                wrapMode: Text.Wrap
                color: Theme.errorColor
                font.pixelSize: Theme.fontSizeSmall
                text: page.kb.typed
            }
        }
        VerticalScrollDecorator {}
    }
}
