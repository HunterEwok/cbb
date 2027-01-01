// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.NotificationManager
import android.content.Context
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import cbb.api.v1.Error
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import tools.cbb.kit.Engine
import tools.cbb.kit.Push
import java.util.Optional
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit

/** What the group's engine hears of the push token, in the build whose platform needs no account of Google. */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
class PushTokenTest {
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val token = Push.Token.UnifiedPush("https://push.example/1", ByteArray(65), ByteArray(16))

    /** What the engine heard, in order. */
    private val heard = LinkedBlockingQueue<Optional<Push.Token>>()

    private fun next(): Push.Token? = (heard.poll(20, TimeUnit.SECONDS) ?: error("the engine heard nothing")).orElse(null)

    private fun engine(answer: () -> Unit = {}) = PushSetup.opened(context) {
        // Waits for the push service.
        assertNotSame(Looper.getMainLooper().thread, Thread.currentThread())
        heard.add(Optional.ofNullable(it))
        answer()
    }

    private fun settings(change: android.content.SharedPreferences.Editor.() -> Unit) =
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit().apply(change).commit()

    private fun allow(on: Boolean) = shadowOf(context.getSystemService(NotificationManager::class.java)).setNotificationsEnabled(on)

    @Before
    fun clean() {
        settings { clear() }
        allow(true)
    }

    @After
    fun left() {
        PushSetup.hidden()
        settings { clear() }
        // Both are heard before the next test begins.
        engine()
        next()
        PushSetup.left(context)
        next()
    }

    @Test
    fun theTokenGoesToEachEngineThatOpens() {
        settings { putBoolean(PushSetup.ON, true) }
        engine()
        PushSetup.got(context, token)
        assertSame(token, next())
        engine()
        assertSame(token, next())
        // The platform gives another one, then takes it back.
        val other = Push.Token.UnifiedPush("https://push.example/2", ByteArray(65), ByteArray(16))
        PushSetup.got(context, other)
        assertSame(other, next())
        PushSetup.lost(context)
        assertNull(next())
    }

    @Test
    fun nobodyWakesAPhoneWhosePersonDoesNotWantIt() {
        engine()
        assertNull(next())
        // It comes late: the switch is off by now.
        PushSetup.got(context, token)
        settings { putBoolean(PushSetup.ON, true) }
        PushSetup.got(context, token)
        assertSame(token, next())
        PushSetup.set(context, false)
        assertNull(next())
    }

    /** The system shows no notifications of the app any more: the next time it is in front, the engine hears it. */
    @Test
    fun withoutThePermissionNobodyWakesThePhone() {
        settings { putBoolean(PushSetup.ON, true) }
        engine()
        PushSetup.got(context, token)
        assertSame(token, next())
        PushSetup.set(context, true)
        PushSetup.got(context, token)
        assertSame(token, next())
        allow(false)
        PushSetup.shown(context, inGroup = true)
        assertNull(next())
    }

    /** The error shows under the switch: short, and with its code and details in the detailed mode. */
    @Test
    fun anErrorShowsUnderTheSwitch() {
        val no = Engine.Failure(Error(code = "wake/away", message = "The service does not answer.", details = "connection refused"))
        val text = context.getString(R.string.push_problem)
        settings { putBoolean(PushSetup.ON, true) }
        engine()
        PushSetup.got(context, token)
        next()
        for ((details, shows) in listOf(false to text, true to "$text\n$no")) {
            settings { putBoolean(Settings.ERROR_DETAILS, details) }
            engine { throw no }
            next()
            // The next call begins once the one before is done with.
            var problem: String? = null
            engine { problem = PushSetup.problem }
            next()
            engine()
            next()
            assertEquals(shows, problem)
        }
        engine()
        next()
        assertNull(PushSetup.problem)
    }
}
