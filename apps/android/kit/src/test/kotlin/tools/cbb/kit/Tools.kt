// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb.kit

import java.nio.file.Files

/** One engine of no group (Engine.tools) for the tests of the process, on a folder of its own. */
object Tools {
    val engine: Engine by lazy {
        val dir = Files.createTempDirectory("cbb-kit-tools").toFile()
        dir.deleteOnExit()
        Engine.tools(dir.path)
    }
}
