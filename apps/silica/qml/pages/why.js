// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

.pragma library
.import "text.js" as T

// The words of the screen WH (docs/scenario.md): the core decides the reasons,
// and the app only says each code.

function named(d) {
    return d ? d.name || d.id || "" : ""
}

// The devices that it is about.
function about(r) {
    return (r.devices || []).map(named)
}

// What is wrong; names is the list of those devices (App::listed).
function title(r, names) {
    var value = r.value || "", device = named(r.device)
    var until = r.untilMs > 0 ? T.dayAndTime(r.untilMs) : ""
    switch (r.code) {
    case "not_in_group": return T.t("why_not_in_group_t")
    case "removed": return T.t("why_removed_t")
    case "group_closed": return T.t("why_group_closed_t")
    case "key_copied": return T.t("why_key_copied_t")
    case "behind": return T.t("why_behind_t")
    case "sync_off": return until === "" ? T.t("why_sync_off_t") : T.t("why_sync_off_until_t", until)
    case "away_off": return T.t("why_away_off_t")
    case "new_network": return T.t("why_new_network_t")
    case "clock_off": return T.t("why_clock_off_t")
    case "no_proof": return T.t("why_no_proof_t", value)
    case "not_met": return T.t("why_not_met_t", value)
    case "host_silent": return device === "" ? T.t("why_host_silent_unknown_t") : T.t("why_host_silent_t", device)
    case "broken": return T.t("why_broken_t")
    case "key_lost": return T.t("why_key_lost_t")
    case "damaged": return T.t("why_damaged_t")
    case "disk_full": return T.t("why_disk_full_t")
    case "alone": return T.t("why_alone_t")
    case "muted": return until === "" ? T.t("why_muted_t") : T.t("why_muted_until_t", until)
    case "group_older": return T.t("why_group_older_t")
    case "newer": return T.t("why_newer_t")
    case "devices_offline": return T.t("why_devices_offline_t", names)
    case "devices_sync_off": return T.t("why_devices_sync_off_t", names)
    case "devices_muted": return T.t("why_devices_muted_t", names)
    case "update": return T.t("why_update_t", value)
    case "nothing_here": return T.t("why_nothing_here_t")
    // Without an address it is the project's own.
    case "server": return value === "" ? T.t("cbbtools_does_not_answer") : T.t("groups_server_does", value)
    default: return r.code || ""
    }
}

// What to do, "" when there is nothing to do.
function action(r) {
    switch (r.code) {
    case "not_in_group":
    case "removed": return T.t("why_not_in_group_d")
    case "group_closed": return T.t("why_group_closed_d")
    case "key_copied":
    case "behind": return T.t("why_behind_d")
    case "sync_off": return T.t("why_sync_off_d")
    case "away_off": return T.t("turn_internet_switch")
    case "new_network": return T.t("why_new_network_d")
    case "clock_off": return T.t("why_clock_off_d")
    case "no_proof": return T.t("why_no_proof_d")
    case "not_met": return T.t("why_not_met_d")
    case "host_silent": return T.t("why_host_silent_d")
    case "broken": return T.t("why_broken_d")
    case "damaged":
    case "key_lost": return T.t("why_key_lost_d")
    case "disk_full": return T.t("why_disk_full_d")
    case "alone": return T.t("why_alone_d")
    case "muted": return T.t("why_muted_d")
    case "group_older": return T.t("why_group_older_d")
    case "newer": return T.t("why_newer_d")
    case "nothing_here": return T.t("why_nothing_here_d")
    case "server": return T.t("local_network_devices")
    default: return ""
    }
}
