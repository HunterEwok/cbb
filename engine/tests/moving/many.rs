// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The group moves again and again through the processes of the apps, with
//! what goes wrong around them drawn from the number of the run. The core has
//! the same with every message in its hand (`core/tests/sim/moved.rs`); here
//! are the engine's threads, its disk and real connections, so a number
//! repeats what the people do and not the order in which it arrives.

use cbb_core::bus::local::Number;
use cbb_core::bus::owner::SEED;

use super::*;

/// How many moves a run has.
const MOVES: usize = 6;

/// Numbers that look random, all from the first one (SplitMix64).
struct Draws(u64);

impl Draws {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

/// What goes wrong in a move.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Trouble {
    None,
    /// The person leaves after so many steps.
    Leaves(usize),
    /// They have the recovery key from before the last move.
    UsedKey,
    Declines,
    /// The one write stops so many bytes in.
    Disk(usize, How),
    /// The host lets a device in after the person saw the list.
    Changed,
    /// The host is off until the move is over.
    HostOff,
}

struct World {
    run: u64,
    tag: String,
    draws: Draws,
    /// The devices of the group, the host first.
    all: Vec<Device>,
    key: String,
    /// The recovery keys that open nothing any more.
    used: Vec<String>,
    /// A copy from before the last change.
    before: Option<Vec<Stored>>,
    /// Which device comes next, so that no two have one name.
    next: usize,
    texts: usize,
}

const NAMES: [&str; 24] = [
    "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "c1", "c2", "c3",
    "c4", "c5", "c6", "c7", "c8",
];

impl World {
    fn new(run: u64) -> World {
        let tag = format!("many-{run}");
        let (host, key) = Device::host_and_key(&tag);
        let (used, before) = (Vec::new(), None);
        let mut w = World { run, tag, draws: Draws(run), all: vec![host], key, used, before, next: 0, texts: 0 };
        for _ in 0..2 {
            let d = w.device();
            joins(&w.all[0], &d);
            w.all.push(d);
        }
        w
    }

    fn device(&mut self) -> Device {
        self.next += 1;
        Device::new(&self.tag, NAMES[self.next - 1])
    }

    /// The group is one: a copy of each device gets to its host, and one of the
    /// host to each.
    fn is_one(&mut self) {
        let (host, others) = self.all.split_first().unwrap();
        let all: Vec<_> = self.all.iter().collect();
        for d in others {
            // One of them may know only the return key of a device, by which
            // the end that is called finds it.
            found(host, d);
            found(d, host);
        }
        for d in others {
            let what = format!("run {}: {} follows {}", self.run, d.name, host.name);
            until(&what, &all, || d.hello().in_group && d.hello().role() == Role::Member);
            until(&what, &all, || d.online().contains(&host.name.to_owned()));
        }
        assert_eq!(host.hello().role(), Role::Root);
        let mut names: Vec<_> = all.iter().map(|d| d.name.to_owned()).collect();
        names.sort_unstable();
        assert_eq!(group(host), names, "run {}", self.run);
        for d in &all {
            let to: Vec<_> = if d.name == host.name { others.iter().collect() } else { vec![host] };
            until(&format!("run {}: {} sees the others", self.run, d.name), &all, || {
                to.iter().all(|t| t.online().contains(&d.name.to_owned()) && d.online().contains(&t.name.to_owned()))
            });
            // A person does not copy on two devices in the same moment, and this
            // test may: then the one of the other device is the newer one, there
            // or here already, and this one goes again.
            loop {
                self.texts += 1;
                let text = format!("text {}", self.texts);
                let what = format!("run {}: {text} of {}", self.run, d.name);
                let before: Vec<_> = to.iter().map(|t| t.older()).collect();
                let others = d.arrived();
                let late = || d.arrived() > others || to.iter().zip(&before).any(|(t, n)| t.older() > *n);
                d.copy(&text);
                until(&what, &all, || late() || to.iter().all(|t| t.came(&text) == 1));
                if !late() {
                    break;
                }
            }
        }
        // The next move may come at once. A device that has not heard the secret of this
        // host by then finds the one after it no more, and would be added again.
        until(&format!("run {}: all have the secret of {}", self.run, host.name), &all, || {
            others.iter().all(|d| secret(d) == secret(host))
        });
        // No recovery key is anywhere on a disk or in a log.
        for key in self.used.iter().chain([&self.key]) {
            let seed: [u8; SEED] = **sheet::read(key).unwrap().secret;
            for d in &self.all {
                for (name, bytes) in records(d) {
                    assert!(!bytes.windows(SEED).any(|w| w == seed), "{} has a key in the {name}", d.name);
                }
                let line = key.lines().next().unwrap();
                assert!(!d.lines.lock().unwrap().iter().any(|l| l.contains(line)), "{} says a key", d.name);
            }
        }
    }

