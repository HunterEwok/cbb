// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// Files that are open (FL1): what they are, and the ways to have them. The app
// saves and shares them, and hands a press of those on only once they are
// there.
OverPage {
    id: page
    property var screen: app.screens.FL || { name: S.FL.screen }
    readonly property var files: screen.files || {}
    readonly property var opened: files.opened || {}

    // The device that sent them.
    function from() {
        var came = files.came || []
        for (var i = 0; i < came.length; i++)
            if (came[i].id === opened.id)
                return (came[i].origin || {}).name || ""
        return ""
    }

    title: T.t("files", from())
    stays: !close.enabled

    Component {
        id: deletes
        AskDialog {
            objectName: "FL7.yes"
            title: T.t("delete_these_files")
            body: T.t("they_go_device")
            yes: T.t("delete")
            onAccepted: app.files.done(S.FL.delete)
        }
    }

    Note {}
    Repeater {
        model: [
            { name: S.FL.saved, text: "save_downloads" },
            { name: S.FL.photos, text: "save_gallery" },
            { name: S.FL.share, text: "invite_share" },
            { name: S.FL.delete, text: "delete" }
        ]
        LogicButton {
            visible: Logic.has(page.screen, name)
            screen: page.screen
            name: modelData.name
            fits: !app.busy
            danger: name === S.FL.delete
            text: T.t(modelData.text)
            onClicked: name === S.FL.delete ? pageStack.push(deletes) : app.files.done(name)
        }
    }
    Waiting {
        objectName: "FL.wait"
        text: app.busy ? Logic.waitText("MOMENT") : ""
    }
    Problem { screen: page.screen }
    Para {
        kind: "hint"
        text: T.t("cbb_keeps_them")
    }
    Repeater {
        model: (page.opened.parts || []).filter(function(p) { return p.dir !== true })
        Row {
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * x
            spacing: Theme.paddingMedium

            Image {
                id: picture
                width: Theme.itemSizeSmall
                height: width
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
                sourceSize { width: width; height: width }
                // The system draws the small picture of a video, where it can.
                source: !modelData.file ? "" : /^image\//.test(modelData.type || "") ? "file://" + encodeURI(modelData.file)
                      : "image://theme/icon-m-document"
                onStatusChanged: if (status === Image.Error) source = "image://theme/icon-m-document"
            }
            Column {
                width: parent.width - picture.width - parent.spacing
                anchors.verticalCenter: parent.verticalCenter
                Label {
                    textFormat: Text.PlainText
                    width: parent.width
                    wrapMode: Text.WrapAtWordBoundaryOrAnywhere
                    maximumLineCount: 2
                    text: modelData.path || ""
                }
                Label {
                    textFormat: Text.PlainText
                    font.pixelSize: Theme.fontSizeSmall
                    color: Theme.secondaryColor
                    text: T.size(modelData.size)
                }
            }
        }
    }
    LogicButton {
        id: close
        screen: page.screen
        name: S.FL.close
        fits: !app.busy
        text: T.t("close")
        onClicked: app.files.done(name)
    }
}
