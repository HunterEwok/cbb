// SPDX-License-Identifier: AGPL-3.0-only

package tools.cbb

import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.ConscryptMode

/**
 * Send as a secret is the user's explicit choice: Share and the selection
 * menu offer it beside Send for a text, and the icon's long press has it as a
 * shortcut. Nothing here needs TLS, so Robolectric's Conscrypt stays off.
 */
@RunWith(AndroidJUnit4::class)
@Config(sdk = [35])
@ConscryptMode(ConscryptMode.Mode.OFF)
class SendAsSecretTest {
    private val context = ApplicationProvider.getApplicationContext<Context>()

    private fun targets(intent: Intent): Set<String> =
        context.packageManager.queryIntentActivities(intent.setPackage(context.packageName), PackageManager.MATCH_ALL)
            .map { it.activityInfo.name }.toSet()

    @Test
    fun shareAndTheSelectionMenuOfferBoth() {
        val both = setOf(OutsideSendActivity::class.java.name, OutsideSecretActivity::class.java.name)
        assertEquals(both, targets(Intent(Intent.ACTION_SEND).setType("text/plain")) intersect both)
        assertEquals(both, targets(Intent(Intent.ACTION_PROCESS_TEXT).setType("text/plain")) intersect both)
        // Images and files have no secret: only Send takes them.
        assertTrue(OutsideSecretActivity::class.java.name !in targets(Intent(Intent.ACTION_SEND).setType("image/png")))
    }

    @Test
    fun theIconsShortcutSendsAsASecret() {
        val xml = context.resources.getXml(R.xml.shortcuts)
        var found = false
        while (xml.next() != org.xmlpull.v1.XmlPullParser.END_DOCUMENT) {
            if (xml.eventType == org.xmlpull.v1.XmlPullParser.START_TAG && xml.name == "intent") {
                val target = xml.getAttributeValue("http://schemas.android.com/apk/res/android", "targetClass")
                if (target == OutsideSecretActivity::class.java.name) found = true
            }
        }
        assertTrue("a shortcut opens OutsideSecretActivity", found)
    }
}
