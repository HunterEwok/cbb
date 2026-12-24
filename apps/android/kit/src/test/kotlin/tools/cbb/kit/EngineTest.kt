// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.ClipCurrent
import cbb.api.v1.ProcessOpen
import okio.ByteString.Companion.toByteString
import java.nio.file.Files
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import cbb.api.v1.EngineConfig
import cbb.api.v1.EngineHello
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

        override fun sign(key: ByteArray, digest: ByteArray): ByteArray = error("no key")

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

    /** The app hears from the core that push does not work yet (docs/bus.md, "Not built"). */
    @Test
    fun pushIsNotWrittenYet() {
        for (t in listOf(Push.Token.Bytes(byteArrayOf(1)), Push.Token.UnifiedPush("https://push.example/1", ByteArray(65), ByteArray(16)))) {
            val e = assertFailsWith<Engine.Failure> { Push.register(Tools.engine, t, Push.Env.FCM) }
            assertEquals("engine/not_written", e.code)
        }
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
     * A phone with a key for a new group may make one, and hears from the
     * core what CBB cannot do yet (docs/bus.md, "Not built").
     */
    @Test
    fun aPhoneHearsWhatTheBusCannotDoYet() {
        fun point(s: SoftwareSigner) = s.publicKeyDER.copyOfRange(s.publicKeyDER.size - 65, s.publicKeyDER.size)
        val dir = Files.createTempDirectory("cbb-kit-group").toFile()
        try {
            val config = EngineConfig(
                dir = dir.path, name = "Pixel", os = "android", version = "0.7.0",
                device_key = point(SoftwareSigner()).toByteString(), group_key = point(SoftwareSigner()).toByteString(), no_mdns = true,
            )
            Engine.open(config, Quiet()).use { e ->
                assertTrue("group.create" in e.call(Request(engine_hello = EngineHello())).engine_hello!!.capabilities)
                val f = assertFailsWith<Engine.Failure> {
                    e.call(Request(process_open = ProcessOpen(create_group = ProcessOpen.CreateGroup())))
                }
                assertEquals("engine/not_written", f.code)
                assertTrue(f.error.details.isNotEmpty(), "the details name what it waits for")
                assertFalse(e.call(Request(engine_hello = EngineHello())).engine_hello!!.in_group)
            }
        } finally {
            dir.deleteRecursively()
        }
    }
}
