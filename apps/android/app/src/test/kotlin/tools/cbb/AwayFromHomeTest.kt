// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.Away
import cbb.api.v1.DeviceRef
import okio.ByteString.Companion.decodeHex
import org.junit.Assert.assertEquals
import org.junit.Test

/** What the screens show, from where the engine says sync over the internet stands. */
class AwayFromHomeTest {
    private val hubID = "0f1e2d3c4b5a69788796a5b4c3d2e1f0"

    private fun state(hubDevice: String = "", through: Boolean = false): Away {
        val hub = hubDevice.takeIf { it.isNotEmpty() }?.let { DeviceRef(id = it.decodeHex()) }
        return Away(on = true, hub = hub, through = hub?.takeIf { through })
    }

    @Test
    fun status() {
        assertEquals(AwayFromHome.Status.OFF, AwayFromHome.status(null) { false })
        assertEquals(AwayFromHome.Status.OFF, AwayFromHome.status(Away(on = false)) { false })
        assertEquals(AwayFromHome.Status.WAITING_FOR_HUB, AwayFromHome.status(state()) { false })
        assertEquals(AwayFromHome.Status.AT_HOME, AwayFromHome.status(state(hubDevice = hubID)) { it == hubID })
        assertEquals(AwayFromHome.Status.CONNECTING, AwayFromHome.status(state(hubDevice = hubID)) { false })
        assertEquals(AwayFromHome.Status.CONNECTED, AwayFromHome.status(state(hubDevice = hubID, through = true)) { false })
    }
}
