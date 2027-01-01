// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The screen PS (docs/scenario.md): a text, pictures or files for the place
// where the person writes on a device, with Enter after it if asked
// (docs/design.md, "Remote paste").
Page {
    id: page
    property string deviceId
    property var screen: app.screens.PS || { name: S.PS.screen }
    readonly property var paste: screen.paste || {}
    readonly property string name: (paste.device || {}).name || app.member.deviceName(deviceId)
    readonly property bool waits: app.files.copying || screen.wait !== undefined

    Component.onCompleted: app.screens.came({ screen: S.PS.screen, device: deviceId }, page)
    Component.onDestruction: app.screens.went(S.PS.screen, page)

    // It is there: back, where it is said.
    readonly property bool over: paste.done === true
    onOverChanged: {
        if (!over)
            return
        app.say(T.t("pasted"))
        closer.close()
    }
    Closer {
        id: closer
        page: page
    }

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            PageHeader { title: T.t("paste_on_title", page.name) }
            TextArea {
                id: field
                objectName: "PS.text"
                width: parent.width
                focus: true
                label: T.t("paste_text")
                placeholderText: label
                inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText
            }
            // Why the device did not take it, right under the text, where the
            // keyboard does not hide it.
            Problem {
                screen: page.screen
                visible: !page.waits && text !== ""
            }
            Note { visible: app.failed }
            LogicButton {
                screen: page.screen
                name: S.PS.paste
                fits: !page.waits && field.text !== ""
                text: T.t("paste")
                onClicked: {
                    field.focus = false
                    app.say("")
                    app.screens.press(name, S.PS.screen, { paste: { text: field.text, secret: secret.checked, enter: enter.checked } })
                }
            }
            Waiting {
                objectName: "PS.wait"
                text: page.waits ? Logic.waitText(Logic.waits(page.screen) || "MOMENT") : ""
            }
            Para {
                kind: "hint"
                text: T.t("paste_on_body", page.name)
            }
            TextSwitch {
                id: enter
                objectName: "PS.enter"
                text: T.t("paste_enter")
            }
            TextSwitch {
                id: secret
                objectName: "PS.secret"
                text: T.t("paste_secret")
            }
            Para {
                kind: "hint"
                text: T.t("paste_note")
            }
            LogicButton {
                screen: page.screen
                name: S.PS.files
                fits: !page.waits
                text: T.t("paste_pick")
                onClicked: pageStack.push(Qt.resolvedUrl("../system/PickFiles.qml"), {
                    picked: function(files) {
                        app.say("")
                        app.pasteFiles(files, enter.checked)
                    }
                })
            }
            Para {
                kind: "hint"
                text: T.t("picture_files_go")
            }
        }
        VerticalScrollDecorator {}
    }
}
