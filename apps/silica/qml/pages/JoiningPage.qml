// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "devices.js" as Devices
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The screens of a device that joins (docs/scenario.md): AD and IN on the
// phone that lets it in, JN and JI on the new one.
OverPage {
    id: page
    property string name
    property var screen: app.screens[name] || { name: name }
    readonly property var at: screen.joining || {}
    readonly property string step: at.step || ""
    readonly property var asks: at.asks || {}
    readonly property var code: at.code || {}
    // The button that takes a code.
    readonly property string codeButton: name === S.AD.screen ? S.AD.code : name === S.JI.screen ? S.JI.code : S.JN.code
    // The other side goes on without this phone.
    readonly property bool closes: name === S.IN.screen || at.admin === true || asks.acceptedBy !== undefined
    // The button of a screen that is over.
    readonly property string again: {
        var all = [S.AD.again, S.IN.again, S.JN.again, S.JI.again]
        for (var i = 0; i < all.length; i++)
            if (Logic.has(screen, all[i]))
                return all[i]
        return ""
    }

    title: T.t(name === S.AD.screen ? "admit_title" : name === S.IN.screen ? "main_invite" : name === S.JI.screen ? "start_invitation" : "start_join")
    // Going back is no answer to a question, and ends no invitation.
    stays: step === "ASKS" || name === S.IN.screen && step === "SHOW"

    function press(button, given) {
        app.screens.press(button, name, given || {})
    }
    function give(text) {
        press(codeButton, { code: text })
    }

    // What the screen waits for.
    function waiting() {
        var what = Logic.waits(screen)
        switch (what) {
        case "LOOKS": return T.t("join_looking")
        case "ADDS": return T.t("join_waiting_2", at.name || "")
        case "SERVER": return T.t("join_dialing")
        case "MAIN_AWAY": return T.t("open_cbb", at.main || "")
        case "MAIN_LOOKS": return T.t("looking_new_device", at.main || "")
        case "MAIN_ASKS": return at.admin && at.name ? T.t("confirm_2", at.name, at.main || "") : T.t("join_confirm")
        case "MOMENT":
            if (name === S.IN.screen && step === "WAITS")
                return T.t("invite_opening")
        }
        return Logic.waitText(what)
    }

    Loader {
        id: share
        source: "../system/Share.qml"
    }

    // TAKE: the code of the other device, by the camera first.
    Scanner {
        visible: page.step === "TAKE" && page.at.camera === true
        page: page
        first: true
        able: Logic.can(page.screen, page.codeButton)
        onFound: page.give(code)
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "TAKE"
        text: T.t(page.name === S.JI.screen ? "paste_invitations_text"
                : page.name !== S.AD.screen ? "join_on_main"
                : page.at.camera ? "add_scan_hint" : "new_device_choose")
    }

    // SHOW: this phone's own code, a new one's digits too unless they are of
    // no use any more; or the invitation that it sends.
    QrCode {
        objectName: page.name + ".qr"
        visible: page.step === "SHOW" && count > 0
        modules: page.code.modules || []
        what: T.t(page.name === S.IN.screen ? "invite_qr_label" : "join_qr_label")
    }
    Para {
        objectName: page.name + ".digits"
        readonly property string digits: page.code.digits || ""
        visible: page.step === "SHOW" && digits !== ""
        middle: true
        font.family: "monospace"
        font.pixelSize: Theme.fontSizeHuge
        text: digits.length === 8 ? digits.substring(0, 4) + " " + digits.substring(4) : digits
        Accessible.name: digits.split("").join(" ")
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "SHOW"
        text: T.t(page.name === S.IN.screen ? "new_device_open" : page.name === S.AD.screen ? "add_code_hint" : "join_code_hint")
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "SHOW" && page.code.expiresMs > 0
        text: page.name === S.IN.screen ? T.t("works_once_until", T.time(page.code.expiresMs || 0))
            : T.t("code_valid_more", Math.max(0, Math.ceil(((page.code.expiresMs || 0) - clock.now) / 60000)))

        Timer {
            id: clock
            property double now: Date.now()
            interval: 1000
            repeat: true
            running: parent.visible && Qt.application.state === Qt.ApplicationActive
            triggeredOnStart: true
            onTriggered: now = Date.now()
        }
    }
    Para {
        objectName: "IN.secret"
        middle: true
        visible: page.step === "SHOW" && page.at.secretPath === true
        text: T.t("invite_own_server")
    }
    WideButton {
        objectName: "IN.share"
        visible: page.name === S.IN.screen && page.step === "SHOW" && share.status === Loader.Ready
        text: T.t("invite_share_2")
        onClicked: share.item.text(page.code.invite || "", T.t("main_invite"))
    }
    WideButton {
        objectName: "IN.copy"
        visible: page.name === S.IN.screen && page.step === "SHOW"
        text: T.t("invite_copy")
        onClicked: Clipboard.text = page.code.invite || ""
    }

    // TAKE or SEND on an admin: the main device is who adds.
    Para {
        objectName: page.name + ".main"
        middle: true
        visible: page.step === "SEND" || page.step === "TAKE" && page.at.admin === true
        text: T.t("code_goes_confirm", page.at.main || "")
    }
    LogicButton {
        visible: page.step === "SEND"
        screen: page.screen
        name: S.AD.send
        text: T.t("send_code")
        onClicked: page.press(name)
    }

    // The camera and this phone's own code, where the other one shows.
    LogicButton {
        visible: Logic.has(page.screen, name)
        screen: page.screen
        name: page.name === S.JN.screen ? S.JN.ownCode : S.AD.ownCode
        text: T.t("show_qr")
        onClicked: page.press(name)
    }
    LogicButton {
        visible: Logic.has(page.screen, name)
        screen: page.screen
        name: page.name === S.JN.screen ? S.JN.scan : page.name === S.JI.screen ? S.JI.scan : S.AD.scan
        text: T.t("scan_qr")
        onClicked: page.press(name)
    }

    // INVITATION: the answer to one that this phone read.
    Para {
        middle: true
        font.pixelSize: Theme.fontSizeLarge
        visible: page.step === "INVITATION"
        text: T.t("invitation_title")
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "INVITATION"
        text: T.t("join_only_if")
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "INVITATION"
        text: T.t("device_syncs_through")
    }
    LogicButton {
        visible: page.step === "INVITATION"
        screen: page.screen
        name: S.JI.join
        text: T.t("invitation_join")
        onClicked: page.press(name)
    }
    LogicButton {
        visible: page.step === "INVITATION"
        screen: page.screen
        name: S.JI.decline
        text: T.t("invitation_decline")
        onClicked: page.press(name)
    }

    // ASKS: who wants to join. What the admin and the device itself say stands
    // over the buttons.
    Para {
        middle: true
        font.pixelSize: Theme.fontSizeLarge
        visible: page.step === "ASKS"
        text: T.t(page.name === S.IN.screen ? "accept" : "join_add_name_2", page.asks.name || "")
    }
    Para {
        objectName: "AD.by"
        middle: true
        visible: page.step === "ASKS" && page.asks.acceptedBy !== undefined
        text: T.t("forwarded", (page.asks.acceptedBy || {}).name || "")
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "ASKS"
        text: T.t("join_says_2", Devices.saidKind(page.asks.kind), Devices.saidKey(page.asks.key))
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "ASKS" && !!page.asks.fingerprint
        text: T.t("used_invitation_accept")
    }
    Para {
        middle: true
        font.pixelSize: Theme.fontSizeLarge
        visible: page.step === "FINGERPRINT"
        text: T.t("key_fingerprint")
    }
    Para {
        objectName: page.name + ".fingerprint"
        middle: true
        font.family: "monospace"
        font.pixelSize: Theme.fontSizeLarge
        visible: text !== "" && (page.step === "ASKS" || page.step === "FINGERPRINT")
        text: (page.step === "ASKS" ? page.asks.fingerprint : page.at.fingerprint) || ""
    }
    Para {
        kind: "hint"
        middle: true
        visible: page.step === "FINGERPRINT"
        text: T.t("whoever_invited_you")
    }
    Para {
        objectName: "AD.alone"
        middle: true
        visible: page.step === "ASKS" && page.asks.thenAlone === true && page.asks.acceptedBy !== undefined
        text: T.t("next_devices_come", (page.asks.acceptedBy || {}).name || "")
    }
    LogicButton {
        visible: page.step === "ASKS"
        screen: page.screen
        name: page.name === S.IN.screen ? S.IN.accept : S.AD.add
        text: T.t(page.name === S.IN.screen ? "accept_2" : "add")
        onClicked: page.press(name)
    }
    LogicButton {
        visible: page.step === "ASKS"
        screen: page.screen
        name: page.name === S.IN.screen ? S.IN.decline : S.AD.refuse
        text: T.t(page.name === S.IN.screen ? "invitation_decline" : page.asks.acceptedBy ? "dont_add" : "cancel")
        onClicked: page.press(name)
    }

    Problem { screen: page.screen }
    Note { visible: app.failed }
    Waiting {
        objectName: page.name + ".wait"
        text: page.waiting()
    }

    // New devices on a network of this phone do not find it; the person may
    // trust that network. As a failure, it says so already.
    Column {
        objectName: "AD.strange"
        visible: page.at.strange === true
        width: parent.width
        spacing: Theme.paddingMedium

        Para {
            middle: true
            visible: page.step === "SHOW"
            text: T.t("computer_network_none")
        }
        Para {
            kind: "hint"
            middle: true
            text: T.t("why_new_network_d")
        }
        LogicButton {
            screen: page.screen
            name: S.AD.trust
            text: T.t("trust_network")
            onClicked: page.press(name)
        }
    }

    LogicButton {
        visible: page.again !== ""
        screen: page.screen
        name: page.again
        text: T.t(page.name === S.IN.screen ? "new_invitation" : "try_again")
        onClicked: page.press(name)
    }
    LogicButton {
        visible: Logic.has(page.screen, name)
        screen: page.screen
        name: S.JN.newDigits
        text: T.t("join_new_digits")
        onClicked: page.press(name)
    }

    // The code of the other device, typed or pasted. Before a code is sent only
    // a link may bring another.
    Column {
        visible: (page.step === "TAKE" || page.step === "SHOW") && Logic.has(page.screen, page.codeButton)
        width: parent.width
        spacing: parent.spacing

        CodeArea {
            id: typed
            objectName: page.name + ".field"
            hint: T.t(page.name === S.AD.screen ? "add_code_field" : page.name === S.JI.screen ? "invitation_text" : "join_code_field")
        }
        LogicButton {
            screen: page.screen
            name: page.codeButton
            fits: typed.text.trim() !== ""
            text: T.t(page.name === S.AD.screen ? "add" : page.name === S.JI.screen ? "join_notice_go" : "invitation_join")
            onClicked: {
                var text = typed.text
                typed.text = ""
                typed.focus = false
                page.give(text)
            }
        }
        WideButton {
            objectName: "JI.file"
            visible: page.name === S.JI.screen
            enabled: Logic.can(page.screen, page.codeButton)
            text: T.t("invitation_open_file")
            onClicked: pageStack.push(Qt.resolvedUrl("../system/PickFile.qml"), {
                picked: function(file) {
                    var text = app.readInvitation(file)
                    if (text !== "")
                        page.give(text)
                }
            })
        }
    }

    // An invitation that stands goes on without the page.
    WideButton {
        objectName: "joining.close"
        visible: page.step !== "ASKS"
        text: T.t(page.closes ? "close" : "cancel")
        onClicked: app.flows.leaveJoining()
    }
}
