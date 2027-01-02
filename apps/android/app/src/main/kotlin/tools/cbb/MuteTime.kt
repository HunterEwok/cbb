// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tools.cbb

import android.content.Context
import android.text.format.DateFormat
import android.text.format.DateUtils
import androidx.annotation.StringRes
import java.util.Calendar
import java.util.Date
import java.util.Locale

/**
 * How long a mute lasts, or sync stays off on this device: the times Slack
 * offers to pause its notifications, and until turned back on.
 */
internal enum class MuteTime(@StringRes val title: Int) {
    HOUR(R.string.pause_hour),
    EIGHT(R.string.pause_eight),
    TOMORROW(R.string.until_tomorrow),
    EVER(R.string.until_i_turn),
    ;

    /** Milliseconds from [now], 0 for until turned back on; until tomorrow lasts to 8 in the morning. */
    fun ms(now: Long = System.currentTimeMillis()): Long = when (this) {
        HOUR -> 3_600_000
        EIGHT -> 28_800_000
        EVER -> 0
        TOMORROW -> {
            val next = Calendar.getInstance().apply {
                timeInMillis = now
                add(Calendar.DAY_OF_YEAR, 1)
                set(Calendar.HOUR_OF_DAY, 8)
                set(Calendar.MINUTE, 0)
                set(Calendar.SECOND, 0)
                set(Calendar.MILLISECOND, 0)
            }
            maxOf(60_000, next.timeInMillis - now)
        }
    }

    companion object {
        /**
         * Until when a mute or a pause lasts, in a few words: the time today,
         * the day and the time later; null for until turned back on.
         */
        fun until(context: Context, ms: Long): String? = when {
            ms == 0L -> null
            DateUtils.isToday(ms) -> DateFormat.getTimeFormat(context).format(Date(ms))
            else -> {
                val locale: Locale = context.resources.configuration.locales[0]
                val skeleton = if (DateFormat.is24HourFormat(context)) "EEEHm" else "EEEhma"
                DateFormat.format(DateFormat.getBestDateTimePattern(locale, skeleton), Date(ms)).toString()
            }
        }
    }
}
