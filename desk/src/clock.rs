// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Times of day and dates as the person's locale writes them.

use std::cell::RefCell;
use std::time::{SystemTime, UNIX_EPOCH};

/// A moment on the clock of this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Local {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// In which order the person reads a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    YearFirst,
    DayFirst,
    MonthFirst,
}

/// How a date and a time are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub order: Order,
    pub between: char,
    /// From 1 to 12 with AM and PM.
    pub half_days: bool,
}

thread_local! {
    static STYLE: RefCell<Style> = const { RefCell::new(Style { order: Order::YearFirst, between: '-', half_days: false }) };
}

/// Writes dates and times so from now on, on this thread.
pub fn write_as(style: Style) {
    STYLE.set(style);
}

/// The style of a locale by its formats for strftime, `D_FMT` and `T_FMT`.
pub fn style(date: &str, time: &str) -> Style {
    let at = |letters: [char; 2]| letters.iter().filter_map(|l| date.find(&format!("%{l}")[..])).min();
    let (day, month, year) = (at(['d', 'e']), at(['m', 'D']), at(['y', 'Y']));
    let order = match (day, month, year) {
        _ if date.contains("%D") => Order::MonthFirst,
        (Some(d), Some(m), Some(y)) if y < d && y < m => Order::YearFirst,
        (Some(d), Some(m), Some(_)) if m < d => Order::MonthFirst,
        (Some(_), Some(_), Some(_)) => Order::DayFirst,
        _ => Order::YearFirst,
    };
    let between = match order {
        _ if date.contains("%D") => '/',
        _ => date.chars().find(|c| matches!(c, '.' | '/' | '-')).unwrap_or('-'),
    };
    Style { order, between, half_days: ["%r", "%I", "%l", "%p"].iter().any(|p| time.contains(p)) }
}

/// The style of the locale that the process took with setlocale.
#[cfg(not(target_env = "ohos"))]
pub fn of_locale() -> Style {
    let read = |item| {
        // SAFETY: nl_langinfo gives a string that stays until the next call,
        // or null; it is copied here at once.
        unsafe {
            let text = libc::nl_langinfo(item);
            if text.is_null() { String::new() } else { std::ffi::CStr::from_ptr(text).to_string_lossy().into_owned() }
        }
    };
    style(&read(libc::D_FMT), &read(libc::T_FMT))
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// The moment of milliseconds since 1970 (UTC), on the clock here.
// libc deprecates time_t on musl ahead of its change to 64 bits; it is the type localtime_r takes either way.
#[cfg_attr(target_env = "musl", allow(deprecated))]
pub fn local(ms: u64) -> Local {
    // The last second of the year 9999.
    let secs = (ms / 1000).min(253_402_300_799) as libc::time_t;
    // SAFETY: localtime_r writes into tm, a valid tm.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&secs, &mut tm);
        Local {
            year: tm.tm_year + 1900,
            month: (tm.tm_mon + 1) as u32,
            day: tm.tm_mday as u32,
            hour: tm.tm_hour as u32,
            minute: tm.tm_min as u32,
            second: tm.tm_sec as u32,
        }
    }
}

/// The hour and the minute.
pub fn time(at: Local) -> String {
    STYLE.with_borrow(|s| match s.half_days {
        false => format!("{:02}:{:02}", at.hour, at.minute),
        true => format!("{}:{:02}\u{a0}{}", (at.hour + 11) % 12 + 1, at.minute, if at.hour < 12 { "AM" } else { "PM" }),
    })
}

/// The day and the time.
pub fn date(at: Local) -> String {
    let day = STYLE.with_borrow(|s| {
        let b = s.between;
        match s.order {
            Order::YearFirst => format!("{}{b}{:02}{b}{:02}", at.year, at.month, at.day),
            Order::DayFirst => format!("{:02}{b}{:02}{b}{}", at.day, at.month, at.year),
            Order::MonthFirst => format!("{}{b}{}{b}{}", at.month, at.day, at.year),
        }
    });
    format!("{day} {}", time(at))
}

fn same_day(a: Local, b: Local) -> bool {
    (a.year, a.month, a.day) == (b.year, b.month, b.day)
}

/// When something was: the time today, the day and the time before.
pub fn seen(ms: u64, now: u64) -> String {
    let at = local(ms);
    if same_day(at, local(now)) { time(at) } else { date(at) }
}

/// Until when something lasts: the time today, the day and the time later;
/// nothing for until the person turns it back on.
pub fn until(ms: u64, now: u64) -> Option<String> {
    (ms > 0).then(|| seen(ms, now))
}

/// Milliseconds to 8 in the morning of tomorrow.
pub fn to_tomorrow(now: u64) -> u64 {
    let at = local(now);
    let today = u64::from(at.hour * 3600 + at.minute * 60 + at.second) * 1000 + now % 1000;
    // A day with a change of the clock has another length: what is left of it
    // is read from the clock itself.
    let mut wait = (32 * 3_600_000) - today;
    let there = local(now + wait);
    wait = (wait + 8 * 3_600_000)
        .saturating_sub(u64::from(there.hour * 3600 + there.minute * 60 + there.second) * 1000 + (now + wait) % 1000);
    wait.max(60_000)
}

#[cfg(test)]
mod tests;
