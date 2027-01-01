// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "arrange.js" as Arrange
import "devices.js" as Devices
import "text.js" as T

// Every change of the arrangement for one tile, which a long press opens
// (docs/apps.md, "Collections and the order of the tiles"): the moves in
// its level, into and out of a collection, and on a collection its name
// and ungrouping. Nothing leaves the phone.
Page {
    id: page
    property var item          // an item of Member::tiles
    property var level         // the items of its level
    property int index
    property var view          // the whole view, for its collections
    property string inCollection: "" // the collection it is in

    function apply(op) {
        if (op !== null)
            app.member.arrange(op)
        pageStack.pop()
    }

    SilicaListView {
        anchors.fill: parent
        header: PageHeader {
            title: page.item.kind === "device" ? Devices.name(page.item.device) : page.item.name
            description: T.t("arrange_title")
        }
        model: ListModel { id: actions }
        delegate: ListItem {
            objectName: "arrange." + model.action + (model.collection ? "." + model.collection : "")
            visible: model.shown
            contentHeight: model.shown ? Theme.itemSizeSmall : 0
            Label {
                textFormat: Text.PlainText
                x: Theme.horizontalPageMargin
                width: parent.width - 2 * x
                anchors.verticalCenter: parent.verticalCenter
                text: model.label
                color: highlighted ? Theme.highlightColor : Theme.primaryColor
                truncationMode: TruncationMode.Fade
            }
            onClicked: page.act(model.action, model.collection)
        }
        VerticalScrollDecorator {}
    }

    function act(action, collection) {
        var id = page.item.kind === "device" ? page.item.device.id : ""
        switch (action) {
        case "start": case "earlier": case "later": case "end":
            apply(Arrange.move(page.level, page.index, action))
            break
        case "into":
            apply({ into: { device: id, collection: collection } })
            break
        case "new":
            pageStack.replace(Qt.resolvedUrl("CollectionNameDialog.qml"), { devices: [id] })
            break
        case "out":
            apply({ out: { device: id } })
            break
        case "rename":
            pageStack.replace(Qt.resolvedUrl("CollectionNameDialog.qml"),
                              { collection: page.item.id, name: page.item.name })
            break
        case "ungroup":
            apply({ ungroup: { collection: page.item.id } })
            break
        }
    }

    Component.onCompleted: {
        var last = page.level.length - 1
        function add(action, label, shown, collection) {
            actions.append({ action: action, label: label, shown: shown, collection: collection || "" })
        }
        add("start", T.t("arrange_start"), page.index > 0)
        add("earlier", T.t("arrange_earlier"), page.index > 0)
        add("later", T.t("arrange_later"), page.index < last)
        add("end", T.t("arrange_end"), page.index < last)
        if (page.item.kind === "device") {
            Arrange.collections(page.view).forEach(function(c) {
                add("into", T.t("arrange_into", c.name), c.id !== page.inCollection, c.id)
            })
            add("new", T.t("collection_new"), true)
            add("out", T.t("arrange_out"), page.inCollection !== "")
        } else {
            add("rename", T.t("arrange_rename"), true)
            add("ungroup", T.t("arrange_ungroup"), true)
        }
    }
}
