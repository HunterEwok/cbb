// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context

/**
 * The F-Droid build's WatchLink: no Wear OS watch, which only Google Play
 * services reach (the full build's WatchLink, in src/full, and docs/apps.md,
 * "F-Droid"). The rest of the app works as on a phone without Play services.
 */
object WatchLink {
    /** No watch to tell. */
    fun update(context: Context, model: AppModel) {}
}
