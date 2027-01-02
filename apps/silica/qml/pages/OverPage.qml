// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// A page that lies over the app while its state says so (Covers.qml): its
// title and what is on it, in a column. Going back leaves it, unless stays.
Page {
    property string title
    property bool stays: false
    default property alias content: column.data

    backNavigation: !stays
    showNavigationIndicator: !stays

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            spacing: Theme.paddingLarge

            PageHeader {
                title: parent.parent.parent.parent.title
                wrapMode: Text.Wrap
            }
        }
        VerticalScrollDecorator {}
    }
}
