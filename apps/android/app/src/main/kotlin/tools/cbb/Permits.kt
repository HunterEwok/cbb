// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

/**
 * The actions the person asked for that let the group's key sign now, the
 * latest last. Each action takes out only its own permission, so one that
 * ends never takes away another's, and none left means the key signs
 * nothing.
 */
internal class Permits<T : Any> {
    private val held = ArrayList<T>()

    fun allow(p: T): T = p.also { synchronized(held) { held.add(it) } }

    /** Takes out p, the very one allow gave; an equal one stays. */
    fun disallow(p: T) {
        synchronized(held) {
            val i = held.indexOfFirst { it === p }
            if (i >= 0) held.removeAt(i)
        }
    }

    fun latest(): T? = synchronized(held) { held.lastOrNull() }
}
