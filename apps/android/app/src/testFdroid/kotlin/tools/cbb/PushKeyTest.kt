// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.Application
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.unifiedpush.android.connector.FailedReason
import org.unifiedpush.android.connector.UnifiedPush
import org.unifiedpush.android.connector.data.PublicKeySet
import org.unifiedpush.android.connector.data.PushEndpoint
import org.unifiedpush.android.connector.keys.DefaultKeyManager
import org.unifiedpush.android.connector.keys.KeyManager
import tools.cbb.kit.Push
import tools.cbb.kit.Releases
import java.io.File
import java.util.Base64
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit

/** The key under which the phone registers at its distributor, and distributors with and without a use for it. */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
class PushKeyTest {
    private val context: Context get() = ApplicationProvider.getApplicationContext()
    private val prefs get() = context.getSharedPreferences("push", Context.MODE_PRIVATE)
    private val service by lazy { Robolectric.buildService(PushMessages::class.java).create().get() }

    /** The same signed files as Go's and the core's tests read. */
    private val vectors = Json.parseToJsonElement(File("../../../testdata/interop/go-release-vapid.json").readText()).jsonObject
    private val now = vectors.getValue("now_ms").jsonPrimitive.long
    private val roots = vectors.getValue("roots").jsonArray.map { Releases.Key.fromJson(it.jsonObject) }

    private fun case(name: String) = vectors.getValue("cases").jsonArray.map { it.jsonObject }.single { it.getValue("name").jsonPrimitive.content == name }
    private fun file(name: String) = Releases.File(case(name).getValue("keys").toString().toByteArray())
    private fun keys(name: String) = case(name).getValue("vapid").jsonArray.map { e: JsonElement -> e.jsonPrimitive.content }

    /** The endpoints that the engine hears. */
    private val heard = LinkedBlockingQueue<String>()

    /** The registrations that went out. */
    private fun asked(what: String = "REGISTER") =
        shadowOf(context as Application).broadcastIntents.filter { it.action == "org.unifiedpush.android.distributor.$what" }

    /**
     * A distributor: it gives an endpoint for a registration, unless it takes
     * only those with a key. It answers the last one and gives back its key.
     */
    private fun distributor(onlyWithKey: Boolean): String? {
        val asked = asked().last()
        assertEquals("org.example.distributor", asked.`package`)
        val key = asked.getStringExtra("vapid")
        val instance = PushPlatform.instance(context)
        if (onlyWithKey && key == null) {
            service.onRegistrationFailed(FailedReason.VAPID_REQUIRED, instance)
        } else {
            val flat = Base64.getUrlEncoder().withoutPadding()
            val own = PublicKeySet(flat.encodeToString(ByteArray(65) { 4 }), flat.encodeToString(ByteArray(16)))
            service.onNewEndpoint(PushEndpoint("https://push.example/$instance", own, false), instance)
        }
        return key
    }

    @Before
    fun push() {
        prefs.edit().clear().commit()
        PushPlatform.keys = { NoKeys }
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit().putBoolean(PushSetup.ON, true).commit()
        UnifiedPush.saveDistributor(context, "org.example.distributor")
        PushSetup.opened(context) { heard.add((it as? Push.Token.UnifiedPush)?.url.orEmpty()) }
    }

    @After
    fun left() {
        PushSetup.left(context)
        // The last that the engine hears of this test.
        while (heard.poll(20, TimeUnit.SECONDS) != "") continue
        PushPlatform.keys = { DefaultKeyManager(it) }
    }

    /** The phone's own keys, which no test here reads. */
    private object NoKeys : KeyManager {
        override fun decrypt(instance: String, sealed: ByteArray): ByteArray? = null

        override fun generate(instance: String) = Unit

        override fun getPublicKeySet(instance: String): PublicKeySet? = null

        override fun exists(instance: String) = true

        override fun delete(instance: String) = Unit
    }

