// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import cbb.api.v1.DevicesArrange
import cbb.api.v1.DevicesViewResult
import cbb.api.v1.Tile
import cbb.api.v1.Collection as TileCollection
import cbb.api.v1.Why
import okio.ByteString.Companion.decodeHex

/**
 * The device tiles as the engine answers devices.view and devices.arrange
 * (docs/apps.md, "What the member shows"; docs/api.md): the member keeps the
 * user's order and collections (`cbb_core::arrange`), and the apps only draw
 * them and send the user's changes. Devices are named by their IDs in hex.
 */
object Arrangement {
    /** A collection's name has at most so many bytes. */
    const val MAX_NAME = 64

    /** A tile: a device, or a collection of devices, by their IDs. */
    sealed interface Item {
        data class Device(val id: String) : Item
        data class Collection(val id: String, val name: String, val devices: List<String>) : Item
    }

    /** A device or a collection, as a change names it. */
    sealed interface Ref {
        data class Device(val id: String) : Ref
        data class Collection(val id: String) : Ref
    }

    /** A change the user makes, which the member applies and keeps. */
    sealed interface Op {
        /** item before before, or at the end of its level. */
        data class Move(val item: Ref, val before: Ref? = null) : Op
        data class Into(val device: String, val collection: String) : Op
        data class Out(val device: String) : Op
        data class New(val name: String, val devices: List<String> = emptyList()) : Op
        data class Rename(val collection: String, val name: String) : Op
        data class Ungroup(val collection: String) : Op
        data object Reset : Op
    }

    /** The member's answer to view and arrange: the tiles in order, whether the user changed it, and why this device does not sync (docs/apps.md). */
    data class View(
        val tiles: List<Item> = emptyList(),
        val online: Int = 0,
        val others: Int = 0,
        val custom: Boolean = false,
        val warnings: List<Why> = emptyList(),
    )

    private fun tile(r: Ref): Tile = when (r) {
        is Ref.Device -> Tile(device = r.id.decodeHex())
        is Ref.Collection -> Tile(collection = TileCollection(id = r.id))
    }

    /** The change as devices.arrange takes it. */
    fun request(op: Op): DevicesArrange = when (op) {
        is Op.Move -> DevicesArrange(move = DevicesArrange.Move(item = tile(op.item), before = op.before?.let(::tile)))
        is Op.Into -> DevicesArrange(into = DevicesArrange.Into(device = op.device.decodeHex(), collection = op.collection))
        is Op.Out -> DevicesArrange(out_ = DevicesArrange.Out(device = op.device.decodeHex()))
        is Op.New -> DevicesArrange(new = DevicesArrange.New(name = op.name, devices = op.devices.map { it.decodeHex() }))
        is Op.Rename -> DevicesArrange(rename = DevicesArrange.Rename(collection = op.collection, name = op.name))
        is Op.Ungroup -> DevicesArrange(ungroup = DevicesArrange.Ungroup(collection = op.collection))
        Op.Reset -> DevicesArrange(reset = DevicesArrange.Reset())
    }

    /** The engine's view as the screens draw it. */
    fun view(v: DevicesViewResult): View = View(
        tiles = v.tiles.mapNotNull { t ->
            val d = t.device
            val c = t.collection
            when {
                d != null -> Item.Device(d.hex())
                c != null -> Item.Collection(c.id, c.name, c.devices.map { it.hex() })
                else -> null
            }
        },
        online = v.online,
        others = v.others,
        custom = v.custom,
        warnings = v.warnings,
    )
}
