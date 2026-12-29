// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** A copy never goes over a newer one in the phone's clipboard, in whichever order the app hears of them. */
class BoardOrderTest {
    private var board = ""
    private val order = BoardOrder()

    private fun put(over: Long, text: String) = order.put(over) { board = text }

    /** The user copied [text], the app sent it, and [meanwhile] ran before the answer with its place. */
    private fun send(text: String, place: Long, meanwhile: () -> Unit = {}) {
        val before = order.writes
        board = text
        meanwhile()
        order.sent(place, before) { board = text }
    }

    @Test
    fun anOlderCopyStaysOut() {
        assertTrue(put(2, "newer"))
        assertFalse(put(1, "older"))
        assertEquals("newer", board)
        assertTrue("the same copy goes in again", put(2, "newer"))
    }

    @Test
    fun anOlderCopyThatComesLateDoesNotCoverTheUsersOwn() {
        send("own", 2)
        assertFalse(put(1, "from another"))
        assertEquals("own", board)
    }

    @Test
    fun theUsersOwnComesBackAfterAnOlderCopyWentOverIt() {
        send("own", 2) { put(1, "from another") }
        assertEquals("own", board)
        send("own again", 3) { put(4, "a newer one") }
        assertEquals("a newer one", board)
    }

    @Test
    fun theButtonsSwapPutsInTheOlderCopy() {
        put(1, "from another")
        send("own", 2)
        assertTrue(put(2, "from another"))
        assertEquals("from another", board)
        assertTrue(put(3, "a newer one"))
        assertFalse("the swap is over", put(2, "from another"))
    }
}
