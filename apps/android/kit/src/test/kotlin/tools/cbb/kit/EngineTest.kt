// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.ClipCurrent
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.ProcessOpen
import okio.ByteString.Companion.toByteString
import java.nio.file.Files
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import cbb.api.v1.EngineConfig
import cbb.api.v1.EngineHello
import cbb.api.v1.GroupSnapshot
import com.sun.jna.Memory
import com.sun.jna.Native
import cbb.api.v1.Event
import cbb.api.v1.Request
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class EngineTest {
    private class Quiet : Engine.Host {
        val events = mutableListOf<Event>()

        override fun event(event: Event) {
            synchronized(events) { events.add(event) }
        }

        override fun log(line: String) {}
    }

    @Test
    fun theFakeEngineAnswersTheApi() {
        val e = Engine.open(EngineConfig(fake = EngineConfig.Fake(scenario = "member"), os = "android"), Quiet())
        e.use {
            val hello = it.call(Request(engine_hello = EngineHello())).engine_hello!!
            assertEquals(Engine.API, hello.api)
            assertEquals("fake", hello.place)
            assertTrue(hello.capabilities.isNotEmpty())
            it.call(Request(clip_current = ClipCurrent()))
        }
    }

    @Test
    fun aRefusalIsAFailure() {
        val e = Engine.open(EngineConfig(fake = EngineConfig.Fake(scenario = "no_group")), Quiet())
        e.use {
            val f = assertFailsWith<Engine.Failure> { it.call(Request()) }
            assertEquals("engine/unavailable", f.code)
        }
    }

    /** An error answer says its code and message, and its details when it has them. */
    @Test
    fun aFailureSaysItsCodeMessageAndDetails() {
        val bare = Engine.Failure(cbb.api.v1.Error(code = "core/refused", message = "No."))
        assertEquals("engine: core/refused: No.", bare.toString())
        assertEquals("core/refused", bare.code)
        val full = Engine.Failure(cbb.api.v1.Error(code = "core/refused", message = "No.", details = "the key is frozen"))
        assertEquals("engine: core/refused: No.: the key is frozen", full.toString())
    }

    @Test
    fun theToolsEngineHasNoGroup() {
        val hello = Tools.engine.call(Request(engine_hello = EngineHello())).engine_hello!!
        assertFalse(hello.in_group)
        assertEquals("cpb", hello.core)
        assertFalse("group.create" in hello.capabilities, "an engine of no group's key makes no group")
    }

    /** An engine without a group takes each kind of token, and none, and asks nobody for an address. */
    @Test
    fun theEngineTakesThePushToken() {
        for (t in listOf(Push.Token.Google("token"), Push.Token.UnifiedPush("https://push.example/1", ByteArray(65) { 4 }, ByteArray(16)), null)) {
            Push.tell(Tools.engine, t)
        }
        val e = assertFailsWith<Engine.Failure> { Push.tell(Tools.engine, Push.Token.UnifiedPush("https://push.example/1", ByteArray(64), ByteArray(16))) }
        assertEquals("api/args", e.code)
    }

    /** Only what the service sends for a loud push is one (docs/wake.md). */
    @Test
    fun aPushIsLoudOrSilent() {
        assertTrue(Push.isLoud(mapOf("loud" to "1")))
        for (data in listOf(mapOf("loud" to "0"), emptyMap())) assertFalse(Push.isLoud(data))
        assertTrue(Push.isLoud(byteArrayOf(1)))
        for (m in listOf(byteArrayOf(0), byteArrayOf(), byteArrayOf(1, 1))) assertFalse(Push.isLoud(m))
    }

    /** The app calls the engine from many threads at once: each answer is the one asked for. */
    @Test
    fun manyThreadsCallAtOnce() {
        val pool = Executors.newFixedThreadPool(16)
        try {
            val calls = (1..64).map { pool.submit<Boolean> { Tools.engine.call(Request(engine_hello = EngineHello())).engine_hello?.api == Engine.API } }
            assertTrue(calls.all { it.get(60, TimeUnit.SECONDS) })
        } finally {
            pool.shutdown()
        }
    }

    /**
     * A host that keeps the keys of the group owner as the app does: it makes
     * a new key to seal, in place of the one before. The number of the key
     * goes before the bytes, whose bits it turns over, unless it [fails].
     */
    private open class Keeper : Engine.OwnerHost {
        @Volatile var fails: Exception? = null
        @Volatile private var made: Byte = 0

        /** What it sealed last; the engine wipes the bytes it got. */
        @Volatile var sealed = ByteArray(0)
        val lines = java.util.Collections.synchronizedList(ArrayList<String>())

        override fun ownerKey(open: Boolean, bytes: ByteArray): ByteArray {
            fails?.let { throw it }
            fun turned(b: ByteArray) = ByteArray(b.size) { (b[it].toInt() xor 0x5a).toByte() }
            if (!open) return (byteArrayOf(++made) + turned(bytes)).also { sealed = it.copyOf() }
            if (bytes[0] != made) throw Engine.OwnerKeyLost()
            return turned(bytes.copyOfRange(1, bytes.size))
        }

        override fun event(event: Event) {}

        override fun log(line: String) {
            lines.add(line)
        }
    }

    @Test
    fun aPhoneHearsWhatTheBusCannotDoYet() {
        val dir = Files.createTempDirectory("cbb-kit-join").toFile()
        try {
            val config = EngineConfig(
                dir = dir.path, name = "Pixel", os = "android", version = "0.7.0",
                no_mdns = true,
            )
            Engine.open(config, Quiet()).use { e ->
                val f = assertFailsWith<Engine.Failure> {
                    e.call(Request(process_open = ProcessOpen(join = ProcessOpen.Join(invite = "x"))))
                }
                assertEquals("join/not_invite", f.code)
                assertEquals("This is not an invitation of CBB.", f.error.message)
                assertFalse(e.call(Request(engine_hello = EngineHello())).engine_hello!!.in_group)
            }
        } finally {
            dir.deleteRecursively()
        }
    }

    @Test
    fun aPhoneTakesFiles() {
        val dir = Files.createTempDirectory("cbb-kit-files").toFile()
        try {
            val config = EngineConfig(dir = dir.path, name = "Pixel", os = "android", version = "0.7.0", host = Engine.PHONE, no_mdns = true)
            fun abilities(c: EngineConfig) =
                Engine.open(c, Quiet()).use { it.call(Request(engine_hello = EngineHello())).engine_hello!!.capabilities }
            assertTrue("media.receive" in abilities(config))
            assertFalse("media.receive" in abilities(config.copy(host = emptyList())), "an app that has no screen for files")
        } finally {
            dir.deleteRecursively()
        }
    }

    /**
     * A phone makes a group: its keys are sealed by the app's key, and the
     * phone is in it once its person kept the recovery key, not before.
     */
    @Test
    fun aPhoneMakesAGroup() {
        val dir = Files.createTempDirectory("cbb-kit-group").toFile()
        try {
            val config = EngineConfig(
                dir = dir.path, name = "Pixel", os = "android", version = "0.7.0",
                folder_key = ByteArray(32) { 7 }.toByteString(), no_mdns = true,
            )
            fun hello(e: Engine) = e.call(Request(engine_hello = EngineHello())).engine_hello!!
            Engine.open(config, Quiet()).use { assertFalse("group.create" in hello(it).capabilities, "a host without such a key") }
            val keeper = Keeper()
            Engine.open(config, keeper).use { e ->
                assertTrue("group.create" in hello(e).capabilities)
                val create = Request(process_open = ProcessOpen(create_group = ProcessOpen.CreateGroup()))
                val fails = listOf(
                    Engine.OwnerKeyDeclined() to "owner/declined",
                    Engine.OwnerKeyLost() to "records/key_lost",
                    IllegalStateException("busy") to "records/key",
                )
                for ((why, code) in fails) {
                    keeper.fails = why
                    assertEquals(code, assertFailsWith<Engine.Failure> { e.call(create) }.code)
                }
                assertEquals(fails.size, keeper.lines.count { "did not serve" in it }, "each is in the log: ${keeper.lines}")
                keeper.fails = null
                val opened = e.call(create).process_open!!
                assertEquals(4, opened.state?.show_recovery?.text?.size)
                assertFalse(hello(e).in_group)
                e.call(Request(process_answer = ProcessAnswer(process = opened.process, saved = true)))
                assertTrue(hello(e).in_group)
                assertEquals(cbb.api.v1.EngineHelloResult.Role.ROOT, hello(e).role)
                // Another group is refused before the app is asked for a key:
                // the one of this group still opens.
                assertEquals("group/already", assertFailsWith<Engine.Failure> { e.call(create) }.code)
                assertEquals(32, keeper.ownerKey(true, keeper.sealed).size)
            }
        } finally {
            dir.deleteRecursively()
        }
    }

    /** A phone with a chip whose signatures are none: the core finds that out. */
    private class Chipped : Keeper(), Engine.ChipHost {
        @Volatile var makes: Engine.ChipError.Outcome? = null
        @Volatile var says: Engine.ChipError.Outcome? = null
        val asked = java.util.Collections.synchronizedList(ArrayList<Engine.ChipPurpose>())
        val signed = java.util.Collections.synchronizedList(ArrayList<ByteArray>())
        val kept = java.util.Collections.synchronizedList(ArrayList<List<String>>())
        @Volatile var cancelled = 0

        override fun chipMake(): Engine.ChipKey {
            makes?.let { throw Engine.ChipError(it, "KeyMint 4") }
            return Engine.ChipKey("cbb.owner.1".toByteArray(), ByteArray(2592) { 7 })
        }

        override fun chipSign(bytes: ByteArray, reference: ByteArray, purpose: Engine.ChipPurpose, answer: (Result<ByteArray>) -> Unit) {
            asked.add(purpose)
            signed.add(bytes)
            assertEquals("cbb.owner.1", String(reference))
            val r = says?.let { Result.failure(Engine.ChipError(it, "KeyMint 4")) } ?: Result.success(ByteArray(4627))
            Thread { answer(r) }.start()
        }

        override fun chipCancel() {
            cancelled++
        }

        override fun chipKeepOnly(references: List<ByteArray>) {
            kept.add(references.map { String(it) })
        }
    }

    /**
     * The core asks the phone's chip for the owner key first. What the chip
     * cannot do leaves the key sealed; everything else makes no group.
     */
    @Test
    fun aPhoneAsksItsChipFirst() {
        for (cannot in listOf<Chipped.() -> Unit>({ makes = Engine.ChipError.Outcome.UNSUPPORTED }, { says = Engine.ChipError.Outcome.UNSUPPORTED }, {})) {
            val dir = Files.createTempDirectory("cbb-kit-chip").toFile()
            try {
                val config = EngineConfig(
                    dir = dir.path, name = "Pixel", os = "android", version = "0.7.0",
                    folder_key = ByteArray(32) { 7 }.toByteString(), no_mdns = true,
                )
                val phone = Chipped()
                Engine.open(config, phone).use { e ->
                    val create = Request(process_open = ProcessOpen(create_group = ProcessOpen.CreateGroup()))
                    val fails = listOf(
                        Engine.ChipError.Outcome.DECLINED to "owner/declined",
                        Engine.ChipError.Outcome.LOST to "records/key_lost",
                        Engine.ChipError.Outcome.FAILED to "owner/chip",
                    )
                    for ((why, code) in fails) {
                        phone.says = why
                        val f = assertFailsWith<Engine.Failure> { e.call(create) }
                        assertEquals(code, f.code)
                        assertTrue(why == Engine.ChipError.Outcome.DECLINED || "KeyMint 4" in f.error.details, "$why: ${f.error}")
                    }
                    assertEquals(List(3) { Engine.ChipPurpose.CREATE }, phone.asked.toList())
                    assertTrue(phone.signed.all { it.isNotEmpty() })
                    phone.says = null
                    phone.cannot()
                    val opened = e.call(create).process_open!!
                    e.call(Request(process_answer = ProcessAnswer(process = opened.process, saved = true)))
                    assertEquals("sealed", e.call(Request(group_snapshot = GroupSnapshot())).group_snapshot!!.owner_key)
                    assertEquals(emptyList(), phone.kept.last(), "a key without a group goes")
                    assertTrue(phone.lines.any { "not in the security chip" in it }, "the log says why: ${phone.lines}")
                }
            } finally {
                dir.deleteRecursively()
            }
        }
    }

    /** The references of the keys that stay come as the core gives them. */
    @Test
    fun theChipHearsWhichKeysStay() {
        val phone = Chipped()
        val names = listOf("cbb.owner.1", "cbb.owner.another").map { it.toByteArray() }
        val at = names.map { n -> Memory(n.size.toLong()).also { it.write(0, n, 0, n.size) } }
        val pointers = Memory(2L * Native.POINTER_SIZE)
        val lens = Memory(2L * Native.SIZE_T_SIZE)
        names.forEachIndexed { i, n ->
            pointers.setPointer(i.toLong() * Native.POINTER_SIZE, at[i])
            lens.setLong(i.toLong() * Native.SIZE_T_SIZE, n.size.toLong())
        }
        val f = Engine.chipKeepOnlyFn(phone)
        f.invoke(null, pointers, lens, Engine.SizeT(2))
        f.invoke(null, null, null, Engine.SizeT(0))
        assertEquals(listOf(names.map { String(it) }, emptyList()), phone.kept.toList())
    }
}
