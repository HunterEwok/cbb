// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/**
 * The app as it is shipped (shrunk by R8, with the core built for the
 * device) on a phone that never ran it: it opens its core and its engine,
 * learns that it is in no group and offers to create one or to join one.
 */
@RunWith(AndroidJUnit4::class)
class StartTest {
    @get:Rule val compose = createAndroidComposeRule<MainActivity>()

    @Before
    fun alone() {
        assumeTrue("the bench's phone suite runs GroupTest on a group", Bench.address == null)
    }

    @Test
    fun aNewPhoneOffersToCreateAGroup() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val model = (context.applicationContext as CBBApp).model
        compose.waitForIdle()
        assertEquals("the app says ${model.message}", AppModel.Phase.START, model.phase)
        compose.onNodeWithText(context.getString(R.string.create_group)).assertIsDisplayed()
    }
}
