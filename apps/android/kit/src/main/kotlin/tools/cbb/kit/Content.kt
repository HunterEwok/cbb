// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

/** Why the content of a copy of images or files is not taken (docs/protocol.md, section 4, "Content"). */
object Content {
    class TooLarge(val size: Long, val limit: Long) : Exception("the copy is $size bytes, more than the limit of $limit")

    /** The copy is not sealed to this phone, or names no blob. */
    class Unread : Exception("the copy is not sealed to this phone")
}
