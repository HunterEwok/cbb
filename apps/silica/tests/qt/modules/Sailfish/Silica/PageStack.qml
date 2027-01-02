// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

import QtQuick 2.6

// The stack of pages: as on a phone, it takes one change at a time, and is busy
// until the page is there.
Item {
    id: stack
    property int depth: 0
    property var currentPage: null
    property bool busy: false
    property bool acceptAnimationRunning: false
    property var pages: []
    property var going: []

    Timer {
        id: moving
        interval: 20
        onTriggered: stack.settle()
    }

    function settle() {
        moving.stop()
        for (var i = 0; i < going.length; i++) {
            going[i].status = PageStatus.Inactive
            going[i].destroy()
        }
        going = []
        for (i = 0; i < pages.length - 1; i++)
            pages[i].status = PageStatus.Inactive
        if (currentPage)
            currentPage.status = PageStatus.Active
        busy = false
    }
    function completeAnimation() {
        if (busy)
            settle()
    }
    function changed() {
        var before = currentPage
        pages = pages.slice()
        depth = pages.length
        currentPage = depth > 0 ? pages[depth - 1] : null
        if (before && before !== currentPage)
            before.status = PageStatus.Deactivating
        if (currentPage)
            currentPage.status = PageStatus.Activating
        busy = true
        moving.restart()
    }
    function make(what, given) {
        if (Array.isArray(what))
            return what.map(function(w) { return make(w, given) })[what.length - 1]
        if (typeof what === "object" && what.status !== undefined && what.errorString === undefined)
            return what
        var component = what.createObject ? what : Qt.createComponent(what)
        if (component.status === Component.Error) {
            console.error("PageStack: " + component.errorString())
            return null
        }
        var page = component.createObject(stack, given || {})
        if (page) {
            page.parent = stack
            page.pageContainer = stack
        }
        return page
    }

    function push(what, given, operation) {
        if (busy) {
            console.warn("PageStack: cannot push while operation is in progress")
            return null
        }
        var page = make(what, given)
        if (!page)
            return null
        pages.push(page)
        changed()
        if (typeof page.opened === "function")
            page.opened()
        return page
    }
    function replace(what, given, operation) {
        if (busy) {
            console.warn("PageStack: cannot replace while operation is in progress")
            return null
        }
        var page = make(what, given)
        if (!page)
            return null
        going = going.concat(pages.splice(pages.length - 1, 1))
        pages.push(page)
        changed()
        return page
    }
    // Takes off the pages over this one, or the top one.
    function pop(to, operation) {
        if (busy) {
            console.warn("PageStack: cannot pop while operation is in progress")
            return null
        }
        var at = to ? pages.indexOf(to) : pages.length - 2
        if (at < 0 || at === pages.length - 1)
            return null
        var off = pages.splice(at + 1)
        going = going.concat(off)
        changed()
        // A dialog that the person went back from, or that goes from under them.
        for (var i = 0; i < off.length; i++) {
            if (off[i].rejected && off[i].result === 0) {
                off[i].result = 2
                off[i].rejected()
                off[i].done()
            }
        }
        return currentPage
    }
    // An accepted dialog goes.
    function leave(dialog) {
        pop(previousPage(dialog))
    }
    function find(matches) {
        for (var i = pages.length - 1; i >= 0; i--)
            if (matches(pages[i]))
                return pages[i]
        return null
    }
    function previousPage(page) {
        var at = pages.indexOf(page || currentPage)
        return at > 0 ? pages[at - 1] : null
    }
}
