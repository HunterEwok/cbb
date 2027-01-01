// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.Notification
import android.app.NotificationManager
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/** What a push shows (docs/wake.md, "A device wakes a phone"). */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
class PushReceivedTest {
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val notifications get() = context.getSystemService(NotificationManager::class.java)

    @After
    fun away() = PushSetup.hidden()

    @Test
    fun aLoudPushShowsOnePhraseHoweverManyCome() {
        repeat(3) { PushSetup.received(context, loud = true) }
        val shown = shadowOf(notifications).allNotifications
        assertEquals(listOf(context.getString(R.string.push_new)), shown.map { it.extras.getCharSequence(Notification.EXTRA_TEXT).toString() })
        // The app in front has taken what the push was for.
        PushSetup.shown(context, inGroup = false)
        assertTrue(shadowOf(notifications).allNotifications.isEmpty())
    }

    @Test
    fun aSilentPushShowsNothing() {
        PushSetup.received(context, loud = false)
        assertTrue(shadowOf(notifications).allNotifications.isEmpty())
    }

    @Test
    fun theAppInFrontShowsNothing() {
        PushSetup.shown(context, inGroup = false)
        PushSetup.received(context, loud = true)
        assertTrue(shadowOf(notifications).allNotifications.isEmpty())
    }
}
