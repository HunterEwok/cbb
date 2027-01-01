// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.provider.Settings as SystemSettings
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import tools.cbb.kit.Push
import java.io.File
import java.security.KeyStore
import java.util.concurrent.Executors

/**
 * How the phone is woken while the app is closed (docs/bus-exchange.md,
 * "Waking a device"): takes the platform's token from [PushPlatform] (FCM in
 * the full build, UnifiedPush in the F-Droid build) and gives it to the
 * group's engine at each start of it, and when the platform has another one.
 * While the person does not want it, or the system shows no notification of
 * the app, the engine hears that nobody may wake this phone.
 */
object PushSetup {
    private const val TAG = "cbb"
    const val ON = "push.on"

    /** One notification for every push: a later one takes its place. */
    private const val NOTIFICATION = 2

    /** The last problem, shown in Settings under the switch. */
    var problem by mutableStateOf<String?>(null)
        private set

    /** Whether the app's screens are in front: then a push has nothing to show. */
    @Volatile
    private var front = false

    /** What the platform gave last, in this process. */
    @Volatile
    private var token: Push.Token? = null

    /** Gives the engine of the group a token, or none; null before it is open. */
    @Volatile
    private var tell: ((Push.Token?) -> Unit)? = null

    /** What [wanted] said last. */
    @Volatile
    private var was: Boolean? = null

    /** Whether the platform was started from a screen since the phone is in this group. */
    private var chosen = false

    /** The engine's answer waits for the push service: one call after another, and none on the main thread. */
    private val worker = Executors.newSingleThreadExecutor { r -> Thread(r, "push").apply { isDaemon = true } }

    private val main = Handler(Looper.getMainLooper())

    private fun settings(c: Context) = c.getSharedPreferences("settings", Context.MODE_PRIVATE)

    /** Push is off until the person turns it on, after reading what the push services learn (docs/design.md, "Delivery"). */
    private fun on(c: Context): Boolean = settings(c).getBoolean(ON, false)

    /** Whether the system shows the app's notifications, without which a push wakes nobody. */
    fun allowed(c: Context): Boolean = c.getSystemService(NotificationManager::class.java).areNotificationsEnabled()

    /** Whether the phone may be woken: the person wants it, and the system lets the app notify. */
    fun wanted(c: Context): Boolean = on(c) && allowed(c) && PushPlatform.available(c)

    /** When the process starts. */
    fun start(c: Context) {
        erase(c)
        // The group was left and the token's deletion failed: again.
        if (PushPlatform.available(c) && PushPlatform.owed(c)) PushPlatform.giveUp(c)
    }

    /** The user turned the switch; c is the activity, whose screen the platform may need. */
    fun set(c: Context, on: Boolean) {
        settings(c).edit { putBoolean(ON, on) }
        turn(c)
    }

    /**
     * The person wants it, but the system shows none of the app's
     * notifications and asks no more: its own screen for that. When it is let
     * there, [shown] turns push on.
     */
    fun openSettings(c: Context) {
        settings(c).edit { putBoolean(ON, true) }
        c.startActivity(Intent(SystemSettings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(SystemSettings.EXTRA_APP_PACKAGE, c.packageName))
    }

    /** The same again, for a fresh answer. */
    fun again(c: Context) = turn(c)

    /** The app's screens came to the front: the person may have let the app notify in the system's settings, or not any more. */
    fun shown(activity: Context, inGroup: Boolean) {
        front = true
        activity.getSystemService(NotificationManager::class.java).cancel(NOTIFICATION)
        if (!inGroup) return
        // A distributor may have to be chosen on a screen, which the start of the engine has not: once.
        val w = wanted(activity)
        if (w != was || (w && token == null && !chosen)) {
            chosen = true
            turn(activity)
        }
    }

    /** The app's screens are gone from the front. */
    fun hidden() {
        front = false
    }

    private fun turn(c: Context) {
        val w = wanted(c)
        was = w
        if (w) {
            PushPlatform.start(c)
            return
        }
        token = null
        if (PushPlatform.available(c)) PushPlatform.stop(c)
        hand(c, null)
    }

    /** The engine is open: it hears the token that the platform gave before, or that there is none to come. */
    fun opened(c: Context, tell: (Push.Token?) -> Unit) {
        this.tell = tell
        if (was == null) was = wanted(c)
        if (wanted(c)) token?.let { hand(c, it) } else hand(c, null)
    }

    /** The phone is in a group, from before or a new one: the platform gives a token when there is none yet. */
    fun joined(c: Context) {
        if (!wanted(c) || token != null) return
        was = true
        PushPlatform.start(c)
    }

    /** The platform gave a token (a new one, or the same again). */
    fun got(c: Context, token: Push.Token) {
        this.token = token
        if (wanted(c)) hand(c, token)
    }

    /** The platform took the token back (UnifiedPush unregistered, its distributor gone), or has none to give: [why]. */
    fun lost(c: Context, why: String? = null) {
        token = null
        problem = why
        hand(c, null, why)
    }

    private fun hand(c: Context, token: Push.Token?, why: String? = null) {
        worker.execute {
            try {
                tell?.invoke(token)
                problem = why
            } catch (e: LiveGroup.Failure) {
                // The engine is being closed: the next one hears it when it opens.
                Log.i(TAG, "push: no engine to tell", e)
            } catch (e: Exception) {
                failed(c, e)
            }
        }
    }

    /** Push could not be set up: shown under the switch, the cause in the log. */
    fun failed(c: Context, e: Throwable) {
        val s = settings(c)
        // Details under the message in debug mode (Settings.showsErrorDetails); the log gets them always.
        val details = if (s.contains(Settings.ERROR_DETAILS)) s.getBoolean(Settings.ERROR_DETAILS, false) else BuildConfig.DEBUG
        problem = Settings.localized(c).getString(R.string.push_problem) + if (details) "\n$e" else ""
        Log.e(TAG, "push: ${c.getString(R.string.push_problem)}", e)
    }

    /** The phone left its group, whose devices can wake it by the token: it goes, and the next group asks for a new one. */
    fun left(c: Context) {
        token = null
        chosen = false
        hand(c, null)
        if (PushPlatform.available(c)) PushPlatform.giveUp(c)
    }

    /**
     * A device of the group woke the phone: the app connects and takes what
     * waits. A loud push shows one phrase, the same whatever it is for; the
     * push says nothing of that.
     */
    fun received(c: Context, loud: Boolean) {
        Log.i(TAG, "push: ${if (loud) "a loud" else "a silent"} one came")
        if (loud && !front) {
            Notifier.show(c, NOTIFICATION, Settings.localized(c).getString(R.string.push_new), "push")
        }
        main.post { SyncService.start(c) }
    }

    /** Deletes the push keys of a group of another format, unread, as the core does with that group's folder (engine/src/erase.rs). */
    private fun erase(c: Context) {
        val dir = File(c.applicationContext.noBackupFilesDir, "push")
        if (!dir.exists()) return
        runCatching {
            KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.deleteEntry("cbb.push")
            if (!dir.deleteRecursively()) throw java.io.IOException("cannot delete $dir")
        }.onFailure { Log.e(TAG, "push: the old keys are not deleted", it) }
    }
}