    fn draws_trouble(&mut self) -> Trouble {
        let d = &mut self.draws;
        match d.below(9) {
            0 => Trouble::Leaves(d.below(3)),
            1 if !self.used.is_empty() => Trouble::UsedKey,
            2 => Trouble::Declines,
            3 | 4 => Trouble::Disk(d.below(60_000), if d.one_in(2) { How::Dies } else { How::Fails }),
            5 => Trouble::Changed,
            6 => Trouble::HostOff,
            _ => Trouble::None,
        }
    }

    /// One move, to a member or to a device in no group.
    fn moves(&mut self) {
        let trouble = self.draws_trouble();
        let from_outside = self.draws.one_in(3);
        let at = if from_outside {
            let d = self.device();
            self.all.push(d);
            self.all.len() - 1
        } else {
            1 + self.draws.below(self.all.len() - 1)
        };
        let now = records(&self.all[0]);
        let broken = {
            let mut b = now.clone();
            let copy = &mut b.iter_mut().find(|(n, _)| *n == RecordName::GroupCopy).unwrap().1;
            // The bus reads a message with a later minor version too, and nothing signs that number in the
            // headers of a group copy (0x20), its full group state (0x02) and its display names (0x03): with
            // another number there the copy is still whole.
            let minor = |b: &[u8], at: usize| matches!(b[at.saturating_sub(1)..], [1, 0, 0x20 | 0x02 | 0x03, 0, ..]);
            let mut bit = self.draws.below(copy.len() - 1);
            while minor(copy, bit) {
                bit = self.draws.below(copy.len() - 1);
            }
            copy[bit] ^= 1;
            b
        };
        // The good one is found somewhere among the others.
        let mut copies: Vec<(&[Stored], u64, &str)> = vec![(&now, 1, "now")];
        copies.insert(self.draws.below(2), (&broken, 3, "broken"));
        if let Some(before) = &self.before {
            copies.insert(self.draws.below(3), (before, 2, "before"));
        }
        finds(&self.all[at], &copies);
        let what = format!("run {}: {trouble:?} on {}, outside: {from_outside}", self.run, self.all[at].name);
        println!("{what}");
        if trouble == Trouble::HostOff {
            self.all[0].engine.close();
        }
        let out = (self.all.len() > 3 && self.draws.one_in(3)).then(|| {
            let others: Vec<_> = (0..self.all.len() - usize::from(from_outside)).filter(|d| *d != at).collect();
            others[self.draws.below(others.len())]
        });
        let moved = self.goes(at, trouble, out, &what);

        if trouble == Trouble::HostOff {
            self.all[0].restart();
        }
        let is = self.all[at].hello();
        match moved {
            Some(key) => {
                assert_eq!(is.role(), Role::Root, "{what}");
                self.used.push(std::mem::replace(&mut self.key, key));
                self.before = Some(now);
                let new = self.all.remove(at);
                // One that is out goes on by itself, and is no device of these.
                if let Some(out) = out {
                    self.all.remove(if out > at { out - 1 } else { out });
                }
                self.all.insert(0, new);
            }
            None if from_outside => {
                assert!(!is.in_group, "{what}");
                self.all.remove(at);
            }
            None => assert!(is.in_group && is.role() == Role::Member, "{what}"),
        }
        while self.all.len() < 3 {
            let d = self.device();
            joins(&self.all[0], &d);
            self.all.push(d);
        }
    }

