// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// Settings: a new admin PIN, after the current one, which the TEE checks.
Dialog {
    id: dialog
    objectName: "pin.change.yes"
    readonly property int minLength: 4
    // The new PIN passes the rule: six digits or more, none easy to guess.
    readonly property bool allowed: app.pinAllowed(pin.text)

    canAccept: old.text.length >= minLength && allowed && again.text === pin.text

    onAccepted: {
        app.changePin(old.text, pin.text)
        clear()
    }
    onRejected: clear()

    // The fields forget the PINs once they went to the app, which wipes its
    // own bytes of them after the TEE took them.
    function clear() {
        old.text = ""
        pin.text = ""
        again.text = ""
    }

    Column {
        width: parent.width
        spacing: Theme.paddingMedium

        DialogHeader {
            title: T.t("pin_change")
            acceptText: T.t("pin_change_go")
        }
        PasswordField {
            id: old
            objectName: "pin.old"
            width: parent.width
            label: T.t("pin_current")
            placeholderText: label
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            focus: true
            EnterKey.onClicked: pin.forceActiveFocus()
        }
        PasswordField {
            id: pin
            objectName: "pin.field"
            width: parent.width
            label: T.t("pin_new")
            placeholderText: label
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            EnterKey.onClicked: again.forceActiveFocus()
        }
        PasswordField {
            id: again
            objectName: "pin.again"
            width: parent.width
            label: T.t("pin_new_again")
            placeholderText: label
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            EnterKey.enabled: dialog.canAccept
            EnterKey.onClicked: dialog.accept()
        }
        Label {
            textFormat: Text.PlainText
            visible: pin.text.length > 0 && !dialog.allowed
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.errorColor
            text: T.t("pin_rule")
        }
    }
}
