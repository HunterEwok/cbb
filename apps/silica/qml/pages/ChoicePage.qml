// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// One of some things to do: each {name, text, danger, able, pick}, or with
// next, a question before it: {page, given}.
Page {
    id: page
    property string title
    property string hint
    property var choices: []

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width

            PageHeader { title: page.title }
            Para {
                kind: "hint"
                text: page.hint
            }
            Item { width: 1; height: Theme.paddingLarge }
            Repeater {
                model: page.choices
                ActionRow {
                    objectName: modelData.name || ""
                    enabled: modelData.able !== false
                    danger: modelData.danger === true
                    text: modelData.text
                    onClicked: {
                        // A model hands on no functions: the list itself does.
                        var next = page.choices[index].next, pick = page.choices[index].pick
                        if (next) {
                            pageStack.replace(next.page, next.given || {})
                            return
                        }
                        pageStack.pop()
                        pick()
                    }
                }
            }
        }
        VerticalScrollDecorator {}
    }
}
