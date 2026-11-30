// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.util.Log
import androidx.core.content.edit
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions
import com.google.firebase.messaging.FirebaseMessaging
import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import tools.cbb.kit.Push

/**
 * The full build's push platform: Firebase Cloud Messaging (env 3). The
 * project's Firebase app is named by the build (`cbb.firebase.*` in
 * gradle.properties or -P, never a google-services.json in the repository);
 * a build without one has no push, and Settings offers none. The F-Droid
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

    private fun options(): FirebaseOptions? {
        if (BuildConfig.FIREBASE_APP_ID.isEmpty() || BuildConfig.FIREBASE_PROJECT_ID.isEmpty()) return null
        return FirebaseOptions.Builder()
            .setApplicationId(BuildConfig.FIREBASE_APP_ID)
            .setProjectId(BuildConfig.FIREBASE_PROJECT_ID)
            .setApiKey(BuildConfig.FIREBASE_API_KEY)
            .setGcmSenderId(BuildConfig.FIREBASE_SENDER_ID)
            .build()
    }

    /** Whether this build can get push: one with the project's Firebase app. */
    fun available(c: Context): Boolean = options() != null && !Tv.isTv(c)

    private fun app(c: Context): FirebaseApp? {
        val o = options() ?: return null
        return FirebaseApp.getApps(c).firstOrNull() ?: FirebaseApp.initializeApp(c.applicationContext, o)
    }

    fun start(c: Context) {
        app(c) ?: return
        // A token is wanted again: a deletion still owed is moot.
        prefs(c).edit { remove(OWED) }
        val m = FirebaseMessaging.getInstance()
        m.isAutoInitEnabled = true
        // The token comes to PushMessages.onRegistered.
        m.register().addOnFailureListener { PushSetup.failed(c, it) }
    }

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
