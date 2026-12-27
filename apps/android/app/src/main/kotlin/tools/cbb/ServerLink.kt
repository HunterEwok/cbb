// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.Away

/**
 * How this phone stands with the server of its group (docs/design.md, "Sync
 * over the internet"), as the screens show it.
 */
object ServerLink {
    /** What the screens show. */
    enum class Status { OFF, CONNECTING, CONNECTED }

    /**
     * Where it stands: off, on its way to the server, or connected to it. The
     * server says nothing of the local network: a connected phone syncs there
     * directly with those that are on it.
     */
    fun status(a: Away?): Status = when {
        a == null || !a.on -> Status.OFF
        a.server?.connected == true -> Status.CONNECTED
        else -> Status.CONNECTING
    }
}
