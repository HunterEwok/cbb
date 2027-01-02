// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "text.js" as T

// The recovery key that the person gives: the sheet's QR code, its text, or a
// YubiKey. Nothing of it stays in the fields once the logic has it.
Column {
    id: form
    property var page
    property var screen
    // The buttons that take it.
    property string sheet
    property string card
    property bool byCard: false
    readonly property bool can: Logic.can(screen, sheet)

    signal given(string button, var what)

    width: parent ? parent.width : 0
    spacing: parent ? parent.spacing : 0
    onVisibleChanged: clear()

    function clear() {
        typed.text = ""
        pin.text = ""
    }
    function giveText() {
        var text = typed.text
        clear()
        form.given(form.sheet, { sheet: { text: text } })
    }
    function giveCard() {
        var text = pin.text
        clear()
        form.given(form.card, { card: { pin: text } })
    }

    PinField {
        id: pin
        objectName: "MV.pin"
        visible: form.byCard
        enabled: Logic.can(form.screen, form.card)
        EnterKey.enabled: fits && enabled
        EnterKey.onClicked: form.giveCard()
    }
    LogicButton {
        visible: form.byCard
        screen: form.screen
        name: form.card
        fits: pin.fits
        text: T.t("use_yubikey")
        onClicked: form.giveCard()
    }
    Para {
        kind: "hint"
        visible: form.byCard
        text: T.t("yubikey_plug_in")
    }

    Scanner {
        visible: !form.byCard
        page: form.page
        able: form.can
        onFound: form.given(form.sheet, { sheet: { qr: code } })
    }
    CodeArea {
        id: typed
        objectName: "MV.field"
        visible: !form.byCard
        enabled: form.can
        hint: T.t("change_root_key_text")
    }
    LogicButton {
        visible: !form.byCard
        screen: form.screen
        name: form.sheet
        fits: typed.text.trim() !== ""
        text: T.t("join_notice_go")
        onClicked: form.giveText()
    }
    Para {
        kind: "hint"
        visible: !form.byCard
        text: T.t("change_root_key_hint")
    }
    WideButton {
        objectName: "MV.other"
        enabled: form.can
        text: T.t(form.byCard ? "use_sheet_instead" : "yubikey_open")
        onClicked: {
            form.clear()
            form.byCard = !form.byCard
        }
    }
}
