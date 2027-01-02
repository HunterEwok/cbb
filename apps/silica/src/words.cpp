// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

#include "words.h"

#include "text.h"

#include <QRegularExpression>

namespace {

struct Named
{
    const char *code;
    const char *name;
};

const Named byCode[] = {
    // The group moves to this device, or is made on it.
    {"move/host", QT_TRID_NOOP("device_groups_main_device")},
    {"move/key", QT_TRID_NOOP("recovery_key_does")},
    {"move/used", QT_TRID_NOOP("recovery_key_moved")},
    {"move/same_key", QT_TRID_NOOP("same_recovery_key")},
    {"move/removed", QT_TRID_NOOP("device_removed_group")},
    {"move/other", QT_TRID_NOOP("device_cannot_take")},
    {"move/damaged", QT_TRID_NOOP("copy_group_damaged")},
    {"move/changed", QT_TRID_NOOP("group_changed_look")},
    {"process/stale", QT_TRID_NOOP("changed_meanwhile_look")},
    {"move/no_copy", QT_TRID_NOOP("copy_group_found")},
    {"move/going", QT_TRID_NOOP("group_moving_device")},
    {"move/interrupted", QT_TRID_NOOP("interrupted_group_did")},
    {"create/interrupted", QT_TRID_NOOP("interrupted_group_made")},
    {"recovery/sheet", QT_TRID_NOOP("recovery_key_cbb")},
    {"recovery/no_card", QT_TRID_NOOP("yubikey_plug_none")},
    // A device joins.
    {"join/not_code", QT_TRID_NOOP("join_not_code")},
    {"join/newer", QT_TRID_NOOP("join_newer")},
    {"join/digits", QT_TRID_NOOP("join_no_digits")},
    {"join/own_code", QT_TRID_NOOP("join_own_code")},
    {"join/group_code", QT_TRID_NOOP("join_group_code")},
    {"join/watch", QT_TRID_NOOP("only_iphone_watch")},
    {"join/watch_main", QT_TRID_NOOP("only_main_device")},
    {"join/digits_wrong", QT_TRID_NOOP("join_digits_wrong")},
    {"join/digits_late", QT_TRID_NOOP("join_digits_late")},
    {"join/digits_tried", QT_TRID_NOOP("join_digits_tried")},
    {"join/wrong_digits", QT_TRID_NOOP("join_wrong_digits")},
    {"join/refused", QT_TRID_NOOP("join_refused")},
    {"join/lost", QT_TRID_NOOP("join_lost")},
    {"join/no_answer", QT_TRID_NOOP("join_no_answer")},
    {"join/late", QT_TRID_NOOP("join_late")},
    {"join/tried", QT_TRID_NOOP("join_tried")},
    {"join/not_saved", QT_TRID_NOOP("join_not_saved")},
    {"join/unfinished", QT_TRID_NOOP("join_unfinished")},
    {"join/strange_network", QT_TRID_NOOP("computer_network_none")},
    {"join/no_network", QT_TRID_NOOP("join_no_network")},
    {"join/not_invite", QT_TRID_NOOP("error_invite_not")},
    {"join/invite_over", QT_TRID_NOOP("join_invite_over")},
    {"join/invite_late", QT_TRID_NOOP("join_invite_late")},
    {"join/invite_used", QT_TRID_NOOP("join_invite_used")},
    {"join/invite_refused", QT_TRID_NOOP("join_invite_refused")},
    {"join/invite_ended", QT_TRID_NOOP("join_invite_ended")},
    {"join/file", QT_TRID_NOOP("cbb_could_not_read")},
    {"join/interrupted", QT_TRID_NOOP("interrupted_begin_again")},
    {"join/carrying", QT_TRID_NOOP("main_device_still")},
    {"join/main_busy", QT_TRID_NOOP("another_device_being")},
    {"join/main_refused", QT_TRID_NOOP("person_main_device")},
    {"join/main_late", QT_TRID_NOOP("new_device_added")},
    {"join/main_away", QT_TRID_NOOP("main_device_out")},
    {"join/main_not_saved", QT_TRID_NOOP("main_device_could")},
    {"join/main_ended", QT_TRID_NOOP("request_closed_main")},
    {"join/main_old", QT_TRID_NOOP("update_cbb_main")},
    {"join/main_failed", QT_TRID_NOOP("main_device_did_not")},
    {"join/main_restarted", QT_TRID_NOOP("cbb_main_device")},
    {"join/request_over", QT_TRID_NOOP("request_over_add")},
    // The server of the group, and the internet.
    {"away/off", QT_TRID_NOOP("error_away_off")},
    {"away/not_yet", QT_TRID_NOOP("error_away_not_yet")},
    {"away/consent", QT_TRID_NOOP("error_consent")},
    {"server/another", QT_TRID_NOOP("error_server_another")},
    {"server/old_http", QT_TRID_NOOP("error_server_old_http")},
    {"server/broken", QT_TRID_NOOP("there_cbb_server")},
    {"server/unreachable", QT_TRID_NOOP("server_does_not_answer")},
    {"server/full", QT_TRID_NOOP("error_server_full")},
    {"share/full", QT_TRID_NOOP("error_server_full")},
    {"mailbox/full", QT_TRID_NOOP("error_server_full")},
    {"mailbox/busy", QT_TRID_NOOP("error_server_full")},
    {"server_link/start", QT_TRID_NOOP("link_server")},
    // A copy and files.
    {"clip/away", QT_TRID_NOOP("other_device_went")},
    {"clip/muted", QT_TRID_NOOP("why_muted_t")},
    {"clip/save", QT_TRID_NOOP("files_not_opened")},
    {"clip/too_long", QT_TRID_NOOP("error_too_long")},
    {"clip/over_limit", QT_TRID_NOOP("error_over_limit")},
    {"clip/no_files", QT_TRID_NOOP("error_no_files")},
    {"clip/gone", QT_TRID_NOOP("these_files_longer")},
    // What this device keeps, and its keys.
    {"records/newer", QT_TRID_NOOP("error_saved_newer")},
    {"records/older", QT_TRID_NOOP("why_group_older_t")},
    {"records/key", QT_TRID_NOOP("error_chip")},
    {"records/key_lost", QT_TRID_NOOP("why_key_lost_t")},
    {"records/damaged", QT_TRID_NOOP("error_saved_damaged")},
    {"bus/broken_record", QT_TRID_NOOP("error_saved_damaged")},
    {"records/full", QT_TRID_NOOP("error_storage_full")},
    {"owner/chip", QT_TRID_NOOP("error_chip")},
    {"owner/declined", QT_TRID_NOOP("error_not_confirmed_here")},
    {"owner/asking", QT_TRID_NOOP("error_owner_asking")},
    {"admins/chip_key", QT_TRID_NOOP("error_admins_chip_key")},
    // The group and its rights.
    {"commands/not_done", QT_TRID_NOOP("error_device_not_connected")},
    {"rights/not_root", QT_TRID_NOOP("error_not_root")},
    {"rights/admins", QT_TRID_NOOP("error_admins_full")},
    {"group/refused", QT_TRID_NOOP("error_group_refused")},
    {"group/already", QT_TRID_NOOP("error_in_group")},
    {"group/keys", QT_TRID_NOOP("error_group_keys")},
    {"group/settings_full", QT_TRID_NOOP("error_group_full")},
    {"group/closed", QT_TRID_NOOP("error_group_closed")},
    {"group/unfinished", QT_TRID_NOOP("error_unfinished")},
    {"group/none", QT_TRID_NOOP("why_not_in_group_t")},
    // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
    {"bus/not_built", QT_TRID_NOOP("error_not_yet")},
    {"engine/not_written", QT_TRID_NOOP("error_not_yet")},
    {"process/unknown", QT_TRID_NOOP("error_not_finished")},
    {"process/closed", QT_TRID_NOOP("error_not_finished")},
    // CBB itself.
    {"screens/panic", QT_TRID_NOOP("something_cbb_broke")},
    {"screens/bytes", QT_TRID_NOOP("something_cbb_broke")},
    {"host/unreachable", QT_TRID_NOOP("cbb_did_not_answer")},
};

// What to do about a command that a device refused, by the catalogue's word
// (docs/reference/errors.md, "Refused commands").
const Named refusals[] = {
    {"paste_off", QT_TRID_NOOP("refused_paste_off")},
    {"enter_off", QT_TRID_NOOP("refused_enter_off")},
    {"console_off", QT_TRID_NOOP("refused_console_off")},
    {"app_closed", QT_TRID_NOOP("refused_app_closed")},
    {"no_target", QT_TRID_NOOP("refused_no_target")},
    {"no_user", QT_TRID_NOOP("refused_no_target")},
    {"paste_asked", QT_TRID_NOOP("refused_paste_asked")},
    {"paste_declined", QT_TRID_NOOP("refused_paste_declined")},
    {"no_field", QT_TRID_NOOP("refused_no_field")},
    {"admin_window", QT_TRID_NOOP("refused_admin_window")},
    {"locked", QT_TRID_NOOP("refused_locked")},
    {"busy", QT_TRID_NOOP("refused_busy")},
    {"late", QT_TRID_NOOP("refused_busy")},
    {"too_many", QT_TRID_NOOP("refused_too_many")},
    {"copy_missing", QT_TRID_NOOP("refused_copy_missing")},
    {"action_off", QT_TRID_NOOP("refused_action_off")},
    {"action_missing", QT_TRID_NOOP("refused_action_missing")},
    {"action_not_for_you", QT_TRID_NOOP("refused_action_not_for_you")},
    {"action_key_in_file", QT_TRID_NOOP("refused_action_key_in_file")},
    {"no_files", QT_TRID_NOOP("refused_no_files")},
    {"too_large", QT_TRID_NOOP("refused_too_large")},
    {"no_room", QT_TRID_NOOP("refused_no_room")},
    {"sync_off", QT_TRID_NOOP("refused_sync_off")},
    {"no_command", QT_TRID_NOOP("refused_no_command")},
    {"no_answer", QT_TRID_NOOP("refused_no_answer")},
    {"empty", QT_TRID_NOOP("paste_clipboard_empty")},
    // The cancel of a mute that the device keeps.
    {"stays", QT_TRID_NOOP("refused_cancel_change")},
};

// What a YubiKey with a recovery key refused, by the words of the core's PIV
// (member/src/piv.rs and piv/recovery.rs).
const Named cards[] = {
    {"PIN is blocked", QT_TRID_NOOP("error_yubikey_blocked")},
    {"firmware 5.3", QT_TRID_NOOP("error_yubikey_old")},
    {"holds no recovery key", QT_TRID_NOOP("error_yubikey_no_key")},
    {"already holds this group's recovery key", QT_TRID_NOOP("error_yubikey_holds_one")},
    {"retired PIV slot", QT_TRID_NOOP("error_yubikey_no_free_slot")},
    {"two recovery keys", QT_TRID_NOOP("error_yubikey_two_slots")},
    {"several recovery keys", QT_TRID_NOOP("error_yubikey_two_slots")},
    {"management key", QT_TRID_NOOP("error_yubikey_management_key")},
    {"two YubiKeys", QT_TRID_NOOP("yubikey_two")},
    {"no YubiKey found", QT_TRID_NOOP("yubikey_plug_none")},
};

const QString command = QStringLiteral("command/");

template <size_t N> const char *named(const Named (&table)[N], const QString &code)
{
    for (const Named &n : table) {
        if (code == QLatin1String(n.code))
            return n.name;
    }
    return nullptr;
}

QString card(const QString &said)
{
    if (said.contains(QLatin1String("wrong PIN"))) {
        const QRegularExpressionMatch left = QRegularExpression(QStringLiteral("\\d+")).match(said.mid(said.lastIndexOf(QLatin1Char(';')) + 1));
        return Text::of("wrong_pin_tries", {left.hasMatch() ? left.captured(0) : QStringLiteral("0")});
    }
    for (const Named &n : cards) {
        if (said.contains(QLatin1String(n.code)))
            return Text::of(n.name);
    }
    return Text::of("yubikey_plug_again");
}

} // namespace

