// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.ClipCurrent
import cbb.api.v1.EngineConfig
import cbb.api.v1.EngineHello
import cbb.api.v1.Event
import cbb.api.v1.Request
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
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
}
