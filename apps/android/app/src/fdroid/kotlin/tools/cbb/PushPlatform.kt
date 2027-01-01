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
import org.unifiedpush.android.connector.keys.DefaultKeyManager
import org.unifiedpush.android.connector.keys.KeyManager
import tools.cbb.kit.Push
import java.util.concurrent.Executors

/**
 * The F-Droid build's push platform: UnifiedPush, through the
 * distributor the user installed (ntfy or another). The endpoint and the
 * app's RFC 8291 keys are the token; the distributor decrypts each message.
 * Without a distributor Settings says how to get one. The full build's
 * (src/full) is FCM.
 */
object PushPlatform {
    private const val INSTANCE = "push.instance"

    /** The key that the instance is registered under, empty without one. */
    private const val UNDER = "vapid.under"

    /** Who keeps the phone's RFC 8291 keys: the connector, in the key store, which a test on the host has not. */
    internal var keys: (Context) -> KeyManager = { DefaultKeyManager(it) }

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
            if (UnifiedPush.getAckDistributor(c) != null) register(c)
            return
        }
        UnifiedPush.tryUseCurrentOrDefaultDistributor(activity) { ok ->
            if (ok) {
                register(c)
            } else {
                PushSetup.lost(c, c.getString(R.string.push_no_distributor))
            }
        }
    }

    /** One after another, and off the main thread: a registration waits for the key. */
    private val worker = Executors.newSingleThreadExecutor { r -> Thread(r, "push register").apply { isDaemon = true } }

    /** Waits for the registrations that were asked for, in tests. */
    internal fun idle() {
        worker.submit {}.get()
    }

    /** Registers under the key of now, unless the group is left or push turned off by then. */
    internal fun register(context: Context) {
        val c = context.applicationContext
        val at = instance(c)
        worker.execute {
            try {
                val key = PushKey.current(c)
                synchronized(this) {
                    if (instance(c) == at && PushSetup.wanted(c)) register(c, key)
                }
            } catch (e: Exception) {
                PushSetup.failed(c, e)
            }
        }
    }

    /**
     * Registers under [key], so that the endpoint takes only the push
     * service's posts; a distributor that knows nothing of it passes it over.
     * An endpoint stays with the key that it was made for: another key gets
     * an instance of its own.
     */
    internal fun register(c: Context, key: String?) {
        val old = instance(c).takeIf { (key ?: "") != prefs(c).getString(UNDER, "") }
        if (old != null) {
            another(c)
            prefs(c).edit { putString(UNDER, key ?: "") }
        }
        UnifiedPush.register(c, instance(c), vapid = key, keyManager = keys(c))
        // Only now: without any registration the connector forgets which distributor it has.
        if (old != null) UnifiedPush.unregister(c, old, keys(c))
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
    fun giveUp(c: Context) = synchronized(this) {
        val old = instance(c)
        another(c)
        UnifiedPush.unregister(c, old, keys(c))
    }

    private fun another(c: Context) = prefs(c).edit { putString(INSTANCE, "cbb-" + java.util.UUID.randomUUID().toString()) }

    fun stop(c: Context) = synchronized(this) { UnifiedPush.unregister(c, instance(c), keys(c)) }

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
        if (reason == FailedReason.VAPID_REQUIRED) PushKey.missed(applicationContext)
        PushSetup.failed(applicationContext, IllegalStateException("the distributor gave no endpoint: $reason"))
    }

    override fun onUnregistered(instance: String) {
        if (instance != PushPlatform.instance(applicationContext)) return
        PushSetup.lost(applicationContext)
    }
}
