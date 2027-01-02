// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

Item {
    property real minimumValue: 0
    property real maximumValue: 1
    property real value: 0
    property bool indeterminate: false
    property string label
    property string valueText
    implicitHeight: Theme.itemSizeExtraSmall
    Label { x: Theme.horizontalPageMargin; text: parent.label }
}
