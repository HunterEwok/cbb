// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Test

/** The group key's permissions to sign: each action takes out only its own. */
class PermitsTest {
    private class Action(val name: String)

    @Test
    fun anEndedActionLeavesTheOthersPermission() {
        val p = Permits<Action>()
        val window = p.allow(Action("window"))
        val invitation = p.allow(Action("invitation"))
        assertSame(invitation, p.latest())
        p.disallow(invitation)
        assertSame(window, p.latest())
        p.disallow(invitation)
        assertSame(window, p.latest())
        p.disallow(window)
        assertNull(p.latest())
    }
}
