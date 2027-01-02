// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.content.res.Configuration
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.core.content.edit
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import cbb.api.v1.Device
import cbb.api.v1.DeviceRef
import cbb.api.v1.DeviceScreen
import cbb.api.v1.LeaveScreen
import cbb.api.v1.Screen
import java.util.Locale
import okio.ByteString.Companion.decodeHex
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode
import tools.cbb.kit.Screens.DC
import tools.cbb.kit.Screens.LV
import tools.cbb.kit.Screens.MV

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

    /** A14: what the app does and the ways in, and small the one to restore a group; the language and Settings at the top. */
    @Test
    fun startScreen() {
        show()
        compose.onNodeWithText(str(R.string.tagline)).assertExists()
        compose.onNodeWithText(str(R.string.create_group)).assertExists()
        compose.onNodeWithText(str(R.string.join_group)).assertExists()
        compose.onNodeWithText(str(R.string.invitation_join)).assertExists()
        compose.onNodeWithTag(MV.name).assertExists()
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

    private val me = LiveGroup.Device("01", "phone", online = true, role = "phone", os = "android", isSelf = true, admin = true, isRoot = true)
    private val nas = LiveGroup.Device("02", "nas", online = false, role = "computer", os = "linux")

    /** LV as the shared logic opens it. */
    private fun leaving(step: LeaveScreen.Step, recovery: Boolean = false, closed: Boolean = false) = Screen(
        name = LV.name,
        buttons = listOf(Screen.Button(name = if (step == LeaveScreen.Step.CLOSE) LV.close else if (step == LeaveScreen.Step.BEHIND) LV.leaveOpen else LV.leave, can = true)),
        leave = LeaveScreen(step = step, others = if (closed) emptyList() else listOf("nas"), recovery = recovery, closed = closed),
    )

    private fun showLeaving(screen: Screen) {
        model = AppModel(context)
        model.showcase(listOf(me, nas), also = listOf(screen))
        compose.setContent {
            AppTheme("terminal", Appearance.DARK) {
                Column {
                    Alerts(model) {}
                    LeaveSection(model)
                    LeaveDialog(model)
                }
            }
        }
    }

    /**
     * LV2, LV3: on the main device the button closes the group, for the
     * devices it names. In the closed group Home says so, and leaving says
     * what it means.
     */
    @Test
    fun theMainDeviceClosesTheGroup() {
        showLeaving(leaving(LeaveScreen.Step.CLOSE))
        compose.onNodeWithText(str(R.string.why_group_closed_t)).assertDoesNotExist()
        compose.onNodeWithText(str(R.string.leave_footer_root)).assertExists()
        compose.onNode(hasText(str(R.string.close_group)) and hasClickAction()).performClick()
        compose.onNodeWithText(context.getString(R.string.close_group_text, "nas")).assertExists()
        compose.onNodeWithTag(LV.close).assertIsEnabled()

        model.showcase(listOf(me, nas), also = listOf(leaving(LeaveScreen.Step.LEAVE, closed = true)))
        model.leaves = AppModel.Leaves.NO
        model.groupClosed = true
        compose.waitForIdle()
        compose.onNodeWithText(str(R.string.why_group_closed_t)).assertExists()
        compose.onNode(hasText(str(R.string.close_group)) and hasClickAction()).assertDoesNotExist()
        compose.onAllNodes(hasText(str(R.string.leave_group)) and hasClickAction())[0].performClick()
        compose.onNodeWithText(str(R.string.leave_closed_text)).assertExists()
        compose.onNodeWithText(str(R.string.close_group_question)).assertDoesNotExist()
    }

    /**
     * The main device whose key for closing is gone: the question says what
     * leaving without closing means, names the recovery key unless nobody
     * kept one, and a no changes nothing.
     */
    @Test
    fun aMainDeviceWithoutItsKeyIsAskedToLeaveTheGroupToTheOthers() {
        showLeaving(leaving(LeaveScreen.Step.BEHIND, recovery = true))
        val others = context.getString(R.string.leave_behind_text, "nas")
        compose.onNodeWithTag("leave").performClick()
        compose.onNodeWithText(str(R.string.leave_behind_title)).assertExists()
        for (part in listOf(str(R.string.leave_behind_key), str(R.string.leave_behind_recovery), others)) {
            compose.onNodeWithText(part, substring = true).assertExists()
        }
        compose.onNodeWithText(str(R.string.cancel)).performClick()
        compose.onNodeWithText(others, substring = true).assertDoesNotExist()
        assertNull(model.message)

        model.showcase(listOf(me, nas), also = listOf(leaving(LeaveScreen.Step.BEHIND)))
        compose.onNodeWithTag("leave").performClick()
        compose.onNodeWithText(str(R.string.leave_behind_recovery), substring = true).assertDoesNotExist()
        compose.onNodeWithText(others, substring = true).assertExists()
        compose.onNodeWithTag(LV.leaveOpen).assertIsEnabled()
    }

    private fun showCard(vararg can: Pair<String, Boolean>) {
        val of = DeviceRef(id = "02".decodeHex(), name = "nas")
        val screen = Screen(
            name = DC.name, buttons = can.map { (name, able) -> Screen.Button(name = name, can = able) },
            device = DeviceScreen(device = Device(id = of.id, name = of.name), manages = true),
        )
        if (!::model.isInitialized) {
            model = AppModel(context)
            model.showcase(listOf(me, nas), also = listOf(screen))
            compose.setContent { AppTheme("terminal", Appearance.DARK) { DeviceDetail(model, "02") {} } }
        } else {
            model.showcase(listOf(me, nas), also = listOf(screen))
        }
        compose.waitForIdle()
    }

    /**
     * A device's card offers what the shared logic says this phone may do with
     * it, and nothing when that is nothing: an admin that is not the main
     * device removes and renames nobody.
     */
    @Test
    fun aDevicesMenuOffersWhatTheEngineAllows() {
        showCard(DC.takeAdmin to true, DC.remove to true)
        compose.onNodeWithTag(DC.remove).assertExists()
        for (gone in listOf(DC.rename, DC.makeAdmin)) compose.onNodeWithTag(gone).assertDoesNotExist()
        // An admin's rights go only after the question.
        compose.onNodeWithTag(DC.takeAdmin).performScrollTo().performClick()
        compose.onNodeWithText(context.getString(R.string.take_admin_title, "nas")).assertExists()
        compose.onNodeWithText(str(R.string.take_admin_body)).assertExists()
        compose.onNodeWithText(str(R.string.cancel)).performClick()
        showCard()
        for (gone in listOf(DC.takeAdmin, DC.remove)) compose.onNodeWithTag(gone).assertDoesNotExist()
    }

    /** The mute of another device works while the logic says it can; not by the device's being online. */
    @Test
    fun aClosedPhoneThatCanBeWokenTakesTheSyncSwitch() {
        showCard(DC.mute to true)
        compose.onNodeWithTag(DC.mute).assertIsEnabled()
        showCard(DC.mute to false)
        compose.onNodeWithTag(DC.mute).assertIsNotEnabled()
    }

    /** The card about a lost phone names the recovery key, on the main device alone. */
    @Test
    fun theMainDeviceIsToldOfTheRecoveryKey() {
        model = AppModel(context)
        model.showcase(listOf(me.copy(isRoot = false)), root = false, admin = true)
        compose.setContent { AppTheme("terminal", Appearance.DARK) { LostPhoneCard(model) } }
        compose.onNodeWithText(str(R.string.lost_phone_note)).assertDoesNotExist()
        model.showcase(listOf(me))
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
     * The mute button in a tile's corner: on another device's while this phone
     * may mute it, and never on this phone's own, whose line says that its sync
     * is off.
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
        compose.onNodeWithContentDescription("${str(R.string.mute)}, Pixel").assertDoesNotExist()
        compose.onNodeWithContentDescription("${str(R.string.unmute)}, Pixel").assertDoesNotExist()
        // Another device's tile has the button, unmuted, while the engine
        // lets this phone mute it: not while that one is offline.
        compose.onNodeWithContentDescription("${str(R.string.mute)}, MacBook").assertExists()
        compose.onNodeWithContentDescription("${str(R.string.mute)}, nas").assertDoesNotExist()
        assertTrue(model.mayMute(mac) && !model.mayMute(nas) && model.shownMuted(phone) && !model.shownMuted(mac))
    }

    /** This phone stays first while the devices are arranged, and no other goes before it. */
    @Test
    fun thisPhoneStaysFirst() {
        model = AppModel(context)
        val mac = LiveGroup.Device("mac", "MacBook", online = true, os = "macos")
        model.showcase(listOf(me, nas, mac))
        compose.setContent {
            CompositionLocalProvider(LocalModel provides model, LocalArrange provides ArrangeState().apply { on = true }) {
                ArrangedDevices(model, DeviceLayout.LIST, select = {}, openCollection = {})
            }
        }
        compose.onNodeWithText("phone").assertExists()
        compose.onNodeWithContentDescription(context.getString(R.string.arrange_menu, "phone")).assertDoesNotExist()
        compose.onNodeWithContentDescription(context.getString(R.string.arrange_menu, "nas")).performClick()
        compose.onNodeWithText(str(R.string.move_end)).assertExists()
        compose.onNodeWithText(str(R.string.move_start)).assertDoesNotExist()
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
