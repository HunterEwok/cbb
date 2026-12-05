// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.ClipCurrent
import cbb.api.v1.EngineHelloResult
import cbb.api.v1.ProcessAnswer
import cbb.api.v1.ProcessState
import cbb.api.v1.ProcessNext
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
import kotlin.test.assertNotNull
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
    fun theToolsEngineHasNoGroupAndMakesPushKeys() {
        val hello = Tools.engine.call(Request(engine_hello = EngineHello())).engine_hello!!
        assertFalse(hello.in_group)
        assertEquals("0.6", hello.core)
        assertFalse("group.create" in hello.capabilities, "an engine of no group's key makes no group")
        val a = Push.newKeys(Tools.engine)
        val b = Push.newKeys(Tools.engine)
        assertEquals(32, a.key.size)
        assertFalse(a.key.contentEquals(b.key))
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
     * A phone makes a group on the core 0.6 through the engine, with its keys
     * signing through the host's sign as the app's key store does
     * (SoftwareSigner standing in for it): the group's root is this device.
     */
    @Test
    fun aPhoneMakesAGroupWithItsKeys() {
        val device = SoftwareSigner()
        val root = SoftwareSigner()
        fun point(s: SoftwareSigner) = s.publicKeyDER.copyOfRange(s.publicKeyDER.size - 65, s.publicKeyDER.size)
        var signed = 0
        val host = object : Engine.Host {
            override fun sign(key: ByteArray, digest: ByteArray): ByteArray {
                signed++
                return when {
                    key.contentEquals(point(device)) -> device.signDigest(digest)
                    key.contentEquals(point(root)) -> root.signDigest(digest)
                    else -> error("no such key")
                }
            }

            override fun event(event: Event) {}

            override fun log(line: String) {}
        }
        val dir = Files.createTempDirectory("cbb-kit-group").toFile()
        try {
            val config = EngineConfig(
                dir = dir.path, name = "Pixel", os = "android", version = "0.6.0",
                device_key = point(device).toByteString(), group_key = point(root).toByteString(), no_mdns = true,
            )
            Engine.open(config, host).use { e ->
                assertTrue("group.create" in e.call(Request(engine_hello = EngineHello())).engine_hello!!.capabilities)
                val opened = e.call(Request(process_open = ProcessOpen(create_group = ProcessOpen.CreateGroup()))).process_open!!
                assertNotNull(opened.state?.show_recovery, "the recovery sheet comes first")
                e.call(Request(process_answer = ProcessAnswer(process = opened.process, saved = true)))
                var state: ProcessState = opened.state
                while (state.done == null && state.failed == null && state.closed == null) {
                    state = e.call(Request(process_next = ProcessNext(process = opened.process, version = state.version, timeout_ms = 30_000))).process_state!!
                }
                assertNotNull(state.done, "the group is made: $state")
                val hello = e.call(Request(engine_hello = EngineHello())).engine_hello!!
                assertTrue(hello.in_group)
                assertEquals(EngineHelloResult.Role.ROOT, hello.role)
                assertTrue(signed > 0, "the keys signed through the host")
            }
        } finally {
            dir.deleteRecursively()
        }
    }
}
