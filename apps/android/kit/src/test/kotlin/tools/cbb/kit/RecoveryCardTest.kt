// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.EngineConfig
import cbb.api.v1.Event
import cbb.api.v1.HostCard
import cbb.api.v1.Request
import java.nio.file.Files
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertTrue

/**
 * The recovery key on a YubiKey (RecoveryCard): the core's refusals reach
 * the app as kinds it explains, and a card that leaves mid-step is a refusal
 * of the core, not a crash; the engine's host.card carries each APDU through
 * the host's transmit. The card's own steps are checked on the core's fake
 * card (TestFFIPhoneYubiKey). The same as the Swift kit's RecoveryCardTests.
 */
class RecoveryCardTest {
    @Test
    fun kindsOfTheCoresMessages() {
        val cases = listOf(
            "wrong PIN for the YubiKey; 2 attempts left before it is blocked" to RecoveryCard.Kind.WRONG_PIN,
            "the YubiKey's PIN is blocked: unblock it with its PUK (ykman piv access unblock-pin)" to RecoveryCard.Kind.BLOCKED,
            "cbb keeps the recovery key on a YubiKey 5 with firmware 5.3 or later" to RecoveryCard.Kind.OLD_FIRMWARE,
            "this YubiKey holds no recovery key of cbb" to RecoveryCard.Kind.NO_KEY,
            "this YubiKey already holds this group's recovery key: cbb opens it and never seals it again" to RecoveryCard.Kind.HOLDS_ONE,
            "every retired PIV slot of this YubiKey is in use" to RecoveryCard.Kind.NO_FREE_SLOT,
            "this YubiKey holds two recovery keys for this group: cbb does not choose between them" to RecoveryCard.Kind.TWO_SLOTS,
            "set a PIN-protected management key in YubiKey Manager first" to RecoveryCard.Kind.MANAGEMENT_KEY,
            "the YubiKey left the phone: hold it still until it is done (code 1)" to RecoveryCard.Kind.CARD,
        )
        for ((message, kind) in cases) {
            val f = RecoveryCard.Failure.of(message, "")
            assertEquals(kind, f.kind, message)
            assertEquals(message, f.reason)
        }
        assertEquals(2, RecoveryCard.Failure.of(cases[0].first, "").left)
        assertEquals("yubikey: x: y", RecoveryCard.Failure.of("x", "y").message)
    }

    @Test
    fun aCardThatLeavesIsACardFailure() {
        var sent = 0
        val f = assertFailsWith<RecoveryCard.Failure> {
            onCard({
                sent++
                throw java.io.IOException("gone")
            }) { it.call(Request(host_card = HostCard(open_ = HostCard.Open(pin = "123456"), transport = "apdu", group = GROUP))) }
        }
        assertEquals(RecoveryCard.Kind.CARD, f.kind)
        assertTrue("left the phone" in f.reason, f.reason)
        assertEquals(1, sent, "the core stops at the first APDU the card does not answer")
    }

    @Test
    fun aCardWithoutPIVIsRefused() {
        val noPIV = { _: ByteArray -> byteArrayOf(0x6a, 0x82.toByte()) }
        assertFailsWith<RecoveryCard.Failure> {
            onCard(noPIV) { it.call(Request(host_card = HostCard(open_ = HostCard.Open(pin = "123456"), transport = "apdu", group = GROUP))) }
        }
        assertFailsWith<RecoveryCard.Failure> {
            onCard(noPIV) {
                it.call(Request(host_card = HostCard(seal = HostCard.Seal(pin = "123456", recovery = "a typo"), transport = "apdu", group = GROUP)))
            }
        }
    }

    /**
     * Runs [block] on an engine of no group whose card answers with [card],
     * as the app's onCard does: the core's refusal becomes a RecoveryCard.Failure.
     */
    private fun onCard(card: (ByteArray) -> ByteArray, block: (Engine) -> Unit) {
        val dir = Files.createTempDirectory("cbb-card").toFile()
        val host = object : Engine.Host {
            override fun sign(key: ByteArray, digest: ByteArray): ByteArray = error("no key")

            override fun event(event: Event) {}

            override fun log(line: String) {}

            override fun transmit(apdu: ByteArray, cap: Int): ByteArray? = card(apdu)
        }
        try {
            Engine.open(EngineConfig(dir = dir.path), host).use {
                try {
                    block(it)
                } catch (e: Engine.Failure) {
                    throw RecoveryCard.Failure.of(e.error.message, e.error.details)
                }
            }
        } finally {
            dir.deleteRecursively()
        }
    }

    private companion object {
        /** A group's tag, as the app names the group's slot. */
        const val GROUP = "0123456789abcdef"
    }
}
