// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import java.util.Base64
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class ReleasesTest {
    /** testdata/interop/go-release.json, from Go's TestReleaseVectors: which release files a device takes. */
    @Test
    fun goRelease() {
        val v = Interop.read("go-release.json").jsonObject
        val roots = v.getValue("roots").jsonArray.map { Releases.Key.fromJson(it.jsonObject) }
        val now = v.getValue("now_ms").jsonPrimitive.long
        val cases = v.getValue("vectors").jsonArray.map { it.jsonObject }
        assertEquals(53, cases.size)
        // Every reader of release files reads up to the same size.
        assertEquals(Releases.MAX_FILE, v.getValue("max_file").jsonPrimitive.int)
        // Each case names its files by their index in files.
        val files = v.getValue("files").jsonArray.map(::rawFile)
        for (c in cases) {
            val name = c.str("name")
            val file = { k: String -> files[c.getValue(k).jsonPrimitive.int] }
            val s = c.getValue("seen").jsonObject
            val seen = Releases.Seen.fromJson(s)
            val got = runCatching { Releases.check(Tools.engine, file("keys"), file("channel"), file("release"), roots, v.str("channel"), now, seen) }
            assertEquals(c.getValue("ok").jsonPrimitive.boolean, got.isSuccess, "$name: ${got.exceptionOrNull()?.message}")
            got.getOrNull()?.let { (r, next) ->
                assertEquals(c.str("version"), r.version, name)
                assertEquals(r.version, next.version, name)
                assertEquals(r.version, Releases.named(Tools.engine, file("channel")), name)
                assertTrue(r.direct("0.5.3") && !r.direct("0.3.9"), name)
            }
        }
    }

    /** The revocation lists of the same file: which attest-status.json a root takes. */
    @Test
    fun goStatus() {
        val v = Interop.read("go-release.json").jsonObject
        val roots = v.getValue("roots").jsonArray.map { Releases.Key.fromJson(it.jsonObject) }
        val now = v.getValue("now_ms").jsonPrimitive.long
        val cases = v.getValue("status").jsonArray.map { it.jsonObject }
        assertEquals(18, cases.size)
        val files = v.getValue("files").jsonArray.map(::rawFile)
        for (c in cases) {
            val name = c.str("name")
            val file = { k: String -> files[c.getValue(k).jsonPrimitive.int] }
            val s = c.getValue("seen").jsonObject
            val seen = Releases.Seen.fromJson(s)
            val got = runCatching { Releases.checkStatus(Tools.engine, file("keys"), file("status"), roots, now, seen) }
            assertEquals(c.getValue("ok").jsonPrimitive.boolean, got.isSuccess, "$name: ${got.exceptionOrNull()?.message}")
            got.getOrNull()?.let { (st, next) ->
                assertEquals(c.getValue("revoked").jsonArray.map { it.jsonPrimitive.content }, st.androidRevoked, name)
                assertEquals(st.seq, next.statusSeq, name)
            }
        }
    }

    /** testdata/interop/go-release-vapid.json: the keys of a push service, with the key of an older one in the file or without. */
    @Test
    fun goVapid() {
        val v = Interop.read("go-release-vapid.json").jsonObject
        val roots = v.getValue("roots").jsonArray.map { Releases.Key.fromJson(it.jsonObject) }
        val cases = v.getValue("cases").jsonArray.map { it.jsonObject }
        assertEquals(10, cases.size)
        for (c in cases) {
            val name = c.str("name")
            val seen = Releases.Seen.fromJson(c.getValue("seen").jsonObject)
            val got = runCatching { Releases.vapid(Tools.engine, rawFile(c.getValue("keys")), v.str("service"), roots, v.getValue("now_ms").jsonPrimitive.long, seen) }
            assertEquals(c.getValue("ok").jsonPrimitive.boolean, got.isSuccess, "$name: ${got.exceptionOrNull()?.message}")
            got.getOrNull()?.let { (keys, next) ->
                assertEquals(c.getValue("vapid").jsonArray.map { it.jsonPrimitive.content }, keys, name)
                assertEquals(3, next.keysSeq, name)
            }
        }
    }

    /** What a device kept between checks reads with fields that are not read here, and still holds the keys.json it has seen. */
    @Test
    fun seenWithFieldsNotReadHere() {
        val kept = """{"keys_seq":7,"channel_seq":9,"version":"0.6.3","channel_keys_seq":7,"entries_seq":5,"entries_keys_seq":7}"""
        val seen = Releases.Seen.fromJson(Wire.parse(kept.toByteArray())!!)
        assertEquals(Releases.Seen(keysSeq = 7, channelSeq = 9, version = "0.6.3", channelKeysSeq = 7), seen)
    }

    /**
     * testdata/interop/go-release-envelopes.json: each release.json as it comes, its bytes passed
     * to the core as the kit fetched them, taken or refused as Go and the core's reader do.
     */
    @Test
    fun goEnvelopes() {
        val v = Interop.read("go-release-envelopes.json").jsonObject
        val roots = v.getValue("roots").jsonArray.map { Releases.Key.fromJson(it.jsonObject) }
        val now = v.getValue("now_ms").jsonPrimitive.long
        val keys = rawFile(v.getValue("keys"))
        val channel = rawFile(v.getValue("channel_file"))
        val cases = v.getValue("envelopes").jsonArray.map { it.jsonObject }
        assertEquals(61, cases.size)
        for (c in cases) {
            val name = c.str("name")
            val release = Releases.File(Base64.getDecoder().decode(c.str("release")))
            val got = runCatching { Releases.check(Tools.engine, keys, channel, release, roots, v.str("channel"), now, Releases.Seen()) }
            got.exceptionOrNull()?.let { if (it !is Releases.Refused) throw it }
            assertEquals(c.getValue("ok").jsonPrimitive.boolean, got.isSuccess, "$name: ${got.exceptionOrNull()?.message}")
        }
        // A channel file the core cannot read names nothing.
        assertNull(Releases.named(Tools.engine, Releases.File("{}".toByteArray())))
    }

    @Test
    fun compare() {
        assertEquals(1, Releases.compare("0.10.0", "0.9.0"))
        assertEquals(0, Releases.compare("0.6.0", "0.6.0"))
        assertEquals(-1, Releases.compare("0.6.0", "0.6.1"))
        assertEquals(-1, Releases.compare("v0.6.0", "0.0.0"))
        assertEquals(-1, Releases.compare("0.06.0", "0.0.0"))
        assertEquals(-1, Releases.compare("0.6.0-rc.1", "0.6.0"))
        assertEquals(-1, Releases.compare("0.6.0-rc.2", "0.6.0-rc.10"))
        assertEquals(1, Releases.compare("0.6.0-rc.1", "0.5.9"))
        assertEquals(1, Releases.compare("0.0.0", "nightly"), "a version sorts above what is none")
        assertEquals(0, Releases.compare("nightly", "latest"))
    }

    /**
     * A release's file is the one release.json names, by its size and SHA-256;
     * a release with no minimum is one step from any version, one with a
     * minimum only from that version on, and a key read from JSON with no
     * fields is empty.
     */
    @Test
    fun aReleasesFilesAndItsSteps() {
        val data = "the archive".toByteArray()
        val sum = java.security.MessageDigest.getInstance("SHA-256").digest(data).joinToString("") { "%02x".format(it) }
        val asset = Releases.Asset("cbb-linux-amd64.tar.gz", data.size.toLong(), sum, emptyList())
        val r = Releases.Release("0.7.0", "stable", "", listOf(asset), null)
        r.checkFile("cbb-linux-amd64.tar.gz", data)
        fun refused(name: String, d: ByteArray) = assertFailsWith<Releases.Refused> { r.checkFile(name, d) }.message.orEmpty()
        assertTrue(refused("cbb-plan9-amd64.tar.gz", data).contains("is not in the release"))
        assertTrue(refused("cbb-linux-amd64.tar.gz", "THE ARCHIVE".toByteArray()).contains("does not match release.json"))
        assertTrue(refused("cbb-linux-amd64.tar.gz", "the archive!".toByteArray()).contains("does not match release.json"))
        assertTrue(r.direct("0.1.0") && r.direct("dev"), "no minimum: one step from anything")
        val stepped = Releases.Release("0.7.0", "stable", "0.6.0", listOf(asset), null)
        assertTrue(stepped.direct("0.6.0") && stepped.direct("0.6.3"))
        assertFalse(stepped.direct("0.5.9"))
        assertFalse(stepped.direct("dev"), "a build that is no version takes the minimum first")
        val k = Releases.Key.fromJson(JsonObject(emptyMap()))
        assertEquals(0L, k.alg)
        assertEquals(0, k.key.size)
        assertEquals("" to "", k.name to k.use)
    }
}

/** A release file of a vectors file, which holds it as an object: its JSON text, the bytes a device fetches. */
fun rawFile(e: JsonElement): Releases.File = Releases.File(e.toString().toByteArray())
