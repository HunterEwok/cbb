// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.DevicesArrange
import cbb.api.v1.DevicesViewResult
import cbb.api.v1.Tile
import cbb.api.v1.Why
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okio.ByteString.Companion.decodeHex
import java.io.File
import cbb.api.v1.Collection as TileCollection
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertTrue

class ArrangementTest {
    private fun ref(o: JsonObject): Arrangement.Ref =
        o["device"]?.let { Arrangement.Ref.Device(it.jsonPrimitive.content) }
            ?: Arrangement.Ref.Collection(o.getValue("collection").jsonPrimitive.content)

    private fun op(o: JsonObject): Arrangement.Op? {
        fun s(k: String) = o.getValue(k).jsonPrimitive.content
        return when (s("op")) {
            "move" -> Arrangement.Op.Move(ref(o.getValue("item").jsonObject), (o["before"] as? JsonObject)?.let(::ref))
            "into" -> Arrangement.Op.Into(s("device"), s("collection"))
            "out" -> Arrangement.Op.Out(s("device"))
            "new" -> Arrangement.Op.New(s("name"), o["devices"]?.jsonArray?.map { it.jsonPrimitive.content } ?: emptyList())
            "rename" -> Arrangement.Op.Rename(s("collection"), s("name"))
            "ungroup" -> Arrangement.Op.Ungroup(s("collection"))
            "reset" -> Arrangement.Op.Reset
            else -> null
        }
    }

    /** A vector's device name as an ID in hex: its UTF-8 bytes. */
    private fun hex(name: String): String = name.toByteArray().joinToString("") { "%02x".format(it) }

    private fun tile(o: JsonObject): Tile =
        o["device"]?.let { Tile(device = hex(it.jsonPrimitive.content).decodeHex()) }
            ?: Tile(collection = TileCollection(id = o.getValue("collection").jsonPrimitive.content))

    /** The change as devices.arrange takes it, read straight from the vector. */
    private fun want(o: JsonObject): DevicesArrange {
        fun s(k: String) = o.getValue(k).jsonPrimitive.content
        fun d(k: String) = hex(s(k)).decodeHex()
        return when (s("op")) {
            "move" -> DevicesArrange(move = DevicesArrange.Move(item = tile(o.getValue("item").jsonObject), before = (o["before"] as? JsonObject)?.let(::tile)))
            "into" -> DevicesArrange(into = DevicesArrange.Into(device = d("device"), collection = s("collection")))
            "out" -> DevicesArrange(out_ = DevicesArrange.Out(device = d("device")))
            "new" -> DevicesArrange(new = DevicesArrange.New(name = s("name"), devices = o["devices"]?.jsonArray?.map { hex(it.jsonPrimitive.content).decodeHex() } ?: emptyList()))
            "rename" -> DevicesArrange(rename = DevicesArrange.Rename(collection = s("collection"), name = s("name")))
            "ungroup" -> DevicesArrange(ungroup = DevicesArrange.Ungroup(collection = s("collection")))
            else -> DevicesArrange(reset = DevicesArrange.Reset())
        }
    }

    /**
     * Each change of testdata/arrangement/vectors.json goes to the engine as
     * devices.arrange names it; the engine hands it to cbb_core::arrange
     * (engine/src/v06/convert.rs checks that the core reads every kind).
     */
    @Test
    fun changesGoAsTheEngineTakesThem() {
        val text = File(Interop.dir.parentFile, "arrangement/vectors.json").readText()
        var n = 0
        for (c in Json.parseToJsonElement(text).jsonObject.getValue("cases").jsonArray) {
            for (raw in c.jsonObject.getValue("ops").jsonArray) {
                val o = raw.jsonObject
                val parsed = op(o) ?: continue
                val named = when (parsed) {
                    is Arrangement.Op.Move -> parsed.copy(item = named(parsed.item), before = parsed.before?.let(::named))
                    is Arrangement.Op.Into -> parsed.copy(device = hex(parsed.device))
                    is Arrangement.Op.Out -> parsed.copy(device = hex(parsed.device))
                    is Arrangement.Op.New -> parsed.copy(devices = parsed.devices.map(::hex))
                    else -> parsed
                }
                assertEquals(want(o), Arrangement.request(named), c.jsonObject.getValue("name").jsonPrimitive.content)
                n++
            }
        }
        assertTrue(n > 10)
    }

    private fun named(r: Arrangement.Ref): Arrangement.Ref = if (r is Arrangement.Ref.Device) Arrangement.Ref.Device(hex(r.id)) else r

    /** The engine's view reads as tiles by their devices' IDs. */
    @Test
    fun readsTheView() {
        val why = Why(code = "muted")
        val v = Arrangement.view(
            DevicesViewResult(
                tiles = listOf(
                    Tile(device = "0a".decodeHex()),
                    Tile(collection = TileCollection(id = "c1", name = "Desk", devices = listOf("0b".decodeHex(), "0c".decodeHex()))),
                ),
                online = 1,
                others = 2,
                custom = true,
                warnings = listOf(why),
            ),
        )
        assertEquals(listOf(Arrangement.Item.Device("0a"), Arrangement.Item.Collection("c1", "Desk", listOf("0b", "0c"))), v.tiles)
        assertEquals(Arrangement.View(v.tiles, 1, 2, true, listOf(why)), v)
    }

    /** A tile that is neither a device nor a collection is left out; an empty view shows nothing. */
    @Test
    fun anEmptyTileIsLeftOut() {
        assertEquals(Arrangement.View(), Arrangement.view(DevicesViewResult()))
        assertEquals(Arrangement.View(), Arrangement.view(DevicesViewResult(tiles = listOf(Tile()))))
    }
}
