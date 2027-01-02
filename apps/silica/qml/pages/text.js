// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

.pragma library

// The app's words, by their names in apps/l10n, as Text::of in C++: each app
// has the same names, so a text is fixed for all of them at once.

// The text of this name in the person's language, with the other arguments in
// its places %1, %2 and so on; in one pass, as a device's name may hold a "%1"
// too.
function t(name) {
    var given = arguments
    return qsTrId(name).replace(/%([1-9])/g, function(place, n) {
        return Number(n) < given.length ? String(given[Number(n)]) : place
    })
}

// A day and a time, and a time alone, as the person's language writes them.
// 1 is Locale.ShortFormat, a name that a library has not.
function dayAndTime(ms) {
    return new Date(ms).toLocaleString(Qt.locale(), 1)
}
function time(ms) {
    return new Date(ms).toLocaleTimeString(Qt.locale(), 1)
}

// The address of a page of cbb.tools in the app's language.
function site(page) {
    var mine = Qt.locale().name.split("_")[0]
    return "https://cbb.tools/" + (["zh", "es", "ru", "ar", "sw", "he", "hi"].indexOf(mine) < 0 ? "en" : mine) + "/" + page
}

// A size in the largest unit that it fills, with one digit after the point
// where it is not whole.
function size(bytes) {
    var units = ["unit_bytes", "unit_kilobytes", "unit_megabytes", "unit_gigabytes", "unit_terabytes"]
    var n = bytes || 0, i = 0
    // 1,023.95 would show as 1,024.
    while (n >= 1023.95 && i < units.length - 1) {
        n /= 1024
        i++
    }
    var tenths = Math.round(n * 10) / 10
    return t(units[i], Number(tenths).toLocaleString(Qt.locale(), "f", tenths % 1 === 0 ? 0 : 1))
}
