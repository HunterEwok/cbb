// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.util.Log
import androidx.core.content.edit
import com.google.firebase.FirebaseApp
import com.google.firebase.messaging.FirebaseMessaging
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import tools.cbb.kit.Push

/**
 * The full build's push platform: Firebase Cloud Messaging (env 3). The
 * project's Firebase app comes from google-services.json beside the app's
 * build.gradle.kts through Google's services plugin, and Firebase starts on
 * its own; a build without the file has no push, and Settings offers none.
 * FCM registers nothing until push is turned on (the manifest's
 * `firebase_messaging_auto_init_enabled` is false). The F-Droid
 * build's (src/fdroid) is UnifiedPush.
 *
 * FCM registers by the app's Firebase installation ID (the manifest's
 * `firebase_messaging_installation_id_enabled`): [FirebaseMessaging.register]
 * and [FirebaseMessaging.unregister] start the work, and the token itself
 * comes to [PushMessages.onRegistered], also when FCM changes it on its own.
 */
object PushPlatform {
    private const val TAG = "cbb"
    const val env = Push.Env.FCM
    private const val OWED = "push.give_up_owed"

    private fun prefs(c: Context) = c.getSharedPreferences("push", Context.MODE_PRIVATE)

    /** Whether this build can get push: one with the project's Firebase app. */
    fun available(c: Context): Boolean = app(c) != null && !Tv.isTv(c)

    private fun app(c: Context): FirebaseApp? = FirebaseApp.getApps(c).firstOrNull()

    fun start(c: Context) {
        app(c) ?: return
        // A token is wanted again: a deletion still owed is moot.
        prefs(c).edit { remove(OWED) }
        // Off the main thread: turning auto-init on registers at once when
        // the installation's token wants refreshing, and that waits for the
        // Firebase installation ID, which Firebase refuses on the main thread.
        worker.execute {
            runCatching {
                val m = FirebaseMessaging.getInstance()
                m.isAutoInitEnabled = true
                // The token comes to PushMessages.onRegistered.
                m.register().addOnFailureListener { PushSetup.failed(c, it) }
            }.onFailure { PushSetup.failed(c, it) }
        }
    }

    /** The one thread that turns registration on, in order. */
    private val worker = java.util.concurrent.Executors.newSingleThreadExecutor()

    /**
     * A removal was applied: nothing to do on FCM, whose token only the push
     * service reaches (a UnifiedPush endpoint is taken anew).
     */
    fun newEndpoint(c: Context) = Unit

    /**
     * The phone left its last group: the token goes; the next group asks for
     * a new one. A deletion that fails (the phone offline) is owed and tried
     * again at the next start ([owed]).
     */
    fun giveUp(c: Context) {
        app(c) ?: return
        prefs(c).edit { putBoolean(OWED, true) }
        FirebaseMessaging.getInstance().unregister()
            .addOnSuccessListener { prefs(c).edit { remove(OWED) } }
            .addOnFailureListener { Log.e(TAG, "push: the FCM token was not deleted; tried again at the next start", it) }
    }

    /** Whether a deletion of the token is still owed from leaving the last group. */
    fun owed(c: Context): Boolean = prefs(c).getBoolean(OWED, false)

    fun stop(c: Context) {
        app(c) ?: return
        val m = FirebaseMessaging.getInstance()
        m.isAutoInitEnabled = false
        m.unregister().addOnFailureListener { Log.e(TAG, "push: the FCM token was not deleted", it) }
    }
}

/** FCM's messages: the token, and the data messages of the push service (body "c", challenge "k"). */
class PushMessages : FirebaseMessagingService() {
    override fun onRegistered(token: String) {
        PushSetup.got(applicationContext, PushSetup.Token(token.toByteArray(), null))
    }

    override fun onMessageReceived(message: RemoteMessage) {
        PushSetup.received(applicationContext, Push.data(message.data))
    }
}
