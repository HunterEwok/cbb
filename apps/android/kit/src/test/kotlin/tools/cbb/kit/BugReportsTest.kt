// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class BugReportsTest {
    @Test
    fun filesAReportAndPostsWhatTheEngineHandsOut() {
        val posted = mutableListOf<String>()
        val bugs = BugReports(Tools.engine) { url, _ -> posted.add(url); """{"fixed_in":"0.6.1"}""" }
        val o = bugs.file(
            BugReports.Input(
                kind = "panic", name = "app/panic", message = "Something in CBB broke.",
                details = "panic: boom at LiveGroup.kt:1 for Pixel",
                log = listOf("dialed 192.168.0.2:8764 for Pixel"), names = listOf("Pixel"),
            ),
        )
        // The builds carry the robot's key: the person is asked, and the
        // report they allow is posted once.
        assertNotNull(o)
        assertEquals("ask", o.action)
        assertTrue(!o.text.contains("192.168.0.2") && !o.text.contains("Pixel"), o.text)
        bugs.answer(allow = true)
        assertNull(bugs.waiting())
        assertEquals(1, bugs.send())
        assertEquals(listOf("https://bug.cbb.tools/"), posted)
        assertEquals(0, bugs.send())
    }
}
