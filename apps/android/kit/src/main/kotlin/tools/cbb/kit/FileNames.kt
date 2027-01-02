// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

/**
 * The names of a copy's files (docs/protocol.md, section 1): the app makes
 * the names of the files that the person chose ones every system takes,
 * before they go to the engine, which refuses any other.
 */
object FileNames {
    /** The most bytes of a path and of one name in it. */
    const val MAX_PATH = 16 shl 10
    const val MAX_NAME = 765

    private const val NOT_ALLOWED = "/\\:*?\"<>|"
    private val DEVICES = setOf("CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$")
    private val NUMBERS = ('0'..'9').toSet() + setOf('\u00b9', '\u00b2', '\u00b3')

    private val String.base: String get() = substringBefore('.')

    /**
     * Whether name is a device name of Windows: before its first dot, and
     * without the spaces that end that part, one of DEVICES, or COM or LPT
     * followed by one digit, in any case of ASCII letters.
     */
    private fun device(name: String): Boolean {
        val base = name.base.trimEnd(' ').map { if (it in 'a'..'z') it - 32 else it }.joinToString("")
        return base in DEVICES || (base.length == 4 && (base.startsWith("COM") || base.startsWith("LPT")) && base[3] in NUMBERS)
    }

    /**
     * The name under which a receiver writes a name of a copy: a device name
     * of Windows gets "_" after its base, any other stays as it is.
     */
    private fun saved(name: String): String = if (device(name)) name.base + "_" + name.substring(name.base.length) else name

    /**
     * A name that every system takes, made of one that a system gave: what it
     * may not hold becomes "_", a device name of Windows gets "_" after its
     * base and one that ends in a dot or a space gets "_" after it. It loses
     * characters at its end until it has at most MAX_NAME bytes.
     */
    fun clean(given: String): String {
        val points = given.codePoints().toArray()
            .map { if (it < 0x20 || it in 0x7f..0x9f || it in 0xd800..0xdfff || (it < 0x80 && it.toChar() in NOT_ALLOWED)) '_'.code else it }
            .toMutableList()
        while (true) {
            val name = String(points.toIntArray(), 0, points.size)
            if (name.isEmpty() || name == "." || name == "..") return "_"
            val fixed = saved(name).let { if (it.endsWith('.') || it.endsWith(' ')) it + "_" else it }
            if (fixed.encodeToByteArray().size <= MAX_NAME) return fixed
            points.removeAt(points.lastIndex)
        }
    }

    /**
     * [clean] beside the names of the same folder in [taken], which gets it:
     * one that is taken, in any case, gets " (2)" and so on before its
     * extension.
     */
    fun free(given: String, taken: MutableSet<String>): String {
        val clean = clean(given)
        var name = clean
        var n = 2
        while (!taken.add(name.lowercase())) {
            val dot = clean.lastIndexOf('.').takeIf { it > 0 } ?: clean.length
            name = clean(clean.substring(0, dot) + " (${n++})" + clean.substring(dot))
        }
        return name
    }

    /** Whether a receiver can write a path of clean names. */
    fun fits(path: String): Boolean = path.split('/').joinToString("/", transform = ::saved).encodeToByteArray().size <= MAX_PATH
}
