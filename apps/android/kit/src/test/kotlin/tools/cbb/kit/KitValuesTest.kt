// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import kotlinx.serialization.json.JsonPrimitive
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNotEquals
import kotlin.test.assertNull
import kotlin.test.assertTrue

/**
 * The values the kit reads and hands on (Member), the keys it signs with
 * and the records' names it checks (Basics), and a blob's sealed size:
 * each as Go and the core read them.
 */
class KitValuesTest {
    @Test
    fun syncModesSayWhoSendsAndWhoTakes() {
        assertEquals(setOf("own", "shared", "receive", "send"), Member.MODES)
        assertTrue(Member.receives(null) && Member.receives("shared") && Member.receives("receive"))
        assertFalse(Member.receives("send") || Member.receives("own"))
        assertTrue(Member.sends(null) && Member.sends("shared") && Member.sends("send"))
        assertFalse(Member.sends("receive") || Member.sends("own"))
    }

    @Test
    fun kindsAndWaysReadTheirWireNames() {
        for (k in Member.Kind.entries) assertEquals(k, Member.Kind.of(k.wire))
        for (v in Member.Via.entries) assertEquals(v, Member.Via.of(v.wire))
        assertNull(Member.Kind.of("video"))
        assertNull(Member.Via.of("telepathy"))
    }

    /** A hello's device is shown, never trusted: what does not fit is dropped, and nothing left is null. */
    @Test
    fun aDeviceKeepsOnlyItsValidFields() {
        val good = Member.DeviceInfo("laptop", "14.2", "0.6.0", "aa:bb:cc:dd:ee:ff")
        assertEquals(good, good.cleaned)
        assertEquals(good, Member.DeviceInfo.fromJson(good.toJson()))
        val bad = Member.DeviceInfo("spaceship", "x".repeat(33), "0.6\u0007", "AA:BB:CC:DD:EE:FF")
        assertNull(bad.cleaned)
        assertEquals(Member.DeviceInfo(osVersion = "14"), Member.DeviceInfo("toaster", "14", "", "nope").cleaned)
        assertNull(Member.DeviceInfo.fromJson(JsonPrimitive("phone")))
        assertNull(Member.DeviceInfo.fromJson(null))
        assertTrue("watch" in Member.DeviceInfo.FORMS)
    }

    @Test
    fun aCommandsResultGoesThereAndBack() {
        val r = Member.CommandResult("c1", "refused", "the screen is locked", "dev")
        assertEquals(r, Member.CommandResult.fromJson(r.toJson()))
        assertFalse(r.done)
        assertTrue(Member.CommandResult("c2", "done").done)
        assertEquals(Member.CommandResult("", ""), Member.CommandResult.fromJson(Wire.obj()))
    }

    @Test
    fun anAttestationGoesThereAndBack() {
        val e = Member.Evidence(Member.Evidence.ANDROID, Member.Evidence.MEMBER, "tag", byteArrayOf(1, 2), listOf(byteArrayOf(3), byteArrayOf(4, 5)))
        val back = Member.Evidence.fromJson(e.toJson())
        assertEquals(e, back)
        assertEquals(e.hashCode(), back.hashCode())
        assertNotEquals(e, Member.Evidence(e.format, e.key, null, e.salt, e.chain))
        assertNotEquals(e, Member.Evidence(e.format, e.key, e.groupTag, e.salt, listOf(byteArrayOf(3))))
        assertNotEquals<Any>(e, "evidence")
        val outside = Member.Evidence.fromJson(Wire.obj("format" to Wire.str("x"), "group_tag" to Wire.str("")))
        assertNull(outside.groupTag)
        assertTrue(outside.salt.isEmpty() && outside.chain.isEmpty())
    }

    /**
     * The readers take a missing key or null as absent and refuse a value of
     * another type, as Go's encoding/json does (Wire.kt); an integer is
     * written as Go writes it, and base64 is standard with padding in its one
     * spelling.
     */
    @Test
    fun theReadersRefuseAValueOfAnotherType() {
        val o = kotlinx.serialization.json.Json.parseToJsonElement(
            """{"s":"text","n":7,"neg":-3,"z":0,"b":true,"nul":null,"o":{},"a":["AQI="],"f":1.5,"negz":-0,"bad64":"AQI","odd64":"AQJ=","nums":[1],"objs":[{}]}""",
        ) as kotlinx.serialization.json.JsonObject
        assertEquals("text", o.optString("s"))
        assertEquals(7L, o.optLong("n"))
        assertEquals(-3L, o.optLong("neg"))
        assertEquals(0L, o.optLong("z"))
        assertEquals(true, o.optBool("b"))
        for (k in listOf("missing", "nul")) {
            assertNull(o.optString(k))
            assertNull(o.optLong(k))
            assertNull(o.optBool(k))
            assertNull(o.optBytes(k))
            assertNull(o.optObject(k))
            assertNull(o.optArray(k))
            assertNull(o.optBytesList(k))
        }
        assertEquals(0, o.optObject("o")?.size)
        assertEquals(listOf(listOf<Byte>(1, 2)), o.optBytesList("a")?.map { it.toList() })
        fun refused(read: () -> Any?) = assertFailsWith<WireTypeException> { read() }.message.orEmpty()
        assertEquals("n: not a string", refused { o.optString("n") })
        assertEquals("o: not a string", refused { o.optString("o") })
        for (k in listOf("s", "f", "negz", "b", "o")) assertTrue(refused { o.optLong(k) }.endsWith("not an integer"), k)
        assertEquals("s: not a boolean", refused { o.optBool("s") })
        assertEquals("a: not a boolean", refused { o.optBool("a") })
        assertEquals("n: not a boolean", refused { o.optBool("n") })
        assertEquals("bad64: not base64", refused { o.optBytes("bad64") })
        assertEquals("odd64: not base64", refused { o.optBytes("odd64") })
        assertEquals("a: not an object", refused { o.optObject("a") })
        assertEquals("o: not an array", refused { o.optArray("o") })
        assertEquals("nums: not a string", refused { o.optBytesList("nums") })
        assertEquals("objs: not a string", refused { o.optBytesList("objs") })
        val bad = Wire.parse("""{"l":["AQ"]}""".toByteArray())!!
        assertEquals("l: not base64", refused { bad.optBytesList("l") })
        assertNull(Wire.parse("[1]".toByteArray()), "not an object")
        assertNull(Wire.parse("{".toByteArray()))
        assertNull(Wire.list(null))
        assertEquals("[\"AQ==\"]", Wire.list(listOf(byteArrayOf(1))).toString())
    }

