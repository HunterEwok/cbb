// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import org.json.JSONArray
import org.json.JSONObject

/**
 * What the phone tells its Wear OS watch, through the Wearable Data Layer:
 * the watch shows the group as the phone sees it (docs/apps.md, Wear OS),
 * as the iPhone's WatchState does for the Apple Watch. Never the clipboard.
 */
data class WatchState(
    val hasGroup: Boolean = false,
    val devices: List<Device> = emptyList(),
    /** null without a group. */
    val away: Away? = null,
    /** Whether the phone's sync is on (the house); null without a group. */
    val sync: Boolean? = null,
    /** The latest events, newest first. */
    val events: List<String> = emptyList(),
    /** The phone's theme, by its name in Tokens.themes. */
    val theme: String = Tokens.themes.first().name,
    /** Whether the phone shows the error under its messages (its Settings); the watch does as it does. */
    val details: Boolean = false,
) {
    /**
     * collection: the name of the phone's collection it is in, if any;
     * phone: the watch's own phone, first until the user moves it, as
     * every app lists the device it runs on.
     */
    data class Device(
        val id: String,
        val name: String,
        val form: String,
        val online: Boolean,
        val collection: String? = null,
        val phone: Boolean = false,
    )

    /**
     * The devices as the watch lists them: those in no collection, then
     * each of the phone's collections in its order (docs/apps.md,
     * "Collections and the order of the tiles"). The phone sends a
     * collection's devices one after another.
     */
    val sections: List<Pair<String?, List<Device>>>
        get() {
            val out = mutableListOf<Pair<String?, List<Device>>>(null to devices.filter { it.collection == null })
            for (d in devices) {
                val c = d.collection ?: continue
                val last = out.last()
                if (out.size > 1 && last.first == c) out[out.size - 1] = c to last.second + d else out += c to listOf(d)
            }
            return out
        }

    /** Where sync over the internet stands, as the phone's Settings say it. */
    enum class Away(val key: String) {
        OFF("off"), AT_HOME("atHome"), CONNECTING("connecting"), CONNECTED("connected"), WAITING("waiting");

        companion object {
            fun of(key: String?): Away? = entries.firstOrNull { it.key == key }
        }
    }

    fun encode(): ByteArray = JSONObject()
        .put("hasGroup", hasGroup)
        .put(
            "devices",
            JSONArray(
                devices.map {
                    JSONObject().put("id", it.id).put("name", it.name).put("form", it.form).put("online", it.online)
                        .put("collection", it.collection ?: JSONObject.NULL).put("phone", it.phone)
                },
            ),
        )
        .put("away", away?.key ?: JSONObject.NULL)
        .put("sync", sync ?: JSONObject.NULL)
        .put("events", JSONArray(events))
        .put("theme", theme)
        .put("details", details)
        .toString()
        .toByteArray()

    companion object {
        /** The data item with the state, which the phone replaces. */
        const val STATE_PATH = "/cbb/state"

        /** The watch's message that turns the phone's sync over the internet on (1) or off (0). */
        const val AWAY_PATH = "/cbb/away"

        /** The watch's message that turns the phone's sync on (1) or off (0): the house. */
        const val SYNC_PATH = "/cbb/sync"

        /** The state the phone sent, or null for anything else. */
        fun decode(data: ByteArray?): WatchState? = data?.let {
            runCatching {
                val o = JSONObject(String(it))
                val ds = o.optJSONArray("devices") ?: JSONArray()
                val es = o.optJSONArray("events") ?: JSONArray()
                WatchState(
                    hasGroup = o.optBoolean("hasGroup"),
                    devices = (0 until ds.length()).map { i ->
                        val d = ds.getJSONObject(i)
                        Device(
                            d.getString("id"), d.getString("name"), d.optString("form", "other"), d.optBoolean("online"),
                            if (d.isNull("collection")) null else d.getString("collection"),
                            d.optBoolean("phone"),
                        )
                    },
                    away = if (o.isNull("away")) null else Away.of(o.optString("away")),
                    sync = if (!o.has("sync") || o.isNull("sync")) null else o.optBoolean("sync"),
                    events = (0 until es.length()).map { i -> es.getString(i) },
                    theme = o.optString("theme", Tokens.themes.first().name),
                    details = o.optBoolean("details"),
                )
            }.getOrNull()
        }
    }
}
