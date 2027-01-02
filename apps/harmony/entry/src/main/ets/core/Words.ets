// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// The app's own words for an error of the engine or of the shared logic of
// the screens, by its code (docs/reference/errors.md); its message is an
// English fallback, which goes to the details.

import { cbb } from '../api/cbb';
import { t } from './Text';

const BY_CODE: Map<string, string> = new Map<string, string>([
  // The group moves to this device, or is made on it.
  ['move/host', 'device_groups_main_device'],
  ['move/key', 'recovery_key_does'],
  ['move/used', 'recovery_key_moved'],
  ['move/same_key', 'same_recovery_key'],
  ['move/removed', 'device_removed_group'],
  ['move/other', 'device_cannot_take'],
  ['move/damaged', 'copy_group_damaged'],
  ['move/changed', 'group_changed_look'],
  ['process/stale', 'changed_meanwhile_look'],
  ['move/no_copy', 'copy_group_found'],
  ['move/going', 'group_moving_device'],
  ['move/interrupted', 'interrupted_group_did'],
  ['create/interrupted', 'interrupted_group_made'],
  ['recovery/sheet', 'recovery_key_cbb'],
  ['recovery/no_card', 'yubikey_held_phone'],
  ['recovery/no_nfc', 'device_cannot_read'],
  // A device joins.
  ['join/not_code', 'join_not_code'],
  ['join/newer', 'join_newer'],
  ['join/digits', 'join_no_digits'],
  ['join/own_code', 'join_own_code'],
  ['join/group_code', 'join_group_code'],
  ['join/watch', 'only_iphone_watch'],
  ['join/watch_main', 'only_main_device'],
  ['join/digits_wrong', 'join_digits_wrong'],
  ['join/digits_late', 'join_digits_late'],
  ['join/digits_tried', 'join_digits_tried'],
  ['join/wrong_digits', 'join_wrong_digits'],
  ['join/refused', 'join_refused'],
  ['join/lost', 'join_lost'],
  ['join/no_answer', 'join_no_answer'],
  ['join/late', 'join_late'],
  ['join/tried', 'join_tried'],
  ['join/not_saved', 'join_not_saved'],
  ['join/unfinished', 'join_unfinished'],
  ['join/strange_network', 'computer_network_none'],
  ['join/no_network', 'join_no_network'],
  ['join/not_invite', 'error_invite_not'],
  ['join/invite_over', 'join_invite_over'],
  ['join/invite_late', 'join_invite_late'],
  ['join/invite_used', 'join_invite_used'],
  ['join/invite_refused', 'join_invite_refused'],
  ['join/invite_ended', 'join_invite_ended'],
  ['join/file', 'cbb_could_not_read'],
  ['join/interrupted', 'interrupted_begin_again'],
  ['join/carrying', 'main_device_still'],
  ['join/main_busy', 'another_device_being'],
  ['join/main_refused', 'person_main_device'],
  ['join/main_late', 'new_device_added'],
  ['join/main_away', 'main_device_out'],
  ['join/main_not_saved', 'main_device_could'],
  ['join/main_ended', 'request_closed_main'],
  ['join/main_old', 'update_cbb_main'],
  ['join/main_failed', 'main_device_did_not'],
  ['join/main_restarted', 'cbb_main_device'],
  ['join/request_over', 'request_over_add'],
  // The server of the group, and the internet.
  ['away/off', 'error_away_off'],
  ['away/not_yet', 'error_away_not_yet'],
  ['away/consent', 'error_consent'],
  ['server/another', 'error_server_another'],
  ['server/old_http', 'error_server_old_http'],
  ['server/broken', 'there_cbb_server'],
  ['server/unreachable', 'server_does_not_answer'],
  ['server/full', 'error_server_full'],
  ['share/full', 'error_server_full'],
  ['mailbox/full', 'error_server_full'],
  ['mailbox/busy', 'error_server_full'],
  ['server_link/start', 'link_server'],
  // A copy and files.
  ['clip/away', 'other_device_went'],
  ['clip/muted', 'why_muted_t'],
  ['clip/save', 'files_not_opened'],
  ['clip/too_long', 'error_too_long'],
  ['clip/over_limit', 'error_over_limit'],
  ['clip/no_files', 'error_no_files'],
  ['clip/gone', 'these_files_longer'],
  // What this device keeps, and its keys.
  ['records/newer', 'error_saved_newer'],
  ['records/older', 'why_group_older_t'],
  ['records/key', 'error_chip'],
  ['records/key_lost', 'why_key_lost_t'],
  ['records/damaged', 'error_saved_damaged'],
  ['bus/broken_record', 'error_saved_damaged'],
  ['records/full', 'error_storage_full'],
  ['owner/chip', 'error_chip'],
  ['owner/declined', 'error_not_confirmed_here'],
  ['owner/asking', 'error_owner_asking'],
  ['admins/chip_key', 'error_admins_chip_key'],
  // The group and its rights.
  ['commands/not_done', 'error_device_not_connected'],
  ['rights/not_root', 'error_not_root'],
  ['rights/admins', 'error_admins_full'],
  ['group/refused', 'error_group_refused'],
  ['group/already', 'error_in_group'],
  ['group/keys', 'error_group_keys'],
  ['group/settings_full', 'error_group_full'],
  ['group/closed', 'error_group_closed'],
  ['group/unfinished', 'error_unfinished'],
  ['group/none', 'why_not_in_group_t'],
  // Not built on the bus, or not written in CBB (docs/bus.md, "Not built").
  ['bus/not_built', 'error_not_yet'],
  ['engine/not_written', 'error_not_yet'],
  ['process/unknown', 'error_not_finished'],
  ['process/closed', 'error_not_finished'],
  // CBB itself.
  ['screens/panic', 'something_cbb_broke'],
  ['screens/bytes', 'something_cbb_broke'],
  ['host/unreachable', 'cbb_did_not_answer']
]);

