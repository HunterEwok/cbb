// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// The PIN of a YubiKey: six to eight characters, not only digits.
PasswordField {
    readonly property bool fits: text.length >= 6 && text.length <= 8

    width: parent ? parent.width : 0
    label: T.t("yubikey_pin")
    placeholderText: label
    maximumLength: 8
    inputMethodHints: Qt.ImhNoPredictiveText | Qt.ImhNoAutoUppercase
}
