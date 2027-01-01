// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.util.Base64
import androidx.core.content.edit
import org.unifiedpush.android.connector.FailedReason
import org.unifiedpush.android.connector.INSTANCE_DEFAULT
import org.unifiedpush.android.connector.PushService
import org.unifiedpush.android.connector.UnifiedPush
import org.unifiedpush.android.connector.data.PushEndpoint
import org.unifiedpush.android.connector.data.PushMessage
import tools.cbb.kit.Push

/**
 * The F-Droid build's push platform: UnifiedPush, through the
 * distributor the user installed (ntfy or another). The endpoint and the
 * app's RFC 8291 keys are the token; the distributor decrypts each message.
 * Without a distributor Settings says how to get one. The full build's
 * (src/full) is FCM.
 */
object PushPlatform {
    private const val INSTANCE = "push.instance"

    fun available(c: Context): Boolean = !Tv.isTv(c)

    private fun prefs(c: Context) = c.getSharedPreferences("push", Context.MODE_PRIVATE)

    /**
     * The distributor's instance this app now uses: a new one after each
     * group left (giveUp), so the endpoint its members knew dies.
     */
    fun instance(c: Context): String = prefs(c).getString(INSTANCE, null) ?: INSTANCE_DEFAULT

    /**
     * Registers with the distributor in use, or the default one. Choosing the
     * default may show the distributor's screen, which takes an activity: from
     * the background (a group's change) only a distributor already in use is
     * taken, and the next launch of the app chooses one.
     */
    fun start(c: Context) {
        val activity = c.activity()
        if (activity == null) {
            if (UnifiedPush.getAckDistributor(c) != null) UnifiedPush.register(c, instance(c))
            return
        }
        UnifiedPush.tryUseCurrentOrDefaultDistributor(activity) { ok ->
            if (ok) {
                UnifiedPush.register(c, instance(c))
            } else {
                PushSetup.lost(c, c.getString(R.string.push_no_distributor))
            }
        }
    }

    private tailrec fun Context.activity(): Activity? = when (this) {
        is Activity -> this
        is ContextWrapper -> baseContext.activity()
        else -> null
    }

    /**
     * The phone left its last group: the endpoint goes, and the next start
     * registers a new instance, so the left group's members hold an address
     * that reaches nothing.
     */
    fun giveUp(c: Context) {
        val old = instance(c)
        prefs(c).edit { putString(INSTANCE, "cbb-" + java.util.UUID.randomUUID().toString()) }
        UnifiedPush.unregister(c, old)
    }

    fun stop(c: Context) {
        UnifiedPush.unregister(c, instance(c))
    }

    /** Never owed here: unregistering is the distributor's at once. */
    fun owed(c: Context): Boolean = false
}

/** The distributor's events: a new endpoint, a message, the endpoint gone. */
class PushMessages : PushService() {
    override fun onNewEndpoint(endpoint: PushEndpoint, instance: String) {
        // An endpoint of an instance this app left is not its address any more.
        if (instance != PushPlatform.instance(applicationContext)) return
        val keys = endpoint.pubKeySet ?: return PushSetup.lost(applicationContext)
        val flags = Base64.URL_SAFE or Base64.NO_WRAP or Base64.NO_PADDING
        val up = Push.Token.UnifiedPush(endpoint.url, Base64.decode(keys.pubKey, flags), Base64.decode(keys.auth, flags))
        PushSetup.got(applicationContext, up)
    }

    override fun onMessage(message: PushMessage, instance: String) {
        // A message the distributor could not decrypt is not ours to read.
        if (!message.decrypted) return
        if (instance != PushPlatform.instance(applicationContext)) return
        PushSetup.received(applicationContext, Push.isLoud(message.content))
    }

    override fun onRegistrationFailed(reason: FailedReason, instance: String) {
        if (instance != PushPlatform.instance(applicationContext)) return
        PushSetup.failed(applicationContext, IllegalStateException("the distributor gave no endpoint: $reason"))
    }

    override fun onUnregistered(instance: String) {
        if (instance != PushPlatform.instance(applicationContext)) return
        PushSetup.lost(applicationContext)
    }
}
