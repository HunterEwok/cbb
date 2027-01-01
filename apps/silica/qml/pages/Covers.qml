// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6
import Sailfish.Silica 1.0
import "logic.js" as Logic
import "screens.js" as S

// The pages over the whole app, each while its state says so (src/flows.h,
// src/filedesk.h): a device that joins (AD, IN, JN and JI), a group being made
// (CR) or moved (MV), its server (SV), the files that are open (FL) and those
// that ask for their device (SF), the questions of leaving (LV) and of sync
// over the internet (HM8), a bug report, and the PIN over them all. The page
// stack takes one change at a time, and none while the app is off the screen:
// what is wanted waits for it.
Item {
    id: covers
    property var stack
    // What the PIN dialog asks, undefined while it asks nothing.
    property var pin
    property int pins: 0
    // The pages on the stack now, in the order of want: {key, page, left}, and
    // over, when the state let go of it since.
    property var shown: []
    // The keys of those that the person answered or went back from: they do not
    // come again before the state let them go.
    property var gone: []

    readonly property var want: {
        var all = [], flows = app.flows
        if (flows.linked.screen !== undefined)
            all.push({ key: "linked", url: "JoinNoticeDialog.qml", given: {}, left: function() { flows.dropLinked() } })
        if (flows.joins.screen !== undefined)
            all.push({ key: flows.joins.screen, url: "JoiningPage.qml", given: { name: flows.joins.screen }, left: function() { flows.leaveJoining() } })
        // Over it, as a phone without a group that adds a device makes the
        // group first.
        if (flows.newKey.modules !== undefined)
            all.push({ key: "CR.key", url: "RecoveryPage.qml", given: { name: S.CR.screen } })
        else if (flows.creates)
            all.push({ key: S.CR.screen, url: "CreatePage.qml", given: {}, left: function() { flows.leaveCreate() } })
        if (flows.movedKey.modules !== undefined)
            all.push({ key: "MV.key", url: "RecoveryPage.qml", given: { name: S.MV.screen } })
        else if (flows.moves)
            all.push({ key: S.MV.screen, url: "MovePage.qml", given: {}, left: function() { flows.leaveMove() } })
        if (flows.server)
            all.push({ key: S.SV.screen, url: "ServerPage.qml", given: {}, left: function() { flows.leaveServer() } })
        var send = app.screens.SF
        if (send && send.send && send.send.step === "CHOOSE")
            all.push({ key: S.SF.screen, url: "SendPage.qml", given: {} })
        if (app.files.opened.length > 0)
            all.push({ key: S.FL.screen, url: "OpenedPage.qml", given: {}, left: function() { app.files.done(S.FL.close) } })
        var home = app.screens.HM
        if (home && home.home && home.home.asks)
            all.push({ key: S.HM.agree, url: "InternetDialog.qml", given: {} })
        if (flows.leaves !== "")
            all.push({ key: S.LV.screen + flows.leaves + flows.leaveButton(), url: "LeaveDialog.qml", given: {} })
        if (app.bugs.asking)
            all.push({ key: "bug", url: "BugDialog.qml", given: {} })
        if (covers.pin !== undefined)
            all.push({ key: "pin" + covers.pins, url: "PinDialog.qml", given: covers.pin })
        return all
    }

    onWantChanged: {
        gone = gone.filter(function(key) { return want.some(function(w) { return w.key === key }) })
        for (var i = 0; i < shown.length; i++)
            if (!want.some(function(w) { return w.key === shown[i].key }))
                shown[i].over = true
        soon.restart()
    }

    // The group is over on this phone, and with it every page that stands over
    // the first one, which is the start now.
    readonly property bool home: app.flows.home
    property bool over: false
    onHomeChanged: {
        over = !home
        soon.restart()
    }
    function start() {
        over = false
        shown = []
        var first = stack.currentPage
        while (stack.previousPage(first))
            first = stack.previousPage(first)
        if (first !== stack.currentPage)
            stack.pop(first)
        return soon.restart()
    }

    // The state changes in the middle of the work of a page, so the stack
    // follows after it.
    Timer {
        id: soon
        interval: 1
        onTriggered: covers.follow()
    }

    function stands(page) {
        return stack.find(function(p) { return p === page }) !== null
    }

    function follow() {
        if (!stack || stack.busy || Qt.application.state !== Qt.ApplicationActive)
            return
        if (over)
            return start()
        // The person read the notice already, and wants none.
        if (app.flows.linked.screen !== undefined && app.tipClosed("join_notice"))
            return app.flows.joinLinked()
        // What the person went back from is left first, and changes the state.
        for (var i = 0; i < shown.length; i++) {
            var one = shown[i]
            if (stands(one.page)) {
                one.over = !want.some(function(w) { return w.key === one.key })
                continue
            }
            shown = shown.slice(0, i).concat(shown.slice(i + 1))
            // What is asked for a second time is a new question.
            if (!one.over && want.some(function(w) { return w.key === one.key })) {
                gone = gone.concat([one.key])
                if (one.left)
                    one.left()
            }
            return soon.restart()
        }
        var now = want.filter(function(w) { return gone.indexOf(w.key) < 0 })
        var same = 0
        while (same < shown.length && same < now.length && shown[same].key === now[same].key)
            same++
        if (same < shown.length) {
            var under = stack.previousPage(shown[same].page)
            shown = shown.slice(0, same)
            stack.pop(under)
            return soon.restart()
        }
        if (same < now.length) {
            var next = now[same]
            var page = stack.push(Qt.resolvedUrl(next.url), next.given)
            shown = shown.concat([{ key: next.key, page: page, left: next.left, over: false }])
            return soon.restart()
        }
    }

    function askPin(fresh, triesLeft, reason) {
        pins++
        covers.reason = reason
        pin = { fresh: fresh, triesLeft: triesLeft, reason: reason, answered: function() { covers.pin = undefined } }
    }

    Connections {
        target: app
        onPinNeeded: covers.askPin(fresh, -1, reason)
        onPinRefused: {
            if (!locked && triesLeft >= 0)
                covers.askPin(false, triesLeft, covers.reason)
        }
    }
    // Why the PIN was asked last, for the next try.
    property string reason

    Connections {
        target: Qt.application
        onStateChanged: soon.restart()
    }
    Connections {
        target: covers.stack || null
        onBusyChanged: soon.restart()
    }
}
