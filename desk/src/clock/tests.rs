// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use super::*;

const HOUR: u64 = 3_600_000;
const ISO: Style = Style { order: Order::YearFirst, between: '-', half_days: false };

#[test]
fn a_locale_says_how_dates_and_times_are_written() {
    for (date, time, order, between, half_days) in [
        ("%m/%d/%y", "%H:%M:%S", Order::MonthFirst, '/', false),
        ("%D", "%r", Order::MonthFirst, '/', true),
        ("%m/%d/%Y", "%I:%M:%S %p", Order::MonthFirst, '/', true),
        ("%d.%m.%Y", "%T", Order::DayFirst, '.', false),
        ("%d/%m/%y", "%T", Order::DayFirst, '/', false),
        ("%Y-%m-%d", "%T", Order::YearFirst, '-', false),
        ("%Y\u{5e74}%m\u{6708}%d\u{65e5}", "%H\u{65f6}%M\u{5206}%S\u{79d2}", Order::YearFirst, '-', false),
        ("", "", Order::YearFirst, '-', false),
    ] {
        assert_eq!(style(date, time), Style { order, between, half_days }, "{date} {time}");
    }
    // The tests run in no locale, whose dates are the American ones.
    assert_eq!(of_locale().order, Order::MonthFirst);
}

#[test]
fn a_time_and_a_date_in_each_style() {
    let at = Local { year: 2027, month: 1, day: 2, hour: 0, minute: 5, second: 9 };
    assert_eq!((time(at), date(at)), ("00:05".into(), "2027-01-02 00:05".into()));
    write_as(Style { order: Order::DayFirst, between: '.', half_days: false });
    assert_eq!(date(at), "02.01.2027 00:05");
    write_as(Style { order: Order::MonthFirst, between: '/', half_days: true });
    assert_eq!(date(at), "1/2/2027 12:05\u{a0}AM");
    assert_eq!(time(Local { hour: 12, ..at }), "12:05\u{a0}PM");
    assert_eq!(time(Local { hour: 23, ..at }), "11:05\u{a0}PM");
}

#[test]
fn today_has_no_date() {
    write_as(ISO);
    let now = now_ms();
    assert!(now > 1_790_000_000_000);
    let noon = now + to_tomorrow(now) + 4 * HOUR;
    assert_eq!(seen(noon - HOUR, noon), "11:00");
    assert_eq!(seen(noon - 48 * HOUR, noon), date(local(noon - 48 * HOUR)));
    assert_eq!(until(0, noon), None);
    assert_eq!(until(noon + 2 * HOUR, noon), Some("14:00".into()));
    assert_eq!(until(noon + 24 * HOUR, noon).map(|t| t.len()), Some(16));
    // What is no date that anybody writes stays one.
    assert_eq!(local(u64::MAX).year, 9999);
}

#[test]
fn tomorrow_begins_at_eight() {
    let start = now_ms();
    for hours in 0..48 {
        let now = start + hours * HOUR;
        let wait = to_tomorrow(now);
        let there = local(now + wait);
        assert_eq!((there.hour, there.minute, there.second), (8, 0, 0), "{now}");
        assert_ne!(there.day, local(now).day);
        assert!(wait <= 33 * HOUR, "{wait}");
    }
}