    @Test
    fun theKeyComesFromTheSignedFileOnceADay() {
        var fetched = 0
        fun current(at: Long, name: String) = PushKey.current(context, at, roots) { file(name).also { fetched++ } }
        val (one, two) = keys("two keys while it changes")
        assertEquals(one, current(now, "one key"))
        assertEquals(one, current(now + 1000, "no push service"))
        assertEquals(1, fetched)
        // A day later the file is read again; one that does not check out changes nothing.
        val day = 24L * 3600 * 1000
        assertEquals(one, current(now + day, "another root"))
        assertEquals(one, PushKey.current(context, now + day, roots) { error("no network") })
        assertEquals(one, current(now + day, "two keys while it changes"))
        assertNotEquals(one, two)
        assertNull(current(now + 2 * day, "only the key of an older push service"))
    }

    @Test
    fun aDistributorThatKnowsNothingOfTheKeyGivesAnEndpoint() {
        for (key in listOf(null, keys("one key").single())) {
            PushPlatform.register(context, key)
            assertEquals(key, distributor(onlyWithKey = false))
            assertEquals("https://push.example/${PushPlatform.instance(context)}", heard.poll(20, TimeUnit.SECONDS))
            assertNull(PushSetup.problem)
        }
    }

    @Test
    fun aDistributorThatNeedsTheKeyGetsIt() {
        context.getSharedPreferences("settings", Context.MODE_PRIVATE).edit().putBoolean(Settings.ERROR_DETAILS, true).commit()
        assertNull(PushKey.current(context, now, roots) { file("no push service") })
        PushPlatform.register(context, null)
        distributor(onlyWithKey = true)
        assertTrue(PushSetup.problem, PushSetup.problem!!.contains("VAPID_REQUIRED"))
        // The next start asks for the key at once, not a day later.
        val key = PushKey.current(context, now + 1, roots) { file("one key") }
        PushPlatform.register(context, key)
        assertEquals(keys("one key").single(), distributor(onlyWithKey = true))
        assertEquals("https://push.example/${PushPlatform.instance(context)}", heard.poll(20, TimeUnit.SECONDS))
    }

    /** The app registers under the key of now, off the main thread, and not once push is off. */
    @Test
    fun theAppRegistersUnderTheKeyOfNow() {
        val key = keys("one key").single()
        prefs.edit().putString("vapid.key", key).putLong("vapid.asked", System.currentTimeMillis()).commit()
        val settings = context.getSharedPreferences("settings", Context.MODE_PRIVATE)
        settings.edit().putBoolean(PushSetup.ON, false).commit()
        PushPlatform.register(context)
        PushPlatform.idle()
        assertTrue(asked().isEmpty())
        settings.edit().putBoolean(PushSetup.ON, true).commit()
        PushPlatform.register(context)
        PushPlatform.idle()
        assertEquals(key, distributor(onlyWithKey = true))
        assertEquals("https://push.example/${PushPlatform.instance(context)}", heard.poll(20, TimeUnit.SECONDS))
    }

    /** An endpoint takes posts under the key that it was made for, so another key gets another one; the distributor stays. */
    @Test
    fun anotherKeyGetsAnotherEndpoint() {
        val (one, two) = keys("two keys while it changes")
        PushPlatform.register(context, one)
        val first = PushPlatform.instance(context)
        PushPlatform.register(context, one)
        assertEquals(first, PushPlatform.instance(context))
        PushPlatform.register(context, two)
        assertNotEquals(first, PushPlatform.instance(context))
        // Each registration went to it, one after the change too.
        PushPlatform.register(context, two)
        assertEquals(4, asked().size)
        assertEquals(asked()[0].getStringExtra("token"), asked("UNREGISTER").single().getStringExtra("token"))
        // What the distributor says of the one before is not about this phone's address.
        service.onUnregistered(first)
        assertEquals(two, distributor(onlyWithKey = true))
        assertEquals("https://push.example/${PushPlatform.instance(context)}", heard.poll(20, TimeUnit.SECONDS))
    }
}
