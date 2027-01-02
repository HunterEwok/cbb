// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

pragma Singleton
import QtQuick 2.6

// QML reaches the system's clipboard only by way of a field.
QtObject {
    property string text
    readonly property bool hasText: text !== ""
    property var field: TextEdit {}
    onTextChanged: {
        field.text = text
        field.selectAll()
        field.copy()
    }
}