namespace Words {

QString refused(const QString &why, const QString &device)
{
    const char *name = named(refusals, why.startsWith(command) ? why.mid(command.size()) : why);
    return Text::of(name ? name : QT_TRID_NOOP("refused_other"), {device.isEmpty() ? Text::of("refused_device") : device});
}

QString of(const QVariantMap &error, const QString &device)
{
    const QString code = error.value(QStringLiteral("code")).toString();
    const QString kind = error.value(QStringLiteral("kind")).toString();
    if (code.startsWith(command))
        return refused(code, device);
    if (code == QLatin1String("recovery/card"))
        return card(error.value(QStringLiteral("message")).toString() + QLatin1Char(' ') + error.value(QStringLiteral("details")).toString());
    if (const char *name = named(byCode, code))
        return Text::of(name);
    // The rest of the server's codes: it did not answer, or not as a server.
    if (code.startsWith(QLatin1String("server/")))
        return Text::of("error_invite_no_server");
    if (code.startsWith(QLatin1String("server_link/")))
        return Text::of("link_damaged_copy");
    if (code.startsWith(QLatin1String("rights/")))
        return Text::of("error_not_admin");
    // The engine cannot do it on this phone: said as such, never as a network
    // fault.
    if (kind == QLatin1String("UNAVAILABLE"))
        return Text::of("error_unavailable_here");
    if (kind == QLatin1String("BUG"))
        return Text::of("error_broken");
    return Text::of("error_generic");
}

Failure failure(const QVariantMap &error, const QString &what, const QString &device)
{
    const QString code = error.value(QStringLiteral("code")).toString();
    const QString english = error.value(QStringLiteral("message")).toString();
    const QString more = error.value(QStringLiteral("details")).toString();
    QString details = QStringLiteral("%1: %2 (%3)").arg(what, code, error.value(QStringLiteral("kind")).toString());
    if (!english.isEmpty())
        details += QLatin1Char('\n') + english;
    if (!more.isEmpty())
        details += QLatin1Char('\n') + more;
    return Failure{of(error, device), details, code, more};
}

} // namespace Words
