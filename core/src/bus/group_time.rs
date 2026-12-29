// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The time that the devices of a group agree on (docs/bus-exchange.md, "The time of
//! the group"): the date of each device and a correction. It orders the copies
//! of the group, and nothing else rests on it, so a second more or less does no
//! harm.
//!
//! The host's time is the group's. A device that cannot ask the host asks the
//! others, and of two times the one with the smaller error holds. Beside it a
//! device keeps for each other one what that one's own clock said, which tells
//! how long a message was on its way: no date enters into that.

use alloc::vec::Vec;

use crate::bus::DeviceId;
use crate::bus::error::Error;
use crate::bus::limits::{CLOCK_EVERY_MS, CLOCK_WAY_MS, DRIFT_PPM};
use crate::cbor::{self, Value};

/// Two times that nobody is sure of agree when they are this close.
const AGREE_MS: u64 = 2_000;
/// The error of a date that was not compared with any other.
const UNSURE_MS: u64 = 60_000;
/// Two errors this close count as the same.
const SAME_MS: u64 = 1_000;

/// This device, and the one that answered.
pub type Pair = (DeviceId, DeviceId);

/// Who of the two is the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    /// This device.
    Me,
    /// The one that answered.
    From,
    /// Neither.
    Neither,
}

/// What a device answers about its clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    /// Its own clock, in milliseconds since any moment.
    pub clock: u64,
    /// The time of the group, as it has it, in milliseconds since 1970.
    pub group: u64,
    /// How far that may be off.
    pub error: u64,
    /// Whether it was compared with another device's.
    pub sure: bool,
}

/// The time of the group on one device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupTime {
    /// What to add to the date of this device.
    correction: i64,
    /// The error when it was set, and when that was by the date.
    error: u64,
    set: u64,
    sure: bool,
}

impl GroupTime {
    /// The time of the group when this device's date is `wall`.
    pub fn at(&self, wall: u64) -> u64 {
        wall.saturating_add_signed(self.correction)
    }

    /// How many milliseconds it is ahead of this device's date.
    pub fn ahead(&self) -> i64 {
        self.correction
    }

    /// How far it may be off.
    pub fn error(&self, wall: u64) -> u64 {
        if !self.sure {
            return UNSURE_MS;
        }
        let since = wall.abs_diff(self.set);
        self.error.saturating_add(since.saturating_mul(DRIFT_PPM) / 1_000_000)
    }

    /// Whether it was compared with another device's.
    pub fn sure(&self) -> bool {
        self.sure
    }

    /// The date of this device was set by so much: the time of the group goes
    /// on as it was.
    pub fn date_set(&mut self, by: i64) {
        self.correction = self.correction.saturating_sub(by);
        self.set = self.set.saturating_add_signed(by);
    }

    /// `from` answered with `r`; `way` is how long the question and the answer
    /// took. Gives how the time of this device changes, None when it stays.
    pub fn compare(&self, wall: u64, (me, from): Pair, r: &Reading, way: u64, host: Host) -> Option<Self> {
        if way > CLOCK_WAY_MS {
            return None;
        }
        // The answer was made somewhere on the way, half of it ago at best.
        let theirs = r.group.saturating_add(way / 2);
        let error = r.error.saturating_add(way / 2);
        let taken = |sure| GroupTime { correction: difference(theirs, wall), error, set: wall, sure };
        match host {
            // A host that has just started may have a date that nobody set: it
            // is heard by those only who know no better.
            Host::From if r.sure || !self.sure => return Some(taken(true)),
            // It takes a time once, after its start, and gives it from then on.
            Host::Me => return (!self.sure && r.sure).then(|| taken(true)),
            _ => {}
        }
        let mine = self.at(wall);
        match (self.sure, r.sure) {
            // Whoever compared its clock knows better than one that did not.
            (true, false) => None,
            (false, true) => Some(taken(true)),
            (false, false) => {
                let agree = theirs.abs_diff(mine) <= AGREE_MS.saturating_add(way);
                // Both come to the time of the one with the smaller ID.
                match (agree, from < me) {
                    (true, true) => Some(taken(true)),
                    (true, false) => Some(GroupTime { error: way, set: wall, sure: true, ..*self }),
                    (false, _) => None,
                }
            }
            (true, true) => {
                let own = self.error(wall);
                let better = if own.abs_diff(error) <= SAME_MS { from < me } else { error < own };
                // A time that is off by more than both errors is another one.
                let apart = theirs.abs_diff(mine) > own.saturating_add(error).saturating_mul(2);
                (better && !apart).then(|| taken(true))
            }
        }
    }

