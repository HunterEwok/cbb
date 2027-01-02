// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S
import "text.js" as T

// The questions of LV (docs/scenario.md): this phone leaves the group, or ends
// it for every device as its main one; and why the last yes did nothing. The
// shared logic says which question it is (docs/screens.md). It keeps the one
// that it came with.
AskDialog {
    id: dialog
    property var screen: app.screens.LV || {}
    property bool failed: app.flows.leaves === "failed"
    property string button

    readonly property var leave: screen.leave || {}

    // What leaving without closing means, by paragraph. The recovery key comes
    // first, unless nobody kept one.
    function behind() {
        var said = [T.t("leave_behind_key")]
        if (leave.recovery)
            said.push(T.t("leave_behind_recovery"))
        said.push(T.t("leave_behind_text", app.listed(leave.others)))
        return said.join("\n\n")
    }

    Component.onCompleted: {
        failed = failed
        screen = screen
        button = failed || !screen.buttons || screen.buttons.length === 0 ? "" : screen.buttons[0].name
    }

    objectName: failed ? "LV.seen" : button
    able: failed || Logic.can(screen, button)
    title: failed ? T.t(leave.step === "CLOSE" ? "group_not_closed_yet" : "device_did_not_leave")
         : leave.step === "CLOSE" ? T.t("close_group_question")
         : leave.step === "BEHIND" ? T.t("leave_behind_title")
         : T.t("leave_question")
    body: failed ? ""
        : leave.step === "CLOSE" ? T.t("close_group_text", app.listed(leave.others))
        : leave.step === "BEHIND" ? behind()
        : T.t(leave.closed ? "leave_closed_text" : "leave_text")
    yes: failed ? T.t("root_changed_ok")
       : leave.step === "CLOSE" ? T.t("close_group")
       : leave.step === "BEHIND" ? T.t("leave_behind")
       : T.t(leave.step === "LEAVE" && !leave.closed ? "leave" : "settings_leave")
    onAccepted: failed ? app.flows.leaveAsked() : app.flows.leave(button)
    onRejected: app.flows.leaveAsked()

    Problem { screen: dialog.failed ? dialog.screen : undefined }
}
