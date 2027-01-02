// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

.pragma library
.import "text.js" as T

// A notice of the screen NT (docs/scenario.md) in a sentence. refused says why
// a device did not do an action (Words::refused), name the name of a device by
// its ID.
function text(row, refused, name) {
    var n = row.notice || {}, args = n.args || {}, device = row.device || ""
    switch (n.kind) {
    case "change_arriving": return T.t("notice_change_arriving")
    case "asks_to_join": return T.t("asks_join_group", device, args.by || "")
    case "device_left": return T.t("notice_device_left", device)
    // Of an action on a device whose card is closed now.
    case "cancel_refused": return refused("stays", device)
    case "action_refused":
    case "action_no_answer":
        var code = args.code || ""
        return refused(code.indexOf("command/") === 0 ? code.substring(8) : n.kind === "action_refused" ? "" : "late", device)
    // The group moved here, and its admins added devices alone before.
    case "admins_chip_key": return T.t("error_admins_chip_key")
    case "recovery_not_saved": return T.t("groups_recovery_key")
    case "root_changed": return T.t("root_changed_body", args.name || "", args.from || "")
    case "group_conflict": return T.t("there_two_different")
    case "device_key_copied": return T.t("key_copied_another", device)
    case "refused": return T.t("device_refused_command", name(args.by || "") || args.by || "")
    // What to do with a recovery key that the person used.
    case "last_recovery_key": return T.t("keep_recovery_key")
    case "former_recovery_key":
        return (args.name !== undefined ? T.t("new_copy_group", args.name) + " " : "")
             + (args.yubikey === undefined ? T.t("recovery_key_you") : T.t("recovery_key_you_used", args.yubikey))
    default: return n.kind || ""
    }
}
