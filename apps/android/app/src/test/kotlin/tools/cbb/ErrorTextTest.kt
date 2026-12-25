// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.Error
import org.junit.Assert.assertEquals
import org.junit.Test
import tools.cbb.kit.Engine

/** An engine's error shows in the app's own words by its code (docs/api.md, "Errors and logs"). */
class ErrorTextTest {
    private fun text(code: String, kind: Error.Kind) =
        AppModel.summary(Engine.Failure(Error(code = code, kind = kind, message = "no")))

    @Test
    fun whatCbbDoesNotDoYetIsNoRefusal() {
        assertEquals(R.string.error_not_yet, text("bus/not_built", Error.Kind.REFUSED))
        assertEquals(R.string.error_not_yet, text("engine/not_written", Error.Kind.REFUSED))
        assertEquals(R.string.error_unavailable_here, text("engine/unavailable", Error.Kind.UNAVAILABLE))
        assertEquals(R.string.error_group_refused, text("group/refused", Error.Kind.REFUSED))
        assertEquals(R.string.error_generic, text("group/unheard", Error.Kind.REFUSED))
    }

    /** Every error of a device that joins has its own words. */
    @Test
    fun aDeviceThatJoins() {
        val codes = listOf(
            "not_code", "newer", "digits", "own_code", "group_code", "digits_wrong", "digits_late", "digits_tried", "wrong_digits",
            "refused", "lost", "late", "tried", "not_saved", "unfinished", "no_network",
        )
        val texts = codes.map { text("join/$it", Error.Kind.FAILED) }
        assertEquals(codes.size, (texts - R.string.error_generic).toSet().size)
        assertEquals(R.string.error_not_finished, text("process/closed", Error.Kind.FAILED))
    }

    @Test
    fun codesWithTheirOwnWords() {
        assertEquals(R.string.error_device_not_connected, text("commands/not_done", Error.Kind.FAILED))
        assertEquals(R.string.error_too_long, text("clip/too_long", Error.Kind.REFUSED))
        assertEquals(R.string.error_over_limit, text("clip/over_limit", Error.Kind.REFUSED))
        assertEquals(R.string.error_unsent, text("clip/unsent", Error.Kind.FAILED))
        assertEquals(R.string.error_no_files, text("clip/no_files", Error.Kind.REFUSED))
        assertEquals(R.string.error_saved_newer, text("records/newer", Error.Kind.REFUSED))
        assertEquals(R.string.why_key_lost_t, text("records/key_lost", Error.Kind.REFUSED))
        assertEquals(R.string.error_saved_damaged, text("records/damaged", Error.Kind.FAILED))
        assertEquals(R.string.error_saved_damaged, text("bus/broken_record", Error.Kind.BUG))
        assertEquals(R.string.error_storage_full, text("records/full", Error.Kind.FAILED))
        assertEquals(R.string.why_group_older_t, text("records/older", Error.Kind.REFUSED))
        assertEquals(R.string.error_group_full, text("group/settings_full", Error.Kind.REFUSED))
        assertEquals(R.string.error_admins_full, text("rights/admins", Error.Kind.REFUSED))
        assertEquals(R.string.error_in_group, text("group/already", Error.Kind.REFUSED))
        assertEquals(R.string.error_group_closed, text("group/closed", Error.Kind.REFUSED))
        assertEquals(R.string.error_unfinished, text("group/unfinished", Error.Kind.FAILED))
        assertEquals(R.string.why_not_in_group_t, text("group/none", Error.Kind.REFUSED))
        assertEquals(R.string.error_consent, text("away/consent", Error.Kind.REFUSED))
    }
}
