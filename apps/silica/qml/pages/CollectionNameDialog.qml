// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// A collection's name: a new collection of devices, or a new name for
// collection.
Dialog {
    id: dialog
    objectName: "collection.yes"
    property var devices: []
    property string collection: ""
    property string name: ""

    canAccept: field.text.trim() !== "" && field.text.trim() !== dialog.name

    Column {
        width: parent.width
        DialogHeader {
            acceptText: dialog.collection === "" ? T.t("done") : T.t("device_rename")
            title: dialog.collection === "" ? T.t("collection_new") : T.t("arrange_rename")
        }
        TextField {
            id: field
            objectName: "collection.name"
            width: parent.width
            focus: true
            label: T.t("device_name")
            placeholderText: T.t("collection_name_hint")
            text: dialog.name
            // A name has at most 64 bytes (docs/apps.md); the core refuses a longer one.
            maximumLength: 64
            EnterKey.enabled: dialog.canAccept
            EnterKey.onClicked: dialog.accept()
        }
    }

    onAccepted: app.member.arrange(dialog.collection === ""
                                   ? { "new": { name: field.text.trim(), devices: dialog.devices } }
                                   : { rename: { collection: dialog.collection, name: field.text.trim() } })
}
