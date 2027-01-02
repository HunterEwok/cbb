// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "text.js" as T

// The admin PIN, which confirms what the person pressed and opens the key of
// the group owner (docs/apps.md, "The admin PIN on Aurora"): the phone's TEE checks it and locks the key after seven wrong
// ones. fresh: no PIN yet, so the user chooses one and types it twice.
Dialog {
    id: dialog
    objectName: "pin.yes"
    property bool fresh: false
    // After a wrong PIN: the tries left, as the token and the app counted
    // them; 0 when some are used but how many is not known.
    property int triesLeft: -1
    // Why the PIN is asked, when the app says.
    property string reason: ""
    // Runs once the person answered.
    property var answered: function() {}
    readonly property int minLength: 4
    // A PIN chosen now passes the rule: six digits or more, none easy to guess.
    readonly property bool allowed: !fresh || app.pinAllowed(pin.text)

    canAccept: pin.text.length >= minLength && allowed && (!fresh || again.text === pin.text)

    onAccepted: {
        answered()
        app.enterPin(pin.text)
        clear()
    }
    onRejected: {
        answered()
        app.cancelPin()
        clear()
    }

    // The fields forget the PIN once it went to the app, which wipes its
    // own bytes of it after the TEE took them.
    function clear() {
        pin.text = ""
        again.text = ""
    }

    Column {
        width: parent.width
        spacing: Theme.paddingMedium

        DialogHeader {
            title: dialog.fresh ? T.t("pin_choose") : T.t("pin_title")
            acceptText: dialog.fresh ? T.t("pin_set") : T.t("pin_confirm")
        }
        PasswordField {
            id: pin
            objectName: "pin.field"
            width: parent.width
            label: T.t("pin_field")
            placeholderText: label
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            focus: true
            EnterKey.enabled: dialog.fresh ? dialog.allowed : dialog.canAccept
            EnterKey.onClicked: dialog.fresh ? again.forceActiveFocus() : dialog.accept()
        }
        PasswordField {
            id: again
            objectName: "pin.again"
            visible: dialog.fresh
            width: parent.width
            label: T.t("pin_again")
            placeholderText: label
            inputMethodHints: Qt.ImhDigitsOnly | Qt.ImhNoPredictiveText
            EnterKey.enabled: dialog.canAccept
            EnterKey.onClicked: dialog.accept()
        }
        Label {
            textFormat: Text.PlainText
            visible: dialog.fresh && pin.text.length > 0 && !dialog.allowed
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.errorColor
            text: T.t("pin_rule")
        }
        Label {
            textFormat: Text.PlainText
            visible: dialog.reason !== ""
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.highlightColor
            text: dialog.reason
        }
        Label {
            textFormat: Text.PlainText
            visible: dialog.triesLeft >= 0
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            color: Theme.errorColor
            text: dialog.triesLeft === 1
                  ? T.t("pin_last_try")
                  : dialog.triesLeft === 0
                  ? T.t("pin_some_used")
                  : T.t("pin_tries", dialog.triesLeft)
        }
        Label {
            textFormat: Text.PlainText
            x: Theme.horizontalPageMargin
            width: parent.width - 2 * Theme.horizontalPageMargin
            wrapMode: Text.Wrap
            font.pixelSize: Theme.fontSizeSmall
            color: Theme.secondaryHighlightColor
            text: dialog.fresh
                  ? T.t("pin_about_new")
                  : T.t("pin_about")
        }
    }
}
