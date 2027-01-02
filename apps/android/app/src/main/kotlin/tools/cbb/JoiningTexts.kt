// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.Error

/**
 * What the app says when a device does not join, by the code of the engine or
 * of the shared logic. Null for a code of something else.
 */
internal fun joiningText(e: Error): Words? = when (val code = e.code) {
    "join/not_code" -> Words(R.string.join_not_code)
    "join/newer" -> Words(R.string.join_newer)
    "join/digits" -> Words(R.string.join_no_digits)
    "join/own_code" -> Words(R.string.join_own_code)
    "join/group_code" -> Words(R.string.join_group_code)
    "join/watch" -> Words(R.string.only_iphone_watch)
    "join/watch_main" -> Words(R.string.only_main_device)
    "join/digits_wrong" -> Words(R.string.join_digits_wrong)
    "join/digits_late" -> Words(R.string.join_digits_late)
    "join/digits_tried" -> Words(R.string.join_digits_tried)
    "join/wrong_digits" -> Words(R.string.join_wrong_digits)
    "join/refused" -> Words(R.string.join_refused)
    "join/invite_over" -> Words(R.string.join_invite_over)
    "join/invite_late" -> Words(R.string.join_invite_late)
    "join/invite_used" -> Words(R.string.join_invite_used)
    "join/invite_refused" -> Words(R.string.join_invite_refused)
    "join/invite_ended" -> Words(R.string.join_invite_ended)
    "away/off" -> Words(R.string.error_away_off)
    "away/not_yet" -> Words(R.string.error_away_not_yet)
    "server/another" -> Words(R.string.error_server_another)
    "server/old_http" -> Words(R.string.error_server_old_http)
    "server/full", "share/full", "mailbox/full", "mailbox/busy" -> Words(R.string.error_server_full)
    "join/lost" -> Words(R.string.join_lost)
    "join/no_answer" -> Words(R.string.join_no_answer)
    "join/late" -> Words(R.string.join_late)
    "join/tried" -> Words(R.string.join_tried)
    "join/not_saved" -> Words(R.string.join_not_saved)
    "join/unfinished" -> Words(R.string.join_unfinished)
    "join/strange_network" -> Words(R.string.computer_network_none)
    "join/no_network" -> Words(R.string.join_no_network)
    "join/not_invite" -> Words(R.string.invitation_not_one)
    "join/file" -> Words(R.string.cbb_could_not_read)
    "join/interrupted" -> Words(R.string.interrupted_begin_again)
    "join/carrying" -> Words(R.string.main_device_still)
    "join/main_busy" -> Words(R.string.another_device_being)
    "join/main_refused" -> Words(R.string.person_main_device)
    "join/main_late" -> Words(R.string.new_device_added)
    "join/main_away" -> Words(R.string.main_device_out)
    "join/main_not_saved" -> Words(R.string.main_device_could)
    "join/main_ended" -> Words(R.string.request_closed_main)
    "join/main_old" -> Words(R.string.update_cbb_main)
    "join/main_failed" -> Words(R.string.main_device_did_not)
    "join/main_restarted" -> Words(R.string.cbb_main_device)
    "join/request_over" -> Words(R.string.request_over_add)
    else -> if (code.startsWith("server/")) Words(R.string.error_server_unreachable) else null
}
