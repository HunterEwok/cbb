// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The messages between the phone and the watch as values: equal by their bytes, and nothing read from what is not one. */
class WatchStateValuesTest {
    private val garbage = "[1,".toByteArray()

    @Test
    fun nothingReadsFromNothing() {
        assertNull(WatchState.Ask.decode(null))
        assertNull(WatchState.Ask.decode(garbage))
        assertNull(WatchState.Signed.decode(null))
        assertNull(WatchState.Signed.decode(garbage))
        assertNull(WatchState.Answer.decode(null))
        assertNull(WatchState.Answer.decode(garbage))
        assertNull(WatchState.KeyRequest.decode(null))
        assertNull(WatchState.KeyRequest.decode(garbage))
        assertNull(WatchState.Admission.decode(null))
        assertNull(WatchState.Admission.decode(garbage))
    }

    @Test
    fun signedIsEqualByEachPart() {
        val s = WatchState.Signed(byteArrayOf(1), byteArrayOf(2), byteArrayOf(3))
        assertEquals(s, WatchState.Signed(byteArrayOf(1), byteArrayOf(2), byteArrayOf(3)))
        assertEquals(s.hashCode(), WatchState.Signed(byteArrayOf(1), byteArrayOf(9), byteArrayOf(9)).hashCode())
        assertNotEquals(s, WatchState.Signed(byteArrayOf(9), byteArrayOf(2), byteArrayOf(3)))
        assertNotEquals(s, WatchState.Signed(byteArrayOf(1), byteArrayOf(9), byteArrayOf(3)))
        assertNotEquals(s, WatchState.Signed(byteArrayOf(1), byteArrayOf(2), byteArrayOf(9)))
        assertFalse(s.equals("signed"))
    }

    @Test
    fun answerIsEqualByEachPart() {
        val a = WatchState.Answer(body = byteArrayOf(1), done = false, refused = null)
        assertEquals(a, WatchState.Answer(body = byteArrayOf(1)))
        assertEquals(WatchState.Answer(done = true), WatchState.Answer(done = true))
        assertEquals(a.hashCode(), WatchState.Answer().hashCode())
        assertNotEquals(a, WatchState.Answer(body = byteArrayOf(2)))
        assertNotEquals(a, WatchState.Answer())
        assertNotEquals(WatchState.Answer(), a)
        assertNotEquals(a, WatchState.Answer(body = byteArrayOf(1), done = true))
        assertNotEquals(a, WatchState.Answer(body = byteArrayOf(1), refused = "no"))
        assertFalse(a.equals(1))
    }

    @Test
    fun keyRequestIsEqualByEachPart() {
        val k = WatchState.KeyRequest("d", "n", byteArrayOf(1), null)
        assertEquals(k, WatchState.KeyRequest("d", "n", byteArrayOf(1), null))
        assertEquals(k.hashCode(), WatchState.KeyRequest("d").hashCode())
        assertNotEquals(k, WatchState.KeyRequest("e", "n", byteArrayOf(1), null))
        assertNotEquals(k, WatchState.KeyRequest("d", "m", byteArrayOf(1), null))
        assertNotEquals(k, WatchState.KeyRequest("d", "n", byteArrayOf(2), null))
        assertNotEquals(k, WatchState.KeyRequest("d", "n", byteArrayOf(1), "no"))
        assertFalse(k.equals("d"))
    }

    @Test
    fun admissionIsEqualByEachPart() {
        val a = WatchState.Admission("d", byteArrayOf(1), "g")
        assertEquals(a, WatchState.Admission("d", byteArrayOf(1), "g"))
        assertEquals(a.hashCode(), WatchState.Admission("d", byteArrayOf(2), "h").hashCode())
        assertNotEquals(a, WatchState.Admission("e", byteArrayOf(1), "g"))
        assertNotEquals(a, WatchState.Admission("d", byteArrayOf(2), "g"))
        assertNotEquals(a, WatchState.Admission("d", byteArrayOf(1), "h"))
        assertFalse(a.equals("d"))
    }

    /** A phone app that sends no sync or signs (one before them) reads as none; one that sends them is read. */
    @Test
    fun syncAndSignsMayBeMissing() {
        val old = WatchState.decode("""{"hasGroup":true}""".toByteArray())!!
        assertNull(old.sync)
        assertNull(old.signs)
        val now = WatchState.decode("""{"hasGroup":true,"sync":true,"signs":false,"group":"g"}""".toByteArray())!!
        assertEquals(true, now.sync)
        assertEquals(false, now.signs)
        assertEquals("g", now.group)
        assertNull(WatchState.decode("""{"hasGroup":true,"sync":null,"signs":null}""".toByteArray())!!.sync)
        val on = WatchState(hasGroup = true, sync = true, signs = true)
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
