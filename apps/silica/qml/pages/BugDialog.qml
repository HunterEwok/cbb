// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// The bug report's question in release mode (docs/core-api.md, "Bug
// reports"): "Oops, something broke", Allow and Cancel, "Always allow"
// after the user allowed twice, and a small "Technical details" link that
// shows the report as it would go.
Dialog {
    objectName: "bug.yes"
    property alias always: alwaysSwitch.checked

    onAccepted: app.bugs.allow(always)
    onRejected: app.bugs.cancel()

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            DialogHeader {
                title: T.t("bug_title")
                acceptText: T.t("bug_allow")
                cancelText: T.t("cancel")
            }
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                color: Theme.highlightColor
                text: T.t("bug_text")
            }
            Label {
                textFormat: Text.PlainText
                visible: app.bugs.fixedIn !== ""
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.Wrap
                text: T.t("bug_fixed_in", app.bugs.fixedIn)
            }
            TextSwitch {
                id: alwaysSwitch
                objectName: "bug.always"
                visible: app.bugs.offerAlways
                text: T.t("bug_always")
            }
            BackgroundItem {
                id: detailsLink
                objectName: "bug.details"
                property bool open: false
                width: parent.width
                height: Theme.itemSizeExtraSmall
                onClicked: open = !open
                Label {
                    textFormat: Text.PlainText
                    x: Theme.horizontalPageMargin
                    anchors.verticalCenter: parent.verticalCenter
                    font.pixelSize: Theme.fontSizeExtraSmall
                    color: Theme.secondaryHighlightColor
                    text: T.t("bug_details")
                }
            }
            Label {
                textFormat: Text.PlainText
                visible: detailsLink.open
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * Theme.horizontalPageMargin
                wrapMode: Text.WrapAnywhere
                font.family: "monospace"
                font.pixelSize: Theme.fontSizeTiny
                color: Theme.secondaryColor
                text: app.bugs.report
            }
        }
        VerticalScrollDecorator {}
    }
}