    /// What the person does on the device `at`: the new recovery key, once the
    /// group is there.
    fn goes(&mut self, at: usize, trouble: Trouble, out: Option<usize>, what: &str) -> Option<String> {
        let (process, _) = self.all[at].open_process(CHANGE).unwrap();
        let leaves = |d: &Device, step| {
            if trouble == Trouble::Leaves(step) {
                d.close(&process);
            }
            trouble == Trouble::Leaves(step)
        };
        let d = &self.all[at];
        if leaves(d, 0) {
            return None;
        }
        if trouble == Trouble::UsedKey {
            let used = &self.used[self.draws.below(self.used.len())];
            let e = d.answer(&process, 0, typed(used)).unwrap_err();
            assert_eq!(e.code, "move/used", "{what}: {e:?}");
            d.close(&process);
            return None;
        }
        d.answer(&process, 0, typed(&self.key)).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let (_, p) = list(d, &process);
        assert_eq!((p.from.as_str(), p.older), ("now", false), "{what}");
        if let Some(out) = out {
            let ids = vec![id(&p, self.all[out].name)];
            d.answer(&process, 0, A::LeaveOut(LeaveOut { devices: ids })).unwrap();
        }
        if leaves(d, 1) {
            return None;
        }
        let (version, p) = list(d, &process);
        assert_eq!(p.rows.iter().filter(|r| r.outcome == "out").count(), usize::from(out.is_some()), "{what}");
        d.answer(&process, version, A::Confirm(true)).unwrap();
        let key = recovery(d, &process).text.join("\n");
        if leaves(d, 2) {
            return None;
        }
        match trouble {
            Trouble::Declines => d.person.says(Some(Unopened::Declined)),
            Trouble::Disk(step, how) => faults::at(step, how),
            // A device outside the group does not hear of the change and takes
            // what it was shown. Had the secret of the local network changed
            // too, the others would not find it.
            Trouble::Changed if !self.all[at].hello().in_group => {
                let l = api::GroupLifetimes { copy_ms: Some(120_000), ..Default::default() };
                self.all[0].engine.call(Op::GroupLifetimes(l)).unwrap();
            }
            Trouble::Changed => {
                // It comes in and leaves again, so that the list is the same.
                let guest = self.device();
                let (host, d) = (&self.all[0], &self.all[at]);
                joins(host, &guest);
                let was = secret(host);
                remove(host, me(&guest)).unwrap();
                // The secret of the local network is another one now. A device
                // that missed that and then the move would be added again.
                let others: Vec<_> = self.all.iter().filter(|d| host.online().contains(&d.name.to_owned())).collect();
                until("they have the new secret", &[host, d], || {
                    secret(host) != was && others.iter().all(|d| secret(d) == secret(host))
                });
                let now = records(host);
                finds(d, &[(&now, 1, "now")]);
            }
            _ => {}
        }
        let d = &self.all[at];
        let answered = d.answer(&process, 0, A::Saved(true));
        let says = d.hello();
        faults::off();
        if let Trouble::Disk(_, How::Dies) = trouble {
            let d = &mut self.all[at];
            d.restart();
            return (d.hello().role() == Role::Root && d.hello().in_group).then_some(key);
        }
        d.person.says(None);
        let again = |d: &Device| {
            let (version, _) = list(d, &process);
            d.answer(&process, version, A::Confirm(true))
        };
        match answered {
            Ok(()) => {}
            // The copy that this device looks at is the old one still, and the
            // group is in a later state for a member that heard of it.
            Err(e) => {
                assert_ne!((says.in_group, says.role()), (true, Role::Root), "{what}: {e:?}");
                let fits = match trouble {
                    Trouble::Declines => e.code == "owner/declined",
                    Trouble::Disk(..) => e.code == "bus/record",
                    Trouble::Changed => e.code == "move/changed",
                    _ => false,
                };
                assert!(fits, "{what}: {e:?}");
                again(d).unwrap_or_else(|e| panic!("{what}, again: {e:?}"));
            }
        }
        assert!(matches!(state(d, &process).1, State::Done(_)), "{what}");
        Some(key)
    }
}

/// Which secret of the local network a device has.
fn secret(d: &Device) -> Option<Number> {
    let kept = records(d).into_iter().find(|(n, _)| *n == RecordName::Local);
    kept.and_then(|(_, b)| Local::restore(Some(&b), None).unwrap().number())
}

fn number(name: &str) -> Option<u64> {
    std::env::var(name).ok().map(|v| v.parse().unwrap_or_else(|_| panic!("{name}={v} is no number")))
}

/// Whatever goes wrong, there is one host, which the others follow, and one
/// recovery key that moves the group.
#[test]
fn the_group_moves_many_times_in_any_trouble() {
    let first = number("CBB_MOVES_FIRST").unwrap_or(1);
    let runs = number("CBB_MOVES_RUNS").unwrap_or(3);
    for run in first..first + runs {
        if runs > 3 {
            println!("run {run}");
        }
        let mut w = World::new(run);
        w.is_one();
        for _ in 0..MOVES {
            w.moves();
            w.is_one();
        }
    }
}
