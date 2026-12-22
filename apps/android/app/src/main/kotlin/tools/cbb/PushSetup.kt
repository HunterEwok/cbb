// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.util.Log
import androidx.core.content.edit
import tools.cbb.kit.Push
import java.io.File
import java.security.KeyStore

/**
 * Push to this phone while the app is closed: takes the platform's token
 * from [PushPlatform] (FCM in the full build, UnifiedPush in the F-Droid
 * build) and gives it to the core, which registers it with the group. The
 * core does not do that yet (docs/bus.md, "Not built"): its answer shows
 * under the switch and is in the log.
 */
object PushSetup {
    private const val TAG = "cbb"
    const val ON = "push.on"

    /** The last problem, shown in Settings under the switch. */
    @Volatile
    var problem: String? = null
        private set

    private fun settings(c: Context) = c.getSharedPreferences("settings", Context.MODE_PRIVATE)

    /** Push is off until the person turns it on, after reading what the push services learn (docs/design.md, "Push"). */
    fun on(c: Context): Boolean = settings(c).getBoolean(ON, false)

    /** At launch: the token when on. */
    fun start(c: Context) {
        erase(c)
        if (!PushPlatform.available(c)) return
        // The group was left and the token's deletion failed: again, and
        // nothing else (no group wants a token).
        if (PushPlatform.owed(c)) {
            PushPlatform.giveUp(c)
            return
        }
        if (on(c)) PushPlatform.start(c)
    }

    /** The user turned the switch. */
    fun set(c: Context, on: Boolean) {
        settings(c).edit { putBoolean(ON, on) }
        if (on) PushPlatform.start(c) else PushPlatform.stop(c)
    }

    /** The platform gave a token (a new one, or the same again). */
    fun got(c: Context, token: Push.Token) {
        try {
            Push.register(ToolsEngine.of(c), token, PushPlatform.env)
            problem = null
        } catch (e: Exception) {
            failed(c, e)
        }
    }

    /** The platform took the token back (UnifiedPush unregistered, its distributor gone). */
    fun lost(why: String? = null) {
        problem = why
    }

    /** Push could not be set up: shown under the switch, the cause in the log. */
    fun failed(c: Context, e: Throwable) {
        val s = settings(c)
        // Details under the message in debug mode (Settings.showsErrorDetails); the log gets them always.
        val details = if (s.contains(Settings.ERROR_DETAILS)) s.getBoolean(Settings.ERROR_DETAILS, false) else BuildConfig.DEBUG
        problem = c.getString(R.string.push_problem) + if (details) "\n$e" else ""
        Log.e(TAG, "push: ${c.getString(R.string.push_problem)}", e)
    }

    /** The phone left its group, whose members hold the token: it goes, and the next group asks for a new one. */
    fun left(c: Context) {
        if (PushPlatform.available(c)) PushPlatform.giveUp(c)
    }

    /** A push arrived: nothing here opens its body yet. */
    fun received() {
        Log.i(TAG, "push: a push arrived, and nothing here opens it yet")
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
