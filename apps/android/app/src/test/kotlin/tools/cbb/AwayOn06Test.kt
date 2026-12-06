// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.Away
import cbb.api.v1.DeviceRef
import cbb.api.v1.Endpoint
import okio.ByteString.Companion.decodeHex
import org.junit.Assert.assertEquals
import org.junit.Test

/** The cards' states on a group of 0.6, from where the Live member says sync over the internet stands. */
class AwayOn06Test {
    private val hubID = "0f1e2d3c4b5a69788796a5b4c3d2e1f0"

    private fun state(hubDevice: String = "", through: Boolean = false, relay: Endpoint? = null): Away {
        val hub = hubDevice.takeIf { it.isNotEmpty() }?.let { DeviceRef(id = it.decodeHex()) }
        return Away(on = true, hub = hub, through = hub?.takeIf { through }, relay = relay)
    }

    @Test
    fun awayStatus() {
        assertEquals(AwayFromHome.Status.OFF, AwayOn06.awayStatus(null) { false })
        assertEquals(AwayFromHome.Status.OFF, AwayOn06.awayStatus(Away(on = false)) { false })
        assertEquals(AwayFromHome.Status.WAITING_FOR_HUB, AwayOn06.awayStatus(state()) { false })
        assertEquals(AwayFromHome.Status.AT_HOME, AwayOn06.awayStatus(state(hubDevice = hubID)) { it == hubID })
        assertEquals(AwayFromHome.Status.CONNECTING, AwayOn06.awayStatus(state(hubDevice = hubID)) { false })
        assertEquals(AwayFromHome.Status.CONNECTED, AwayOn06.awayStatus(state(hubDevice = hubID, through = true)) { false })
    }

    @Test
    fun relayStatus() {
        assertEquals(RelayOnPhone.Status.OFF to null, AwayOn06.relayStatus(null))
        assertEquals(RelayOnPhone.Status.OFF to null, AwayOn06.relayStatus(state()))
        val r = Endpoint(endpoint = "203.0.113.9:8764")
        assertEquals(RelayOnPhone.Status.CONNECTING to null, AwayOn06.relayStatus(state(relay = r)))
        assertEquals(RelayOnPhone.Status.CONNECTED to null, AwayOn06.relayStatus(state(relay = r.copy(connected = true))))
        assertEquals(RelayOnPhone.Status.FAILED to "timed out (udp)", AwayOn06.relayStatus(state(relay = r.copy(error = "timed out", detail = "udp"))))
    }
}
