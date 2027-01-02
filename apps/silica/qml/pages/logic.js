// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

.pragma library
.import "text.js" as T

// What the pages read of a screen of the shared logic (docs/screens.md), a map
// of its message (src/screens.h).

// The button with this name, or undefined.
function button(screen, name) {
    var buttons = (screen || {}).buttons || []
    for (var i = 0; i < buttons.length; i++)
        if (buttons[i].name === name)
            return buttons[i]
    return undefined
}

function has(screen, name) {
    return button(screen, name) !== undefined
}

function can(screen, name) {
    var b = button(screen, name)
    return b !== undefined && b.can === true
}

// What the screen waits for, "" for nothing.
function waits(screen) {
    return screen && screen.wait ? screen.wait.what : ""
}

// The same in words that fit every screen.
function waitText(what) {
    switch (what) {
    case "": return ""
    case "COPY": return T.t("looking_copy_group")
    case "CARD": return T.t("keep_yubikey_plugged")
    case "ENGINE": return T.t("cbb_does_not_answer")
    case "MOVE": return T.t("making_device_main")
    default: return T.t("busy")
    }
}
