// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import cbb.api.v1.CreateScreen
import cbb.api.v1.MoveScreen
import cbb.api.v1.Screen
import cbb.api.v1.ScreenInput
import com.squareup.moshi.Moshi
import com.squareup.wire.WireJsonAdapterFactory
import java.io.File

/** A screen as an example ends a step with it, and the new recovery key that the app keeps while the step lasts. */
internal data class Example(val screen: Screen, val key: RecoverySheet?)

/** The examples of the shared screens (screens/examples, docs/screens.md). */
internal object Examples {
    /** A clock that stands nine minutes before the codes of the examples end (expiresMs). */
    val clock = { 1_798_790_400_000 - 9 * 60_000 }

    private val json = Moshi.Builder().add(WireJsonAdapterFactory()).build()

    private inline fun <reified T> message(of: Any?): T = json.adapter(T::class.java).fromJsonValue(of)!!

    private fun keyOf(screen: Screen) = (screen.move?.key ?: screen.create?.key)?.takeIf { it.text.isNotEmpty() }?.let(::RecoverySheet)

    private fun maps(of: Any?) = (of as List<*>).map { it as Map<*, *> }

    /** Each screen of a file once, in the file's order, without its number. */
    fun read(file: String): List<Example> {
        val all = json.adapter(Any::class.java).fromJson(File("../../../screens/examples/$file.json").readText()) as Map<*, *>
        val begins = all["begins"] as? Map<*, *>
        val shown = LinkedHashMap<Screen, Example>()
        for (example in maps(all["examples"])) {
            // A beginning may bring the key, and has inputs only.
            var key = (begins?.get(example["begin"]) as? List<*>).orEmpty().firstNotNullOfOrNull {
                message<ScreenInput>(it).answer?.process_state?.show_recovery?.takeIf { r -> r.text.isNotEmpty() }?.let(::RecoverySheet)
            }
            for (step in maps(example["steps"])) {
                val screen = message<Screen>(step["screen"] ?: continue).copy(version = 0)
                key = keyOf(screen) ?: key
                val keeps = screen.move?.step == MoveScreen.Step.NEW_KEY || screen.create?.step == CreateScreen.Step.KEY
                shown.getOrPut(screen) { Example(screen, key.takeIf { keeps }) }
            }
        }
        return shown.values.toList()
    }
}
