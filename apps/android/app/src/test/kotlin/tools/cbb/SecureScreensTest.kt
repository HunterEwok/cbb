// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.view.WindowManager
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import cbb.api.v1.JoiningScreen
import cbb.api.v1.Screen
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import org.robolectric.shadows.ShadowDialog
import tools.cbb.kit.Screens.IN
import tools.cbb.kit.Screens.JN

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

    /** Whether the window of the page that the app opens over Start keeps out of screenshots. */
    private fun secure(screen: String): Boolean {
        val model = AppModel(context)
        model.showcase(emptyList(), also = listOf(Screen(name = screen, joining = JoiningScreen(step = JoiningScreen.Step.SHOW))))
        model.join(AppModel.Joins(screen))
        compose.setContent { Overs(model) }
        compose.waitForIdle()
        val dialog = ShadowDialog.getLatestDialog() ?: error("no page opened")
        return dialog.window!!.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0
    }

    @Test
    fun anInvitationsCodeStaysOutOfScreenshots() = assertTrue(secure(IN.name))

    @Test
    fun joiningByACodeStaysOutOfScreenshots() = assertTrue(secure(JN.name))
}