// What to do about a command that a device refused, by the catalogue's word
// (docs/reference/errors.md, "Refused commands").
const REFUSED: Map<string, string> = new Map<string, string>([
  ['paste_off', 'refused_paste_off'],
  ['enter_off', 'refused_enter_off'],
  ['console_off', 'refused_console_off'],
  ['app_closed', 'refused_app_closed'],
  ['no_target', 'refused_no_target'],
  ['no_user', 'refused_no_target'],
  ['paste_asked', 'refused_paste_asked'],
  ['paste_declined', 'refused_paste_declined'],
  ['no_field', 'refused_no_field'],
  ['admin_window', 'refused_admin_window'],
  ['locked', 'refused_locked'],
  ['busy', 'refused_busy'],
  ['late', 'refused_busy'],
  ['too_many', 'refused_too_many'],
  ['copy_missing', 'refused_copy_missing'],
  ['action_off', 'refused_action_off'],
  ['action_missing', 'refused_action_missing'],
  ['action_not_for_you', 'refused_action_not_for_you'],
  ['action_key_in_file', 'refused_action_key_in_file'],
  ['no_files', 'refused_no_files'],
  ['too_large', 'refused_too_large'],
  ['no_room', 'refused_no_room'],
  ['sync_off', 'refused_sync_off'],
  ['no_command', 'refused_no_command'],
  ['no_answer', 'refused_no_answer'],
  ['empty', 'paste_clipboard_empty'],
  // The cancel of a mute that the device keeps.
  ['stays', 'refused_cancel_change']
]);

const COMMAND: string = 'command/';

// The words for a command that the device with this name refused, or did not
// answer; why is the code with or without its "command/".
export function refusedWords(why: string, device: string): string {
  const word = why.startsWith(COMMAND) ? why.substring(COMMAND.length) : why;
  return t(REFUSED.get(word) ?? 'refused_other', device.length > 0 ? device : t('refused_device'));
}

// What a YubiKey with a recovery key refused, by the words of the core's PIV
// (member/src/piv.rs and piv/recovery.rs).
export function cardWords(said: string): string {
  if (said.includes('wrong PIN')) {
    const left = said.substring(said.lastIndexOf(';') + 1).match(/\d+/);
    return t('wrong_pin_tries', left === null ? '0' : left[0]);
  }
  if (said.includes('PIN is blocked')) {
    return t('error_yubikey_blocked');
  }
  if (said.includes('firmware 5.3')) {
    return t('error_yubikey_old');
  }
  if (said.includes('holds no recovery key')) {
    return t('error_yubikey_no_key');
  }
  if (said.includes('already holds this group\'s recovery key')) {
    return t('error_yubikey_holds_one');
  }
  if (said.includes('retired PIV slot')) {
    return t('error_yubikey_no_free_slot');
  }
  if (said.includes('two recovery keys') || said.includes('several recovery keys')) {
    return t('error_yubikey_two_slots');
  }
  if (said.includes('management key')) {
    return t('error_yubikey_management_key');
  }
  return t('yubikey_did_not_answer');
}

// The app's words for the error; device is the name of the other device that
// it is about, if it is about one.
export function wordsOf(e: cbb.api.v1.IError, device: string = ''): string {
  const code = e.code ?? '';
  if (code.startsWith(COMMAND)) {
    return refusedWords(code, device);
  }
  if (code === 'recovery/card') {
    return cardWords(e.message ?? '');
  }
  const own = BY_CODE.get(code);
  if (own !== undefined) {
    return t(own);
  }
  // The rest of the server's codes: it did not answer, or not as a server.
  if (code.startsWith('server/')) {
    return t('error_invite_no_server');
  }
  if (code.startsWith('server_link/')) {
    return t('link_damaged_copy');
  }
  if (code.startsWith('rights/')) {
    return t('error_not_admin');
  }
  // The engine cannot do it on this phone: said as such, never as a network
  // fault.
  if (e.kind === cbb.api.v1.Error.Kind.UNAVAILABLE) {
    return t('error_unavailable_here');
  }
  if (e.kind === cbb.api.v1.Error.Kind.BUG) {
    return t('error_broken');
  }
  return t('error_generic');
}