    /** Two optional byte strings are the same when both are absent or both hold the same bytes. */
    @Test
    fun optionalBytesCompare() {
        val none: ByteArray? = null
        assertTrue(none.contentEqualsOrNull(null))
        assertFalse(none.contentEqualsOrNull(byteArrayOf(1)))
        assertFalse(byteArrayOf(1).contentEqualsOrNull(null))
        assertTrue(byteArrayOf(1).contentEqualsOrNull(byteArrayOf(1)))
        assertFalse(byteArrayOf(1).contentEqualsOrNull(byteArrayOf(2)))
    }

    /** An attestation differs from another in any of its fields. */
    @Test
    fun anAttestationDiffersInEachField() {
        val e = Member.Evidence(Member.Evidence.ANDROID, Member.Evidence.MEMBER, "tag", byteArrayOf(1), listOf(byteArrayOf(3)))
        assertNotEquals(e, Member.Evidence(Member.Evidence.MEMBER, e.key, e.groupTag, e.salt, e.chain))
        assertNotEquals(e, Member.Evidence(e.format, "other", e.groupTag, e.salt, e.chain))
        assertNotEquals(e, Member.Evidence(e.format, e.key, e.groupTag, byteArrayOf(2), e.chain))
        assertNotEquals(e, Member.Evidence(e.format, e.key, e.groupTag, e.salt, listOf(byteArrayOf(4))))
        assertEquals(e, Member.Evidence(e.format, e.key, e.groupTag, byteArrayOf(1), listOf(byteArrayOf(3))))
    }

    @Test
    fun aSoftwareKeySignsAndItsSignaturesCheck() {
        val k = SoftwareSigner()
        val data = "data".toByteArray()
        val spki = k.publicKeyDER
        // The key signs a digest as the engine asks (Engine.Host.sign), and the signature checks.
        val v = java.security.Signature.getInstance("SHA256withECDSA").apply { initVerify(k.keyPair.public); update(data) }
        assertTrue(v.verify(k.signDigest(sha256(data))))
        val w = java.security.Signature.getInstance("SHA256withECDSA").apply { initVerify(k.keyPair.public); update(data) }
        assertTrue(w.verify(k.signature(data)))
        val other = object : CertificateSigner {
            override val publicKeyDER = spki
            override fun signature(data: ByteArray) = k.signature(data)
        }
        assertFailsWith<UnsupportedOperationException> { other.signDigest(ByteArray(32)) }
        assertEquals("00ff", byteArrayOf(0, -1).toHex())
    }

    @Test
    fun recordsNamesAndKeyLevels() {
        assertTrue(Records.isDeviceID("0123456789abcdef0123456789abcdef"))
        assertFalse(Records.isDeviceID("0123456789ABCDEF0123456789ABCDEF"))
        assertFalse(Records.isDeviceID(null))
        assertTrue(Records.validName("Pixel"))
        assertFalse(Records.validName("a\u0001"))
        assertFalse(Records.validName("x".repeat(65)))
        assertFalse(Records.validName(null))
        assertFalse(Records.levelAllows(Records.LEVEL_FILES, Records.ROOTLESS, true))
        assertTrue(Records.levelAllows(Records.PROVEN, Records.PROVEN, false))
        assertTrue(Records.levelAllows(Records.LEVEL_FILES, Records.FILE, true))
        assertFalse(Records.levelAllows(Records.LEVEL_FILES, Records.FILE, false))
        assertFalse(Records.levelAllows(Records.HARDWARE, Records.FILE, true))
        assertTrue(Records.levelAllows(Records.HARDWARE, Records.HARDWARE, false))
        assertFalse(Records.levelAllows(Records.PROVEN, Records.HARDWARE, false))
        assertEquals(listOf(Records.PROVEN, Records.HARDWARE, Records.LEVEL_FILES), Records.KEY_LEVELS)
    }

    @Test
    fun aBlobsSizeCountsItsSealedSegments() {
        assertEquals(0, Blob.sizeOf(0))
        assertEquals(Blob.SEALED_SEGMENT, Blob.sizeOf(1))
        assertEquals(Blob.SEALED_SEGMENT, Blob.sizeOf(Blob.SEGMENT.toLong()))
        assertEquals(2 * Blob.SEALED_SEGMENT, Blob.sizeOf(Blob.SEGMENT + 1L))
    }
}
