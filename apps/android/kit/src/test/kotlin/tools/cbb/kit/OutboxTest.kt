// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.MediaPart
import java.io.ByteArrayInputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.nio.file.Files
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertTrue
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject

class OutboxTest {
    private val temp = Files.createTempDirectory("cbb-kit-outbox").toFile()

    @AfterTest
    fun erase() {
        temp.deleteRecursively()
    }

    private var clock = 1_800_000_000_000L
    private val box by lazy { Outbox(File(temp, "outbox")) { clock } }

    private class Given(override val name: String, private val bytes: ByteArray? = null, private val inside: List<Given> = emptyList()) : Outbox.Source {
        override val dir get() = bytes == null
        override fun open(): InputStream = ByteArrayInputStream(bytes)
        override fun children() = inside
    }

    private fun file(name: String, text: String = name) = Given(name, text.encodeToByteArray())

    @Test
    fun aChoiceWaitsWholeWithItsFolders() {
        val draft = box.draft()
        draft.add(file("report.pdf"))
        draft.add(Given("Trip", inside = listOf(file("b.txt"), Given("empty"), file("a:b"), file("a_b"))))
        draft.add(file("Report.pdf"))
        assertEquals(emptyList(), box.lots().map { it.id }, "nobody sends a part of a choice")
        val lot = draft.finish()
        assertEquals(draft.id, lot.id)
        val again = Outbox(File(temp, "outbox")) { clock }.lots().single()
        assertEquals(lot.parts, again.parts)
        assertEquals(listOf("report.pdf", "Trip", "Trip/a_b", "Trip/a_b (2)", "Trip/b.txt", "Trip/empty", "Report (2).pdf"), again.parts.map { it.path })
        assertEquals(listOf("Trip", "Trip/empty"), again.parts.filter { it.dir }.map { it.path })
        for (p in again.parts.filter { !it.dir }) assertEquals(p.size, File(p.file_).length())
        assertEquals("a:b", File(again.parts[2].file_).readText())
        box.remove(again)
        assertEquals(0, box.lots().size)
    }

    @Test
    fun aChoiceThatCannotBeReadLeavesNothing() {
        val draft = box.draft()
        draft.add(file("one"))
        val broken = object : Outbox.Source {
            override val name = "cloud"
            override val dir = false
            override fun open(): InputStream = throw SecurityException("not yours")
            override fun children() = emptyList<Outbox.Source>()
        }
        assertFailsWith<Outbox.Failure.Unread> { draft.add(broken) }
        assertFailsWith<Outbox.Failure.Unread> { draft.finish() }
        draft.drop()
        assertEquals(0, File(temp, "outbox").list()!!.size)
        val none = box.draft()
        assertFailsWith<Outbox.Failure.Nothing> { none.finish() }
    }

    @Test
    fun whatIsTooLargeOrTooDeepDoesNotGo() {
        val draft = Outbox(File(temp, "small"), most = 10).draft()
        draft.add(file("six", "123456"))
        assertFailsWith<Outbox.Failure.TooLarge> { draft.add(file("more", "12345")) }
        fun deep(n: Int): Given = if (n == 0) file("x") else Given("d".repeat(700), inside = listOf(deep(n - 1)))
        assertFailsWith<Outbox.Failure.LongPath> { box.draft().add(deep(30)) }
        val many = Given("many", inside = (0..Outbox.MAX_PARTS).map { Given("d$it") })
        assertFailsWith<Outbox.Failure.TooMany> { box.draft().add(many) }
    }

    @Test
    fun whatNobodySentGoesAfterADay() {
        val lot = box.draft().apply { add(file("old")) }.finish()
        val copying = box.draft()
        box.clean()
        assertEquals(listOf(lot.id), box.lots().map { it.id })
        clock += Outbox.COPYING + 1
        box.clean()
        assertFailsWith<IOException>("its copying was broken off") { copying.add(file("late")) }
        assertEquals(1, box.lots().size)
        clock += Outbox.KEPT
        box.clean()
        assertEquals(0, box.lots().size)
    }

    @Test
    fun namesAreOnesEverySystemTakes() {
        for (case in Interop.read("media-names.json").jsonArray) {
            val (name, clean) = case.jsonObject.str("name") to case.jsonObject.str("clean")
            assertEquals(clean, FileNames.clean(name), name)
        }
        assertEquals("_", FileNames.clean("\ud800"), "a half of a character is none")
    }

    @Test
    fun openFilesAreOnlyThoseOfTheirFolder() {
        val root = File(temp, "opened")
        val open = OpenedFiles(root)
        assertFalse(open.into.exists())
        open.into.mkdir()
        val mine = File(open.into, "a").apply { writeText("a") }
        open.opened(listOf(MediaPart(path = "a", file_ = mine.path), MediaPart(path = "b", file_ = File(temp, "b").path), MediaPart(path = "d", dir = true)))
        assertEquals(listOf("a"), open.files.map { it.path })
        open.close()
        assertFalse(mine.exists())
        OpenedFiles(root)
        OpenedFiles.closeAll(root)
        assertTrue(!root.exists())
    }
}
