// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.Away
import cbb.api.v1.Endpoint
import org.junit.Assert.assertEquals
import org.junit.Test

/** What the screens show, from where the engine says this phone stands with the server. */
class ServerLinkTest {
    private fun at(connected: Boolean) = Endpoint(endpoint = "server.example.org:8765", connected = connected)

    @Test
    fun status() {
        assertEquals(ServerLink.Status.OFF, ServerLink.status(null))
        assertEquals(ServerLink.Status.OFF, ServerLink.status(Away(on = false, server = at(connected = false))))
        // Before it heard of the server.
        assertEquals(ServerLink.Status.CONNECTING, ServerLink.status(Away(on = true)))
        assertEquals(ServerLink.Status.CONNECTING, ServerLink.status(Away(on = true, server = at(connected = false))))
        assertEquals(ServerLink.Status.CONNECTED, ServerLink.status(Away(on = true, server = at(connected = true))))
    }
}
