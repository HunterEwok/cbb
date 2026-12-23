// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class WatchStateTest {
    @Test
    fun roundTrip() {
        val s = WatchState(
            hasGroup = true,
            devices = listOf(WatchState.Device("a1", "deck", "phone", true, phone = true), WatchState.Device("b2", "pi \"4\" ü", "board", false, collection = "Office")),
            away = WatchState.Away.CONNECTED,
            events = listOf("deck joined the group.", "pi was removed from the group."),
            theme = "swiss",
            details = true,
        )
        assertEquals(s, WatchState.decode(s.encode()))
        assertEquals(WatchState(), WatchState.decode(WatchState().encode()))
    }

    /** The devices in no collection first, then each collection in the phone's order. */
    @Test
    fun sections() {
        fun d(id: String, c: String? = null) = WatchState.Device(id, id, "desktop", true, collection = c)
        val s = WatchState(devices = listOf(d("a"), d("b", "Office"), d("c", "Office"), d("e"), d("f", "Home")))
        assertEquals(
            listOf(null to listOf(d("a"), d("e")), "Office" to listOf(d("b", "Office"), d("c", "Office")), "Home" to listOf(d("f", "Home"))),
            s.sections,
        )
        assertEquals(listOf(null to emptyList<WatchState.Device>()), WatchState().sections)
    }

    @Test
    fun rejectsOther() {
        assertNull(WatchState.decode("not json".toByteArray()))
        assertNull(WatchState.decode(null))
        // An away state of a later phone app reads as none.
        assertNull(WatchState.decode("""{"hasGroup":true,"away":"later"}""".toByteArray())!!.away)
    }
}
