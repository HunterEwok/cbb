// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0

// Where a code, a link or a key is typed or pasted as it is.
TextArea {
    property string hint

    width: parent ? parent.width : 0
    label: hint
    placeholderText: hint
    font.family: "monospace"
    inputMethodHints: Qt.ImhNoAutoUppercase | Qt.ImhNoPredictiveText | Qt.ImhUrlCharactersOnly
}
