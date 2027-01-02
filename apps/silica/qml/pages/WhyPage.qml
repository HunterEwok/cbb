// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// Why this phone does not sync, from the foot of Home.
Page {
    id: page

    SilicaFlickable {
        anchors.fill: parent
        contentHeight: column.height + Theme.paddingLarge

        Column {
            id: column
            width: parent.width
            PageHeader { title: T.t("why_screen") }
            WhySection { onOverChanged: if (over) closer.close() }
        }
        VerticalScrollDecorator {}
    }
    Closer {
        id: closer
        page: page
    }
}
