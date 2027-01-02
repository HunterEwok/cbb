// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

.pragma library
.import "text.js" as T

// Words and icons for a device of the group (Member::device), shared by the
// tiles, the list, the device's card and the notices.

// The name of its system, "device" for firmware without one.
function system(d) {
    switch (d.os) {
    case "linux": return "Linux"
    case "windows": return "Windows"
    case "macos": return "macOS"
    case "ios": return "iOS"
    case "android": return "Android"
    case "aurora": return "Aurora OS"
    case "sailfish": return "Sailfish OS"
    case "harmonyos": return "HarmonyOS"
    case "watchos": return "watchOS"
    case "wearos": return "Wear OS"
    case undefined:
    case "": return ""
    default: return T.t("device_system_other")
    }
}

// Whether the engine lets this phone take the action on the device now.
function may(d, action) {
    return !d.self && (d.may || []).indexOf(action) >= 0
}

// Its kind, from its role and system.
function kind(d) {
    if (d.role === "phone")
        return T.t("device_kind_phone")
    if (d.role === "watch")
        return T.t("device_kind_watch")
    return T.t(d.os === "none" ? "device_kind_board" : "device_kind_computer")
}

// A theme icon for it; the tile shows its first letter when the theme has
// none.
function icon(d) {
    if (d.role === "phone")
        return "image://theme/icon-m-phone"
    if (d.role === "watch")
        return "image://theme/icon-m-watch"
    return d.os === "none" ? "image://theme/icon-m-device" : "image://theme/icon-m-computer"
}

// Where it stands, each in a word or two: this phone, the main device, an
// admin.
function marks(d) {
    var out = []
    if (d.self)
        out.push(T.t("device_mark_self"))
    if (d.root)
        out.push(T.t("device_mark_root"))
    else if (d.admin)
        out.push(T.t("device_mark_admin"))
    return out
}

function online(d) {
    return d.online === true || d.self === true
}

// Its place in the group, for its page.
function role(d) {
    return T.t(d.root && d.admin ? "device_role_root_admin" : d.root ? "device_role_root" : d.admin ? "device_role_admin"
             : d.listed === false ? "device_role_unlisted" : "device_role_member")
}

// The kind and the place of the keys that a new device says it has.
function saidKind(kind) {
    switch (kind) {
    case "COMPUTER": return T.t("device_kind_computer")
    case "PHONE": return T.t("device_kind_phone")
    case "WATCH": return T.t("device_kind_watch")
    case "SMALL": return T.t("device_kind_board")
    default: return T.t("kind_unknown")
    }
}
function saidKey(key) {
    return T.t(key === "KEY_FILES" ? "device_keys_file" : key === "KEY_HARDWARE" ? "device_keys_hardware" : "device_keys_unknown")
}

// Where its keys are, as it said when it joined.
function keys(d) {
    return T.t(d.keys === "file" ? "device_keys_file" : d.keys === "hardware" ? "device_keys_hardware"
             : d.keys === "proven" ? "device_keys_proven" : "device_keys_unknown")
}

// One line for its card: its system, its CBB version and where its keys are.
function line(d) {
    var os = d.osVersion && d.osVersion.indexOf(system(d)) === 0 ? d.osVersion : (system(d) + " " + (d.osVersion || "")).trim()
    return [os, d.version ? "CBB " + d.version : "", keys(d)].filter(function(s) { return s !== "" }).join(" · ")
}

// Its name, or the start of its ID when it has none.
function name(d) {
    return d.name ? d.name : (d.id || "").substring(0, 8)
}

// The title of a quick action: the presets in words, another by its name.
function action(id) {
    switch (id) {
    case "lock": return T.t("action_lock")
    case "sleep": return T.t("action_sleep")
    case "reboot": return T.t("action_reboot")
    case "shutdown": return T.t("action_shutdown")
    case "cancel-shutdown": return T.t("action_cancel")
    case "restart": return T.t("action_restart")
    case "keyboard-layout": return T.t("action_keyboard_layout")
    default: return id
    }
}

// How long a mute lasts: {title, ms}, 0 for until unmuted. Until tomorrow
// lasts to 8 in the morning.
function muteTimes() {
    var now = new Date(), next = new Date()
    next.setDate(next.getDate() + 1)
    next.setHours(8, 0, 0, 0)
    return [
        { title: T.t("device_mute_hour"), ms: 3600000 },
        { title: T.t("device_mute_8"), ms: 8 * 3600000 },
        { title: T.t("until_tomorrow"), ms: next.getTime() - now.getTime() },
        { title: T.t("until_i_turn"), ms: 0 }
    ]
}

// Until when a mute or a pause lasts, in a few words: the time today, the day
// and the time later; "" for until turned back on.
function until(ms) {
    if (!ms)
        return ""
    return new Date(ms).toDateString() === new Date().toDateString() ? T.time(ms) : T.dayAndTime(ms)
}
