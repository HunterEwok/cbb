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
        assertEquals(R.string.error_generic, text("records/newer", Error.Kind.REFUSED))
    }
}
