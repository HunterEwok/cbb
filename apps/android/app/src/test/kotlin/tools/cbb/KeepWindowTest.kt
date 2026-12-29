// SPDX-License-Identifier: AGPL-3.0-only

package tools.cbb

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class KeepWindowTest {
    /**
     * On Android 10 a timed key opens without the app's prompt only within 30
     * seconds after that prompt: never before the first one (the screen
     * unlock opens the Keystore, not the app), and never on a clock that
     * went back.
     */
    @Test
    fun opensOnlyAfterTheAppsPrompt() {
        val w = KeepWindow(Keys.KEEP_SECONDS * 1000L)
        assertFalse("closed before the first prompt", w.isOpen(1_000))
        w.opened(1_000)
        assertTrue(w.isOpen(1_000))
        assertTrue(w.isOpen(1_000 + 29_999))
        assertFalse("30 seconds at most", w.isOpen(1_000 + 30_000))
        assertFalse("not before the prompt", w.isOpen(999))
        w.opened(400_000)
        assertTrue(w.isOpen(420_000))
        assertFalse(w.isOpen(430_000))
        w.opened(500_000)
        w.close()
        assertFalse("closed before its time", w.isOpen(500_000))
    }
}
