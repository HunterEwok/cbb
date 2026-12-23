// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Everything that strangers can take of the server, charged to its source
//! before it is given (docs/mailbox.md, "Shares of a source"). What is taken
//! is a value that gives itself back when it goes, so nothing stays charged
//! after the thing it stood for.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::budget::{Caps, Count, Full, Source, Work};
use crate::fail::{Code, Fail, Result};
use crate::limits::{BODIES, Room, SETUPS, Totals};
use crate::lock;

/// What can be taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Boxes,
    /// Bytes on the disk, by their room.
    Copies,
    Others,
    /// Places for groups, and the bytes of their copies.
    Places,
    Groups,
    Lives,
    /// Bytes of messages that wait for a connected owner.
    Waiting,
    /// Connections in their handshake or between two requests.
    Setups,
    Bodies,
}

impl From<Room> for What {
    fn from(r: Room) -> What {
        match r {
            Room::Copies => What::Copies,
            Room::Others => What::Others,
        }
    }
}

struct Accounts {
    counts: [Count; 9],
    work: Work,
}

pub struct Gate(Mutex<Accounts>);

/// Something taken; it is given back when this goes.
pub struct Held {
    gate: Arc<Gate>,
    what: What,
    source: Source,
    n: u64,
}

impl Gate {
    /// With shares nobody may take more than a part of what lasts. A hub has
    /// none: there nothing that lasts begins without the group's entry or a
    /// put token.
    pub fn new(t: &Totals, shares: bool) -> Arc<Gate> {
        let lasting = |all| if shares { Caps::lasting(all) } else { Caps::total(all) };
        let counts = [
            lasting(t.boxes),
            lasting(t.disk[0]),
            lasting(t.disk[1]),
            lasting(t.places),
            lasting(t.groups),
            lasting(t.live),
            lasting(t.waiting),
            Caps::short(SETUPS),
            Caps::short(BODIES),
        ];
        Arc::new(Gate(Mutex::new(Accounts { counts: counts.map(Count::new), work: Work::default() })))
    }

    pub fn take(self: &Arc<Gate>, what: What, source: Source, n: u64) -> Result<Held> {
        match lock(&self.0).counts[what as usize].take(source, n) {
            Ok(()) => Ok(Held { gate: self.clone(), what, source, n }),
            Err(full) => Err(refusal(what, full)),
        }
    }

    /// Charges work to source; an error when it has none left to spend.
    pub fn work(&self, source: Source, units: f64, now: Duration) -> Result<()> {
        if lock(&self.0).work.take(source, units, now) {
            return Ok(());
        }
        Err(Fail::why(Code::ShareFull, "the source has spent its work").after(5))
    }

    /// Forgets the sources that do no work any more.
    pub fn sweep(&self, now: Duration) {
        lock(&self.0).work.sweep(now);
    }

    /// How much of it all sources hold.
    pub fn held(&self, what: What) -> u64 {
        lock(&self.0).counts[what as usize].all()
    }

    /// How many payers hold some of it.
    #[cfg(test)]
    pub fn payers(&self, what: What) -> usize {
        lock(&self.0).counts[what as usize].payers()
    }
}

/// The answer to one who finds no room: what is short is free again soon.
fn refusal(what: What, full: Full) -> Fail {
    let code = match full {
        Full::Share => Code::ShareFull,
        Full::All => Code::ServerFull,
    };
    let wait = match what {
        What::Setups | What::Bodies | What::Waiting => 5,
        _ => 600,
    };
    Fail::why(code, format!("no room: {what:?}")).after(wait)
}

impl Held {
    pub fn is(&self, what: What) -> bool {
        self.what == what
    }

    /// Charges it to another source instead; an error leaves it as it is.
    pub fn move_to(&mut self, source: Source) -> Result<()> {
        let mut a = lock(&self.gate.0);
        let count = &mut a.counts[self.what as usize];
        count.give(self.source, self.n);
        if let Err(full) = count.take(source, self.n) {
            count.put_back(self.source, self.n);
            return Err(refusal(self.what, full));
        }
        self.source = source;
        Ok(())
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        lock(&self.gate.0).counts[self.what as usize].give(self.source, self.n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::tests::at;

    fn gate(shares: bool) -> Arc<Gate> {
        Gate::new(&Totals { boxes: 128, ..Totals::HUB }, shares)
    }

    #[test]
    fn the_charge_ends_with_the_thing() {
        let g = gate(true);
        let a = at("192.0.2.1");
        let held: Vec<Held> = (0..2).map(|_| g.take(What::Boxes, a, 1).unwrap()).collect();
        assert_eq!(g.take(What::Boxes, a, 1).err().unwrap().code, Code::ShareFull);
        assert_eq!((g.held(What::Boxes), g.payers(What::Boxes)), (2, 2));
        drop(held);
        assert_eq!((g.held(What::Boxes), g.payers(What::Boxes)), (0, 0));
        assert!(g.take(What::Boxes, a, 1).is_ok());
    }

    #[test]
    fn a_charge_moves_to_who_uses_the_thing_now() {
        let g = gate(true);
        let (a, b) = (at("192.0.2.1"), at("198.51.100.1"));
        let mut first = g.take(What::Boxes, a, 1).unwrap();
        let mut second = g.take(What::Boxes, a, 1).unwrap();
        // Its own share is full, and the thing is part of it already.
        assert!(first.move_to(a).is_ok());
        assert!(first.move_to(b).is_ok());
        let _more = g.take(What::Boxes, b, 1).unwrap();
        assert_eq!(second.move_to(b).err().unwrap().code, Code::ShareFull);
        assert_eq!((g.held(What::Boxes), second.source), (3, a));
        assert_eq!(first.source, b);
    }

    /// A hub counts only the totals of what lasts, and shares what is short.
    #[test]
    fn a_hub_has_no_lasting_shares() {
        let (g, a) = (gate(false), at("192.0.2.1"));
        let held: Vec<Held> = (0..128).map(|_| g.take(What::Boxes, a, 1).unwrap()).collect();
        let f = g.take(What::Boxes, at("198.51.100.1"), 1).err().unwrap();
        assert_eq!((f.code, f.wait), (Code::ServerFull, Some(600)));
        drop(held);
        let short: Vec<Held> = std::iter::from_fn(|| g.take(What::Setups, a, 1).ok()).collect();
        assert_eq!(short.len() as u64, SETUPS / 16);
        assert!(g.take(What::Setups, at("198.51.100.1"), 1).is_ok());
    }
}
