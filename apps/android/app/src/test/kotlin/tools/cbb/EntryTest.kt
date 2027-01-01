// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** The entry to the app (ST8): when it asks the person, and when the lock goes. */
@RunWith(RobolectricTestRunner::class)
class EntryTest {
    private var asks = true
    private var questions = 0
    private var person = CompletableDeferred<Unit>()
    private val entry = Entry(CoroutineScope(Dispatchers.Unconfined), { asks }) {
        questions++
        person.await()
    }

    private fun comes(now: Long) {
        entry.comes(now)
        entry.asksFirst()
    }

    private fun confirms() {
        person.complete(Unit)
        person = CompletableDeferred()
    }

    @Test
    fun theLockGoesOnceThePersonConfirmedAndComesBackWithTheApp() {
        comes(0)
        assertTrue(entry.locked)
        assertEquals(1, questions)
        // The system's question may cover the app.
        entry.left(1)
        entry.comes(2)
        confirms()
        assertFalse(entry.locked)
        entry.left(10)
        comes(20)
        assertTrue(entry.locked)
        assertEquals(2, questions)
    }

    @Test
    fun afterACancelOnlyUnlockAsksAgain() {
        comes(0)
        person.completeExceptionally(Authenticator.Cancelled("no"))
        person = CompletableDeferred()
        assertTrue(entry.locked)
        entry.asksFirst()
        assertEquals(1, questions)
        entry.enter()
        entry.enter()
        assertEquals(2, questions)
        confirms()
        assertFalse(entry.locked)
    }

    @Test
    fun aDeviceWithNothingToAskWithOpensAtOnce() {
        asks = false
        comes(0)
        assertFalse(entry.locked)
        assertEquals(0, questions)
    }

    @Test
    fun whoChoseFilesForTheAppEnteredAlready() {
        comes(0)
        confirms()
        entry.leavesFor(1_000)
        entry.left(1_100)
        comes(60_000)
        assertFalse(entry.locked)
        // Not for as long as they like.
        entry.leavesFor(70_000)
        entry.left(70_100)
        comes(300_000)
        assertTrue(entry.locked)
        // Nor for one who never entered.
        person.completeExceptionally(Authenticator.Cancelled("no"))
        entry.leavesFor(300_100)
        entry.left(300_200)
        comes(300_300)
        assertTrue(entry.locked)
    }
}
