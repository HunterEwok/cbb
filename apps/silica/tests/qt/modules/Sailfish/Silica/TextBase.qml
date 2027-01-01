// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

// What the fields have in common.
FocusScope {
    id: field
    property alias text: input.text
    property alias font: input.font
    property alias inputMethodHints: input.inputMethodHints
    property alias readOnly: input.readOnly
    property string label
    property string placeholderText
    property string description
    property bool hideLabelOnEmptyField: true
    property bool labelVisible: true
    property bool errorHighlight: false
    property color color: Theme.primaryColor
    property bool softwareInputPanelEnabled: true
    property int maximumLength: 32767
    property bool secret: false
    signal clicked(var mouse)
    implicitHeight: Theme.itemSizeMedium
    implicitWidth: 300
    TextInput {
        id: input
        focus: true
        x: Theme.horizontalPageMargin
        width: parent.width - 2 * x
        color: field.color
        maximumLength: field.maximumLength
        echoMode: field.secret ? TextInput.Password : TextInput.Normal
        font.pixelSize: Theme.fontSizeMedium
    }
    Label {
        y: 40
        x: Theme.horizontalPageMargin
        font.pixelSize: Theme.fontSizeExtraSmall
        color: Theme.secondaryColor
        text: input.text === "" ? field.placeholderText : field.label
    }
}
