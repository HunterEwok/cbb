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
