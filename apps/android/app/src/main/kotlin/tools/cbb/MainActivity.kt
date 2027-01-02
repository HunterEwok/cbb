// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.app.Application
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.SystemClock
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.launch

/** The app: one model for every screen, and later for the service and the tile. */
class CBBApp : Application() {
    val model: AppModel by lazy { AppModel(this) }

    override fun onCreate() {
        super.onCreate()
        runCatching { PushSetup.start(this) }.onFailure { PushSetup.failed(this, it) }
    }
}

class MainActivity : ComponentActivity() {
    private val model get() = (application as CBBApp).model

    /** The chosen language, before anything reads a string. */
    override fun attachBaseContext(base: Context) {
        super.attachBaseContext(Settings.localized(base))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // adb shell am start -n tools.cbb/tools.cbb.MainActivity --ez ShowErrorDetails true
        // Any app can start this activity with extras, so a release build
        // takes the switch in Settings only.
        if (model.settings.takesErrorDetailsExtra && intent.hasExtra(Settings.ERROR_DETAILS)) {
            model.settings.showsErrorDetails = intent.getBooleanExtra(Settings.ERROR_DETAILS, false)
        }
        enableEdgeToEdge()
        setContent { Root(model) }
        // An activity that Android makes again got its intent before.
        if (savedInstanceState == null) take(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        take(intent)
    }

    /**
     * What opened the app: a press on the notification about files, files that
     * another app shared (SendActivity), or a cbb:// link (docs/scenario.md,
     * ST7 and SV6). Any app can send it: each only opens a screen, which asks.
     */
    private fun take(intent: Intent) {
        // From the recent apps the same intent comes again.
        if (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0) return
        intent.getStringExtra(Notifier.EXTRA_FILES)?.let { model.openFiles(it) }
        SendActivity.sharedStreams(intent).takeIf { it.isNotEmpty() && model.group.hasGroup }?.let { model.share(it) }
        intent.takeIf { it.action == Intent.ACTION_VIEW }?.dataString?.let { model.link = it }
    }

    /**
     * The app itself opens another screen and waits for its answer, such as the
     * choice of files. The person who comes back from it entered already.
     */
    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun startActivityForResult(intent: Intent, requestCode: Int, options: Bundle?) {
        model.entry.leavesFor(SystemClock.elapsedRealtime())
        super.startActivityForResult(intent, requestCode, options)
    }

    override fun onStart() {
        super.onStart()
        // A copy that arrives goes on the clipboard while the app is in front.
        model.group.setForeground(true)
        model.shown()
        PushSetup.shown(this, model.group.hasGroup)
        // Turning the screen makes the activity again; that is no opening.
        if (!model.turning) {
            model.sentOnOpen = false
            model.entry.comes(SystemClock.elapsedRealtime())
        }
        model.turning = false
        model.apkUpdate.runIfDue()
    }

    override fun onStop() {
        model.turning = isChangingConfigurations
        if (!model.turning) model.entry.left(SystemClock.elapsedRealtime())
        model.group.setForeground(false)
        PushSetup.hidden()
        super.onStop()
    }

    override fun onResume() {
        super.onResume()
        // The prompt before the group's keys sign needs an activity in front.
        model.group.activity = this
        model.entry.asksFirst()
    }

    /**
     * Android lets an app read the clipboard only while one of its windows
     * has the focus: once each time the app comes to the front. A system
     * overlay that took the focus (the notification shade, a prompt) gives
     * it back without an opening.
     */
    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        // The lock has a window of its own, so the focus comes once it is gone.
        if (!hasFocus || model.sentOnOpen || model.entry.locked) return
        model.sentOnOpen = true
        lifecycleScope.launch { model.opened() }
    }

    override fun onPause() {
        if (model.group.activity === this) model.group.activity = null
        super.onPause()
    }
}
