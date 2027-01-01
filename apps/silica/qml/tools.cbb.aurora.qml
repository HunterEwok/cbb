// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "pages"
import "cover"

ApplicationWindow {
    id: window
    initialPage: Component { MainPage {} }
    cover: Component { CoverPage {} }
    allowedOrientations: defaultAllowedOrientations
    // Pages from the right in Arabic and Hebrew (main.cpp sets the direction
    // from the language).
    LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft
    LayoutMirroring.childrenInherit: true

    Covers { stack: pageStack }

    // The notifications and the share menu, each through a module some systems
    // lack; a missing one leaves the rest of the app working.
    Loader {
        id: notifier
        source: "system/Notifier.qml"
    }
    Connections {
        target: notifier.item
        ignoreUnknownSignals: true
        onPressed: window.activate()
    }
    Loader {
        id: shareTarget
        source: "system/ShareTarget.qml"
    }
    Connections {
        target: shareTarget.item
        ignoreUnknownSignals: true
        onAsks: window.activate()
    }
    // Share of the files that came (FL4).
    Loader {
        id: share
        source: "system/Share.qml"
    }
    Connections {
        target: app.files
        onToShare: if (share.item) share.item.files(files)
    }

    // While the phone leaves, the old screen goes at once: the step and a
    // spinner cover it, and it takes no touches.
    Rectangle {
        objectName: "covering"
        anchors.fill: parent
        z: 100
        visible: app.flows.covering !== ""
        color: Theme.rgba(Theme.highlightDimmerColor, 0.95)
        MouseArea { anchors.fill: parent }
        Column {
            anchors.centerIn: parent
            spacing: Theme.paddingLarge
            BusyIndicator {
                anchors.horizontalCenter: parent.horizontalCenter
                size: BusyIndicatorSize.Large
                running: app.flows.covering !== ""
            }
            Label {
                textFormat: Text.PlainText
                anchors.horizontalCenter: parent.horizontalCenter
                text: app.flows.covering
                color: Theme.highlightColor
                font.pixelSize: Theme.fontSizeLarge
            }
        }
    }
}
