// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.graphics.Bitmap
import android.graphics.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The outlines of the devices and of the switches, as the phone and the watch draw them. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w200dp-h200dp-xhdpi")
class GlyphTest {
    @get:Rule val compose = createComposeRule()

    private val forms = listOf("laptop", "desktop", "phone", "tablet", "tv", "board", "server", "router", "console", "watch", "retro", "other")

    /** Draws each glyph alone and returns its pixels, by its name. */
    private fun pictures(names: List<String>, glyph: @Composable (String) -> Unit): Map<String, List<Int>> {
        val shown = mutableStateOf(names.first())
        compose.setContent { key(shown.value) { glyph(shown.value) } }
        return names.associateWith { name ->
            shown.value = name
            compose.waitForIdle()
            val view = (compose.onRoot().fetchSemanticsNode().root as ViewRootForTest).view
            val picture = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
            compose.runOnUiThread { view.draw(Canvas(picture)) }
            IntArray(SIDE * SIDE).also { picture.getPixels(it, 0, SIDE, 0, 0, SIDE, SIDE) }.toList()
        }
    }

    /** Every form has an outline of its own, in the colour asked for; an unknown form is drawn as other. */
    @Test
    fun everyFormHasItsOutline() {
        val color = Color(0xFF3366CC)
        val drawn = pictures(forms + "no such form") { FormGlyph(it, color, (SIDE / 2).dp) }
        for (form in forms) assertTrue("$form draws nothing in its colour", drawn.getValue(form).count { it == color.toArgb() } > SIDE)
        assertEquals("two forms look the same", forms.size, forms.map { drawn.getValue(it) }.toSet().size)
        assertEquals(drawn["other"], drawn["no such form"])
    }

    /** So has every switch, and a speaker that is off is not one that is on. */
    @Test
    fun everySwitchHasItsOutline() {
        val color = Color(0xFFCC3300)
        val names = listOf("house", "globe", "speaker", "speaker-off")
        val drawn = pictures(names) { SwitchGlyph(it, color, (SIDE / 2).dp) }
        for (name in names) assertTrue("$name draws nothing in its colour", drawn.getValue(name).count { it == color.toArgb() } > SIDE)
        assertEquals("two switches look the same", names.size, drawn.values.toSet().size)
    }

    private companion object {
        /** The side of a drawn glyph in pixels: 48 dp at two pixels each. */
        const val SIDE = 96
    }
}
