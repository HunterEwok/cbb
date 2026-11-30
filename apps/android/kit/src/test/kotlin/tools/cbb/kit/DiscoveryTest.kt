// SPDX-License-Identifier: AGPL-3.0-only

package tools.cbb.kit

import java.io.IOException
import java.util.concurrent.atomic.AtomicInteger
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class DiscoveryTest {
    private val dev = "0123456789abcdef0123456789abcdef"

    @Test
    fun txt() {
        assertEquals(FoundMember(dev, "0011223344556677", true), Discovery.member(dev, listOf("v=1", "g=0011223344556677", "p=1")))
        // Keys without regard to case, the value after the first "=", the first of a repeated key.
        assertEquals(FoundMember(dev, "a=b", false), Discovery.member(dev, listOf("G=a=b", "g=other", "x")))
        assertNull(Discovery.member(dev, emptyList<String>())?.group)
        assertEquals(FoundMember(dev, "77"), Discovery.member(dev, mapOf("g" to "77".toByteArray(), "p" to "0".toByteArray(), "x" to null)))
        assertNull(Discovery.member("printer", listOf("g=77")))
        assertNull(Discovery.member(dev.uppercase(), listOf("g=77")))
    }

    @Test
    fun aWindowFoundByMdnsMakesTheCodeTheCoreReads() {
        val t = Discovery.windowLink("[fd00::20]:8764", "ab".repeat(32), "11".repeat(16), "123456")
        assertEquals("cbb://pair?addr=[fd00::20]:8764&fp=${"ab".repeat(32)}&i=${"11".repeat(16)}&c=123456", t)
        assertEquals("cbb://pair?addr=h%C3%A9:1&fp=f&i=i&c=1", Discovery.windowLink("hé:1", "f", "i", "1"))
        val f = assertNotNull(Discovery.member("0a".repeat(16), listOf("v=1", "g=x", "p=1", "f=${"ab".repeat(32)}", "i=${"11".repeat(16)}")))
        assertTrue(f.pairing)
        assertEquals("11".repeat(16), f.windowID)
        assertEquals("ab".repeat(32), f.fingerprint)
        val txt = Discovery.windowTXT("x", "ab".repeat(32), "11".repeat(16))
        assertEquals(f, Discovery.member("0a".repeat(16), txt.mapValues { it.value.toByteArray() }))
        assertEquals(mapOf("v" to "1", "j" to "1", "f" to "ff"), Discovery.joinerTXT("ff"))
    }
}
