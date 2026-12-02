// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.view.WindowManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.io.File
import java.time.Instant
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode

/**
 * The screens that show what lets a device join, the window's code and
 * digits and an invitation's QR code, keep the window out of screenshots
 * and the recent apps' preview (docs/apps.md, "Add a device").
 */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class SecureScreensTest {
    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()

    private fun secure(content: @androidx.compose.runtime.Composable () -> Unit): Boolean {
        var shown: Context? = null
        compose.setContent {
            shown = LocalContext.current
            content()
        }
        compose.waitForIdle()
        var c = shown
        while (c is ContextWrapper && c !is Activity) c = c.baseContext
        val flags = (c as Activity).window.attributes.flags
        return flags and WindowManager.LayoutParams.FLAG_SECURE != 0
    }

    @Test
    fun anInvitationsCodeStaysOutOfScreenshots() {
        val model = AppModel(context)
        model.invite = AppModel.Invite("cbb-invitation-for-the-test", Instant.now().plusSeconds(600), File(context.cacheDir, "invitation"))
        assertTrue(secure { InviteFromAfar(model) })
    }

    @Test
    fun joiningByAWindowStaysOutOfScreenshots() {
        val model = AppModel(context)
        assertTrue(secure { JoinByWindowScreen(model) })
    }
}