    /// What the device keeps of it.
    pub fn keep(&self) -> Value<'static> {
        let ahead = self.correction >= 0;
        Value::Array(Vec::from([
            Value::Uint(ahead.into()),
            Value::Uint(self.correction.unsigned_abs().min(cbor::MAX_INT)),
            Value::Uint(self.error.min(cbor::MAX_INT)),
            Value::Uint(self.set.min(cbor::MAX_INT)),
        ]))
    }

    /// What [`GroupTime::keep`] gave. The date may have been set meanwhile, so
    /// after a start nobody is sure of it.
    pub fn read(v: &Value<'_>) -> Result<GroupTime, Error> {
        let Some([Value::Uint(ahead), Value::Uint(by), Value::Uint(error), Value::Uint(set)]) = v.as_array() else {
            return Err(Error::Broken("copies/time"));
        };
        let by = i64::try_from(*by).unwrap_or(i64::MAX);
        let correction = if *ahead == 1 { by } else { by.saturating_neg() };
        Ok(GroupTime { correction, error: *error, set: *set, sure: false })
    }
}

fn difference(a: u64, b: u64) -> i64 {
    let by = i64::try_from(a.abs_diff(b)).unwrap_or(i64::MAX);
    if a >= b { by } else { by.saturating_neg() }
}

/// What this device knows of the own clock of another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    /// When the question was sent first, by this device's clock.
    asked: u64,
    /// What the other clock said after that.
    said: u64,
}

impl Clock {
    /// The answer `said` to a question that went out first at `asked`.
    pub fn new(asked: u64, said: u64) -> Clock {
        Clock { asked, said }
    }

    /// Whether it is time to ask again at `now`.
    pub fn old(&self, now: u64) -> bool {
        self.due() <= now
    }

    /// When that is.
    pub fn due(&self) -> u64 {
        self.asked.saturating_add(CLOCK_EVERY_MS)
    }

