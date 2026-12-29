// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

/**
 * Which copy of the group the phone's clipboard has, by its place
 * (Copy.place), which grows from copy to copy. The event of a copy that came
 * and the answer to one made here reach the app on different threads, in
 * either order, so the check and the write are one step: a copy never goes over
 * a newer one, however late the app hears of it.
 */
class BoardOrder {
    private var place = 0L

    /** How many copies of the group went into the clipboard: note it before reading the clipboard to send it. */
    @get:Synchronized
    var writes = 0L
        private set

    /** Runs [write], which puts in a copy, unless one newer than the copy at the place [over] is there; returns whether it did. */
    @Synchronized
    fun put(over: Long, write: () -> Unit): Boolean {
        if (place > over) return false
        place = over
        writes++
        write()
        return true
    }

    /**
     * What the clipboard held when [writes] was [before] is the group's copy at
     * [at] now. [again] puts it back when an older copy went over it meanwhile;
     * null for a copy that was not in the clipboard.
     */
    @Synchronized
    fun sent(at: Long, before: Long, again: (() -> Unit)?) {
        if (place > at) return
        place = at
        if (writes != before) again?.invoke()
    }
}
