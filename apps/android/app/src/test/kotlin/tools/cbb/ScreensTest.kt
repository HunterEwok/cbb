// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.content.res.Configuration
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import cbb.api.v1.Notice
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode

/**
 * The app's screens before a group, driven as a person would on Robolectric:
 * the Start screen, Settings with the colours and themes kept in the
 * settings, the error details switch behind seven taps on the version, and
 * Russian. A group needs the Keystore and a computer, which the bench's
 * devices give. The screens need no TLS, so Robolectric's Conscrypt, whose
 * native library a runner may not load, stays off.
 */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class ScreensTest {
    @get:Rule val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private lateinit var model: AppModel

    @Before
    fun clean() {
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit().clear().commit()
    }

    private fun show(): AppModel {
        model = AppModel(context)
        compose.setContent { Root(model) }
        compose.waitForIdle()
        return model
    }

    private fun str(id: Int) = context.getString(id)

    /** A14: what the app does and the ways in (restoring on a phone in no group comes with 0.7); the language and Settings at the top. */
    @Test
    fun startScreen() {
        show()
        compose.onNodeWithText(str(R.string.tagline)).assertExists()
        compose.onNodeWithText(str(R.string.create_group)).assertExists()
        compose.onNodeWithText(str(R.string.join_group)).assertExists()
        compose.onNodeWithText(str(R.string.invitation_join)).assertExists()
        compose.onNodeWithContentDescription(str(R.string.language)).assertExists()
        compose.onNodeWithContentDescription(str(R.string.settings)).assertExists()
    }

    /** ST: after a group that is over, Start says why, until the next group. */
    @Test
    fun whyTheGroupIsOver() {
        show()
        compose.onNodeWithText(str(R.string.start_removed)).assertDoesNotExist()
        compose.onNodeWithText(str(R.string.start_group_closed)).assertDoesNotExist()
        model.over = "removed"
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.start_removed)).assertExists()
        model.over = "group_closed"
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.start_group_closed)).assertExists()
        compose.onNodeWithText(str(R.string.join_group)).assertExists()
        model.over = null
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.start_group_closed)).assertDoesNotExist()
    }

    /**
     * LV2, LV3: on the main device the button closes the group, for the
     * devices it names; what goes wrong shows there and the button stays. In
     * the closed group Home says so, and leaving says what it means.
     */
    @Test
    fun theMainDeviceClosesTheGroup() {
        model = AppModel(context)
        model.showcase(
            listOf(
                LiveGroup.Device("me", "phone", online = true, role = "phone", os = "android", isSelf = true, admin = true, isRoot = true),
                LiveGroup.Device("nas", "nas", online = false, role = "computer", os = "linux"),
            ),
        )
        compose.setContent { AppTheme("terminal", Appearance.DARK) { Column { Alerts(model); LeaveSection(model) } } }
        compose.onNodeWithText(str(R.string.why_group_closed_t)).assertDoesNotExist()
        compose.onNodeWithText(str(R.string.leave_footer_root)).assertExists()
        compose.onNode(hasText(str(R.string.close_group)) and hasClickAction()).performClick()
        compose.onNodeWithText(context.getString(R.string.close_group_text, "nas")).assertExists()
        compose.onAllNodes(hasText(str(R.string.close_group)) and hasClickAction())[1].performClick()
        // Robolectric has no group: the answer is an error, and the way stays.
        compose.onNodeWithText(context.getString(R.string.close_group_text, "nas")).assertDoesNotExist()
        compose.waitUntil { compose.onAllNodes(hasText(str(R.string.error_nothing_to_leave), substring = true)).fetchSemanticsNodes().isNotEmpty() }
        compose.onNode(hasText(str(R.string.close_group)) and hasClickAction()).assertIsEnabled()

        model.groupClosed = true
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.why_group_closed_t)).assertExists()
        compose.onNode(hasText(str(R.string.close_group)) and hasClickAction()).assertDoesNotExist()
        compose.onAllNodes(hasText(str(R.string.leave_group)) and hasClickAction())[0].performClick()
        compose.onNodeWithText(str(R.string.leave_closed_text)).assertExists()
        compose.onNodeWithText(str(R.string.close_group_question)).assertDoesNotExist()
    }

    /**
     * The main device whose key for closing is gone: one more question says
     * what leaving without closing means, names the recovery key unless
     * nobody kept one, and a no changes nothing.
     */
    @Test
    fun aMainDeviceWithoutItsKeyIsAskedToLeaveTheGroupToTheOthers() {
        model = AppModel(context)
        model.showcase(
            listOf(
                LiveGroup.Device("me", "phone", online = true, role = "phone", os = "android", isSelf = true, admin = true, isRoot = true),
                LiveGroup.Device("nas", "nas", online = false, role = "computer", os = "linux"),
            ),
        )
        compose.setContent { AppTheme("terminal", Appearance.DARK) { Column { LeaveSection(model) } } }
        val others = context.getString(R.string.leave_behind_text, "nas")
        model.keysGone = true
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.leave_behind_title)).assertExists()
        for (part in listOf(str(R.string.leave_behind_key), str(R.string.leave_behind_recovery), others)) {
            compose.onNodeWithText(part, substring = true).assertExists()
        }
        compose.onNodeWithText(str(R.string.back)).performClick()
        compose.onNodeWithText(others, substring = true).assertDoesNotExist()
        assertFalse(model.keysGone)
        assertNull(model.message)

        model.notices = listOf(Notice(id = "n", kind = "recovery_not_saved"))
        model.keysGone = true
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.leave_behind_recovery), substring = true).assertDoesNotExist()
        compose.onNodeWithText(others, substring = true).assertExists()
        compose.onNodeWithText(str(R.string.leave_behind)).performClick()
        // Robolectric has no group: the phone tried to leave, and the way stays.
        compose.waitUntil { compose.onAllNodes(hasText(str(R.string.error_nothing_to_leave), substring = true)).fetchSemanticsNodes().isNotEmpty() }
        compose.onNodeWithText(others, substring = true).assertDoesNotExist()
    }

    /**
     * A device's ⋯ offers what the engine says this phone may do with it,
     * and is not there when that is nothing: an admin that is not the main
     * device removes and renames nobody.
     */
    @Test
    fun aDevicesMenuOffersWhatTheEngineAllows() {
        model = AppModel(context)
        val me = LiveGroup.Device("me", "phone", online = true, role = "phone", os = "android", isSelf = true, admin = true)
        val nas = LiveGroup.Device("nas", "nas", online = false, role = "computer", os = "linux", may = listOf("take_admin", "remove"))
        model.showcase(listOf(me, nas))
        compose.setContent { AppTheme("terminal", Appearance.DARK) { DeviceDetail(model, "nas") {} } }
        compose.onNodeWithContentDescription(str(R.string.more)).performClick()
        compose.onNodeWithText(str(R.string.remove)).assertExists()
        for (gone in listOf(R.string.rename, R.string.make_admin)) compose.onNodeWithText(str(gone)).assertDoesNotExist()
        // An admin's rights go only after the question.
        compose.onNodeWithText(str(R.string.take_admin)).performClick()
        compose.onNodeWithText(context.getString(R.string.take_admin_title, "nas")).assertExists()
        compose.onNodeWithText(str(R.string.take_admin_body)).assertExists()
        compose.onNodeWithText(str(R.string.cancel)).performClick()
        model.showcase(listOf(me, nas.copy(may = emptyList())), root = false, admin = true)
        compose.waitForIdle()
        compose.onNodeWithContentDescription(str(R.string.more)).assertDoesNotExist()
    }

    /** The sync switch of another device works while the engine reaches it, or can wake it; not by its being online. */
    @Test
    fun aClosedPhoneThatCanBeWokenTakesTheSyncSwitch() {
        model = AppModel(context)
        val me = LiveGroup.Device("me", "phone", online = true, role = "phone", os = "android", isSelf = true, admin = true)
        val asleep = LiveGroup.Device("ios", "iphone", online = false, role = "phone", os = "ios", mode = "shared", may = listOf("mute"))
        model.showcase(listOf(me, asleep))
        compose.setContent { AppTheme("terminal", Appearance.DARK) { DeviceDetail(model, "ios") {} } }
        compose.onNodeWithText(str(R.string.sync)).assertIsEnabled()
        model.showcase(listOf(me, asleep.copy(may = emptyList())))
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.sync)).assertIsNotEnabled()
    }

    /** The card about a lost phone names the recovery key, on the main device alone. */
    @Test
    fun theMainDeviceIsToldOfTheRecoveryKey() {
        model = AppModel(context)
        val me = LiveGroup.Device("me", "phone", online = true, role = "phone", os = "android", isSelf = true, admin = true)
        model.showcase(listOf(me), root = false, admin = true)
        compose.setContent { AppTheme("terminal", Appearance.DARK) { LostPhoneCard(model) } }
        compose.onNodeWithText(str(R.string.lost_phone_note)).assertDoesNotExist()
        model.showcase(listOf(me.copy(isRoot = true)))
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.lost_phone_note)).assertExists()
    }

    /** Join a group says first what the phone allows once it joins; Cancel goes back to the start. */
    @Test
    fun joinNotice() {
        show()
        compose.onNodeWithText(str(R.string.join_group)).performClick()
        compose.onNodeWithText(str(R.string.join_notice)).assertExists()
        compose.onNodeWithText(str(R.string.dont_show_again)).assertExists()
        compose.onNodeWithText(str(R.string.cancel)).performClick()
        compose.onNodeWithText(str(R.string.join_notice)).assertDoesNotExist()
        compose.onNodeWithText(str(R.string.join_group)).assertExists()
    }

    /** A15, A14: Settings before a group; each colour and theme chosen is the one kept. */
    @Test
    fun coloursAndThemes() {
        show()
        compose.onNodeWithContentDescription(str(R.string.settings)).performClick()
        for (a in Appearance.entries) {
            // The themes are icons, named for the screen reader.
            compose.onNodeWithContentDescription(str(a.title)).performScrollTo().performClick()
            compose.waitForIdle()
            assertEquals(a, model.settings.appearance)
            compose.onNodeWithContentDescription(str(a.title)).assertIsSelected()
        }
        val names = ThemeChoice.offered
        assertTrue("Settings offers ${names.size} themes", names.size >= 10)
        for (name in names) {
            compose.onNodeWithText(str(ThemeChoice.title(name))).performScrollTo().performClick()
            compose.waitForIdle()
            assertEquals(name, model.settings.theme)
            compose.onNodeWithText(str(ThemeChoice.title(name))).assertIsSelected()
            for (other in names) if (other != name) compose.onNodeWithText(str(ThemeChoice.title(other))).assertIsNotSelected()
        }
        // Kept for the next launch.
        assertEquals(names.last(), Settings(context).theme)
    }

    /** U12: seven taps on the version show the error details switch, which sets the setting. */
    @Test
    fun errorDetailsSwitch() {
        show()
        compose.onNodeWithContentDescription(str(R.string.settings)).performClick()
        val version = compose.onNodeWithText(str(R.string.version)).performScrollTo()
        compose.onNodeWithText(str(R.string.error_details_switch)).assertDoesNotExist()
        repeat(7) { version.performClick() }
        compose.onNodeWithText(str(R.string.error_details_switch)).performScrollTo().assertExists()
        val before = model.settings.showsErrorDetails
        compose.onNodeWithText(str(R.string.error_details_switch)).performClick()
        compose.waitForIdle()
        assertEquals(!before, model.settings.showsErrorDetails)
    }

    /**
     * The mute button in a tile's corner: on this phone's own tile always,
     * on another device's while this phone may mute it; with sync off, it
     * says so.
     */
    @Test
    fun tileCorner() {
        model = AppModel(context)
        val phone = LiveGroup.Device("self", "Pixel", online = true, role = "phone", os = "android", isSelf = true, syncOff = LiveGroup.Hold(null))
        val mac = LiveGroup.Device("mac", "MacBook", online = true, os = "macos", may = listOf("mute"))
        val nas = LiveGroup.Device("nas", "nas", online = false, os = "linux")
        compose.setContent {
            CompositionLocalProvider(LocalModel provides model) {
                Column {
                    DeviceTile(phone, Modifier, open = {})
                    DeviceTile(mac, Modifier, open = {})
                    DeviceTile(nas, Modifier, open = {})
                }
            }
        }
        compose.onNodeWithContentDescription("${str(R.string.sync_off)}, Pixel").assertExists()
        // Another device's tile has the button, unmuted, while the engine
        // lets this phone mute it: not while that one is offline.
        compose.onNodeWithContentDescription("${str(R.string.mute)}, MacBook").assertExists()
        compose.onNodeWithContentDescription("${str(R.string.mute)}, nas").assertDoesNotExist()
        assertTrue(model.mayMute(mac) && !model.mayMute(nas) && model.shownMuted(phone) && !model.shownMuted(mac))
    }

    /** A9: in Russian the Start screen is Russian. */
    @Test
    @Config(qualifiers = "ru")
    fun russian() {
        val english = context.createConfigurationContext(Configuration(context.resources.configuration).apply { setLocale(Locale.ENGLISH) })
        for (id in listOf(R.string.tagline, R.string.create_group, R.string.join_group, R.string.invitation_join, R.string.settings)) {
            assertNotEquals("no Russian for ${english.getString(id)}", english.getString(id), str(id))
        }
        show()
        compose.onNodeWithText(str(R.string.create_group)).assertExists()
        compose.onNodeWithText(str(R.string.join_group)).assertExists()
    }
}
