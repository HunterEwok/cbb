// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The state between the phone and the watch as a value, and the themes both draw with. */
class WatchStateValuesTest {
    /** A phone app that sends no sync (one before it) reads as none; one that sends it is read. */
    @Test
    fun syncMayBeMissing() {
        val old = WatchState.decode("""{"hasGroup":true}""".toByteArray())!!
        assertNull(old.sync)
        val now = WatchState.decode("""{"hasGroup":true,"sync":true}""".toByteArray())!!
        assertEquals(true, now.sync)
        assertNull(WatchState.decode("""{"hasGroup":true,"sync":null}""".toByteArray())!!.sync)
        val on = WatchState(hasGroup = true, sync = true)
        assertEquals(on, WatchState.decode(on.encode()))
        // A device without its lists has none.
        val bare = WatchState.decode("""{"devices":[{"id":"a","name":"pi","collection":null}]}""".toByteArray())!!
        assertEquals(listOf(WatchState.Device("a", "pi", "other", false)), bare.devices)
    }

    /** A theme is found by its name, an unknown one is the first; the glass and the wash are lighter in the dark. */
    @Test
    fun themesAndTheirWashes() {
        val first = Tokens.themes.first()
        assertEquals(first, themeNamed("no such theme"))
        val last = Tokens.themes.last()
        assertEquals(last, themeNamed(last.name))
        assertEquals(0.78f, first.dark.glass.alpha, 0.01f)
        assertEquals(0.86f, first.light.glass.alpha, 0.01f)
        assertEquals(0.16f, first.dark.soft.alpha, 0.01f)
        assertEquals(0.10f, first.light.soft.alpha, 0.01f)
        assertTrue(first.dark.dark && !first.light.dark)
    }
}