    /// How long at most a message was on its way that its sender made at `made`
    /// by its own clock, and that is here at `now`.
    ///
    /// The other clock said `said` after the question went out, so at `asked` it
    /// was not later than that: the time since `made` is at most what this clock
    /// counted since `asked`, less what the other one did until `made`.
    pub fn way(&self, now: u64, made: u64) -> u64 {
        let here = now.saturating_sub(self.asked);
        let drift = here.saturating_mul(DRIFT_PPM) / 1_000_000;
        let here = here.saturating_add(drift);
        if made >= self.said {
            here.saturating_sub(made.saturating_sub(self.said))
        } else {
            here.saturating_add(self.said.saturating_sub(made))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: DeviceId = DeviceId([1; 32]);
    const B: DeviceId = DeviceId([2; 32]);
    const T: u64 = 1_800_000_000_000;

    fn reading(group: u64, error: u64, sure: bool) -> Reading {
        Reading { clock: 0, group, error, sure }
    }

    #[test]
    fn the_time_of_the_host_is_taken_always() {
        let own = GroupTime { correction: 0, error: 0, set: T, sure: true };
        let t = own.compare(T, (A, B), &reading(T + 3_600_000, 50, true), 100, Host::From).unwrap();
        assert_eq!((t.at(T), t.error(T), t.sure()), (T + 3_600_050, 100, true));
        assert_eq!(
            own.compare(T, (A, B), &reading(T, 0, true), CLOCK_WAY_MS + 1, Host::From),
            None,
            "too slow an answer"
        );
    }

    /// The board that is the host starts in 1970: the others keep their time,
    /// and give it to the host.
    #[test]
    fn a_host_without_a_date_takes_that_of_the_group() {
        let group = GroupTime { correction: 0, error: 10, set: T, sure: true };
        let reset = reading(5, UNSURE_MS, false);
        assert_eq!(group.compare(T, (A, B), &reset, 0, Host::From), None);
        let host = GroupTime::default();
        let host = host.compare(5, (B, A), &reading(T, 10, true), 0, Host::Me).unwrap();
        assert_eq!((host.at(5), host.sure()), (T, true));
        assert_eq!(host.compare(5, (B, A), &reading(T + 9, 0, true), 0, Host::Me), None, "once");
        // Nobody knows better at the start of a group.
        assert!(GroupTime::default().compare(T, (A, B), &reset, 0, Host::From).is_some());
        assert_eq!(GroupTime::default().compare(T, (A, B), &reset, 0, Host::Me), None);
    }

    #[test]
    fn two_members_come_to_one_time() {
        let unsure = GroupTime::default();
        // Their dates agree: both are sure from then on, and have the time of A.
        let b = unsure.compare(T, (B, A), &reading(T + 500, UNSURE_MS, false), 100, Host::Neither).unwrap();
        let a = unsure.compare(T + 500, (A, B), &reading(T, UNSURE_MS, false), 100, Host::Neither).unwrap();
        assert_eq!((b.at(T), a.at(T + 500)), (T + 550, T + 500));
        assert!(a.sure() && b.sure());
        // Dates that do not agree say nothing.
        assert_eq!(unsure.compare(T, (B, A), &reading(T + 9_000, UNSURE_MS, false), 0, Host::Neither), None);
        // One that compared its clock is heard, and does not hear one that did not.
        let sure = unsure.compare(T, (B, A), &reading(T + 9_000, 10, true), 0, Host::Neither).unwrap();
        assert_eq!(sure.at(T), T + 9_000);
        assert_eq!(sure.compare(T, (B, A), &reading(T, 10, false), 0, Host::Neither), None);
    }

    #[test]
    fn the_smaller_error_holds_unless_the_times_are_apart() {
        let own = GroupTime { correction: 0, error: 5_000, set: T, sure: true };
        let better = own.compare(T, (A, B), &reading(T + 4_000, 100, true), 0, Host::Neither).unwrap();
        assert_eq!((better.at(T), better.error(T)), (T + 4_000, 100));
        assert_eq!(better.compare(T, (A, B), &reading(T, 5_000, true), 0, Host::Neither), None);
        assert_eq!(own.compare(T, (A, B), &reading(T + 60_000, 100, true), 0, Host::Neither), None, "apart");
        // Of two alike the smaller ID holds, on both sides.
        let same = reading(T + 100, 5_000, true);
        assert!(own.compare(T, (B, A), &same, 0, Host::Neither).is_some());
        assert!(own.compare(T, (A, B), &same, 0, Host::Neither).is_none());
    }

    #[test]
    fn a_date_that_is_set_changes_nothing() {
        let mut t = GroupTime { correction: 700, error: 10, set: T, sure: true };
        let was = t.at(T);
        t.date_set(-3_600_000);
        assert_eq!((t.at(T - 3_600_000), t.error(T - 3_600_000)), (was, 10));
        assert!(t.error(T + 3_600_000) > 10, "the error grows");
    }

    #[test]
    fn it_is_kept() {
        for correction in [0, 5, -5, i64::MIN, i64::MAX] {
            let t = GroupTime { correction, error: 3, set: T, sure: true };
            let read = GroupTime::read(&t.keep()).unwrap();
            assert_eq!(read, GroupTime { correction: correction.max(-i64::MAX), sure: false, ..t });
        }
        assert_eq!(GroupTime::read(&Value::Uint(1)), Err(Error::Broken("copies/time")));
    }

    /// The way is never said to be shorter than it was, whatever the clocks
    /// say, and by no more than the question took.
    #[test]
    fn the_way_is_at_most_so_long() {
        // The other clock is 5,000 ahead; the question took 40 there and 60 back.
        let c = Clock::new(1_000, 6_040);
        for (made, way) in [(6_040u64, 0), (6_500, 0), (6_500, 700), (5_900, 200)] {
            let now = made - 5_000 + way;
            let said = c.way(now, made);
            assert!((way..=way + 41).contains(&said), "{made} {way}: {said}");
        }
        assert!(!c.old(CLOCK_EVERY_MS) && c.old(CLOCK_EVERY_MS + 1_000));
    }
}
