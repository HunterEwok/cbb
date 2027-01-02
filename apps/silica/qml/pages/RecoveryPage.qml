// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The recovery key that a new group has or a move made, shown once
// (docs/apps.md, "Recovery key"). It first offers where to save it: "Write on
// a sheet" shows the sheet, its QR code and text, which saves as a PDF in
// Documents; "Write to YubiKey" asks the YubiKey's PIN, and the core seals the
// key into the card in the phone's USB port (docs/protocol.md, "The recovery
// key on a YubiKey"). Both are allowed. Leaving without either asks first.
// Afterwards the phone has no copy.
OverPage {
    id: page
    // The screen that it is part of, CR or MV.
    property string name
    property var screen: app.screens[name] || { name: name }
    property var key: moves ? app.flows.movedKey : app.flows.newKey
    readonly property bool moves: name === S.MV.screen
    readonly property bool idle: !busy && !screen.wait
    property bool onSheet: false
    property bool sheetSeen: false
    property string savedAt
    property bool sealed: false
    property bool busy: false

    // The page goes by its buttons, which ask when nothing was saved.
    stays: true
    title: T.t("recovery_save_title")

    function close(kept) {
        if (!idle)
            return
        if (moves)
            app.flows.movedKeyDone(kept)
        else
            app.flows.newKeyDone(kept)
    }
    // The person goes on, and is asked first unless the key is surely kept.
    function leave() {
        if (!idle)
            return
        if (sealed || savedAt !== "")
            close(true)
        else
            pageStack.push(sheetSeen ? kept : unsaved)
    }

    Connections {
        target: app.flows
        onSealed: {
            page.busy = false
            if (ok)
                page.sealed = true
        }
    }

    Component {
        id: pinAsked
        AskDialog {
            objectName: page.name + ".seal"
            title: T.t("yubikey_write")
            body: T.t("yubikey_plug_in")
            yes: T.t("join_notice_go")
            able: pin.fits
            onAccepted: {
                var text = pin.text
                pin.text = ""
                page.busy = true
                if (page.moves)
                    app.flows.sealMovedKey(text)
                else
                    app.flows.sealNewKey(text)
            }
            PinField {
                id: pin
                objectName: page.name + ".pin"
                focus: true
            }
        }
    }
    Component {
        id: kept
        AskDialog {
            objectName: page.name + ".kept"
            title: T.t("recovery_done_title")
            body: T.t("recovery_done_body")
            yes: T.t("recovery_kept")
            no: T.t("back")
            onAccepted: page.close(true)
        }
    }
    Component {
        id: unsaved
        AskDialog {
            objectName: page.name + ".unsaved"
            title: T.t("recovery_unsaved_title")
            body: T.t("recovery_unsaved_body")
            yes: T.t("recovery_leave_unsaved")
            no: T.t("back")
            onAccepted: page.close(false)
        }
    }

    // Where to keep it.
    Para {
        visible: !page.onSheet && page.moves && !page.sealed
        text: T.t("groups_new_recovery")
    }
    Para {
        kind: "hint"
        visible: !page.onSheet
        text: T.t("recovery_save_body")
    }
    WideButton {
        objectName: page.name + ".sheet"
        visible: !page.onSheet
        text: T.t("recovery_write_sheet")
        onClicked: {
            page.onSheet = true
            page.sheetSeen = true
        }
    }
    WideButton {
        objectName: page.name + ".yubikey"
        visible: !page.onSheet
        enabled: page.idle && !page.sealed
        text: T.t("yubikey_write")
        onClicked: pageStack.push(pinAsked)
    }
    Waits {
        screen: page.screen
        visible: !page.onSheet && text !== ""
    }
    Problem {
        screen: page.screen
        visible: !page.onSheet && !page.screen.wait && text !== ""
    }
    Para {
        visible: !page.onSheet && page.sealed
        text: T.t("yubikey_sealed")
    }
    WideButton {
        objectName: page.name + ".done"
        visible: !page.onSheet
        enabled: page.idle
        text: T.t("done")
        onClicked: page.leave()
    }
    LogicButton {
        visible: !page.onSheet && page.moves
        screen: page.screen
        name: S.MV.cancel
        text: T.t("cancel")
        onClicked: app.flows.leaveMove()
    }

    // The sheet.
    Para {
        kind: "hint"
        visible: page.onSheet
        text: T.t("recovery_write_down")
    }
    QrCode {
        visible: page.onSheet && count > 0
        modules: page.key.modules || []
        what: T.t("recovery_qr")
    }
    Para {
        objectName: page.name + ".text"
        visible: page.onSheet
        middle: true
        font.family: "monospace"
        text: (page.key.text || []).join("\n")
    }
    Para {
        kind: "hint"
        visible: page.onSheet
        text: T.t("recovery_page_keep")
    }
    Para {
        kind: "hint"
        visible: page.onSheet
        text: T.t("recovery_page_how")
    }
    WideButton {
        objectName: page.name + ".file"
        visible: page.onSheet
        text: T.t("sheet_save_pdf")
        onClicked: {
            var at = app.saveSheet(page.key)
            if (at !== "")
                page.savedAt = at
        }
    }
    Para {
        visible: page.onSheet && page.savedAt !== ""
        text: T.t("sheet_saved_as", page.savedAt)
    }
    Para {
        kind: "hint"
        visible: page.onSheet
        text: T.t("recovery_file_warning")
    }
    Note { visible: page.onSheet && app.failed }
    WideButton {
        objectName: page.name + ".back"
        visible: page.onSheet
        text: T.t("back")
        onClicked: page.onSheet = false
    }
}
