// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    property int status: PageStatus.Inactive
    property bool backNavigation: true
    property bool forwardNavigation: false
    property bool canNavigateForward: forwardNavigation
    property bool showNavigationIndicator: true
    property int allowedOrientations: 15
    property var pageContainer
    property bool isPortrait: height >= width
    visible: status !== PageStatus.Inactive
    anchors.fill: parent
}
