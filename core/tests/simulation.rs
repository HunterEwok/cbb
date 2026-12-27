// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The simulation of a group (docs/testing.md, "The simulation"): each run
//! draws everything from its number, so that the number repeats it.

#[allow(dead_code, reason = "the tests of invite.rs use the rest of it")]
mod far;
#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;
mod sim;

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use sim::{Distant, Done, Failure, Invited, Joined, Life, distant, invited, joined, made, moved, run};

/// The runs of an ordinary `cargo test`.
const RUNS: u64 = 40;

/// The first number that fails without the fix of a bug the simulation found.
const FOUND: [(u64, &str); 9] = [
    (210, "a device that waited for room at one that went did not come to rest"),
    (3, "a removed device did not start"),
    (6, "a busy loop for a stalled message"),
    (10, "no new session after a refused signature"),
    (17, "no word to a device that slept through more than 16 owner keys"),
    (32, "no new session after a record that was not written"),
    (46, "a device left behind that said it was well"),
    (74, "the news of a new epoch lost"),
    (465, "a busy loop on a host with a full disk"),
];

/// Those of devices far from each other.
const FOUND_DISTANT: [(u64, &str); 1] = [(1706, "what the bus says once pushed out by the answers of the core")];

/// The same of devices that join.
const FOUND_JOINING: [(u64, &str); 1] = [(89, "what a new device said of itself forgotten when its connection ended")];

/// The same of a group that moves.
const FOUND_MOVED: [(u64, &str); 5] = [
    (38, "no place left for transfers after hours of lost packets"),
    (128, "the word that brings a device to the new host lost"),
    (1044, "the way into the group state forgotten with a session of the host"),
    (1116, "the closure lost on the way from a host whose device key is outside"),
    (910_033, "an answer made in an earlier group state of the session sent again"),
];

fn number(name: &str) -> Option<u64> {
    let value = std::env::var(name).ok()?;
    Some(value.parse().unwrap_or_else(|_| panic!("{name}={value} is no number")))
}

/// Runs these numbers, on every processor.
fn runs<T: Send>(numbers: &[u64], run: impl Fn(u64) -> Result<T, Failure> + Sync) -> Vec<T> {
    let (next, done, failed) = (AtomicUsize::new(0), Mutex::new(Vec::new()), Mutex::new(Vec::<Failure>::new()));
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let Some(n) = numbers.get(next.fetch_add(1, Ordering::Relaxed)) else { return };
                    match run(*n) {
                        Ok(d) => done.lock().unwrap().push(d),
                        Err(f) => failed.lock().unwrap().push(f),
                    }
                }
            });
        }
    });
    let mut failed = failed.into_inner().unwrap();
    failed.sort_by_key(|f| f.number);
    if let Some(f) = failed.first() {
        let all: Vec<String> = failed.iter().map(|f| format!("run {}: {}", f.number, f.why)).collect();
        panic!("{} of {} runs failed\n{}\n\n{f}", all.len(), numbers.len(), all.join("\n"));
    }
    done.into_inner().unwrap()
}

/// The numbers to run: from `CBB_SIM_FIRST` on, `CBB_SIM_RUNS` of them.
fn numbers() -> Vec<u64> {
    let first = number("CBB_SIM_FIRST").unwrap_or(1);
    (first..first + number("CBB_SIM_RUNS").unwrap_or(RUNS)).collect()
}

/// The same, and in an ordinary `cargo test` those that `found` a bug.
fn numbers_and(found: &[(u64, &str)]) -> Vec<u64> {
    let mut numbers = numbers();
    if number("CBB_SIM_FIRST").or(number("CBB_SIM_RUNS")).is_none() {
        numbers.extend(found.iter().map(|(n, _)| *n).filter(|n| *n > RUNS));
    }
    numbers
}

/// Whatever happens to the devices, the network, the disks and the owner's
/// work, once it is quiet the group is as its owner left it.
#[test]
fn a_group_in_any_trouble_ends_as_its_owner_left_it() {
    if let Some(n) = number("CBB_SIM_RUN") {
        println!("run {n}: {:?}", runs(&[n], |n| run(n, true)));
        return;
    }
    let numbers = numbers_and(&FOUND);
    let done = runs(&numbers, |n| run(n, false));
    let sum = |of: fn(&Done) -> usize| done.iter().map(of).sum::<usize>();
    println!(
        "{} runs: {} messages, {} power cuts, {} owner keys, {} devices removed, {} groups closed, \
         {} devices left behind, {} signatures lost with the power, {} changes that waited for the person at a chip, \
         {} times devices that met in their next session, {} times a device that the bus stopped without a session",
        numbers.len(),
        sum(|d| d.messages),
        sum(|d| d.cuts),
        sum(|d| d.keys),
        sum(|d| d.removed),
        sum(|d| d.closed),
        sum(|d| d.behind),
        sum(|d| d.lost_signatures),
        sum(|d| d.waited),
        sum(|d| d.met_late),
        sum(|d| d.defects),
    );
}

/// The same while other devices take the group with the recovery key: it has
/// one host, the last one, and the one before is a member.
#[test]
fn a_group_that_moves_in_any_trouble_has_one_host() {
    if let Some(n) = number("CBB_SIM_MOVED") {
        println!("run {n}: {:?}", runs(&[n], |n| moved(n, true)));
        return;
    }
    let numbers = numbers_and(&FOUND_MOVED);
    let done = runs(&numbers, |n| moved(n, false));
    let sum = |of: fn(&Done) -> usize| done.iter().map(of).sum::<usize>();
    println!(
        "{} groups that move: {} moves, {} of them with a copy that some device kept, {} repeated a lost one, {} more than one, {} times it stayed, {} messages, {} power cuts, {} devices removed, \
         {} groups closed, {} devices left behind, {} times devices that met in their next session, \
         {} times a device that the bus stopped without a session",
        numbers.len(),
        sum(|d| d.moves),
        sum(|d| d.kept),
        sum(|d| d.repeated),
        sum(|d| d.twice),
        sum(|d| d.stays),
        sum(|d| d.messages),
        sum(|d| d.cuts),
        sum(|d| d.removed),
        sum(|d| d.closed),
        sum(|d| d.behind),
        sum(|d| d.met_late),
        sum(|d| d.defects),
    );
}

/// Whatever goes wrong while a group is made, there is a whole one with a
/// recovery key or none; and its host, alone in the group, stays what it is.
#[test]
fn a_group_made_in_any_trouble_is_whole_or_none() {
    if let Some(n) = number("CBB_SIM_MADE") {
        println!("run {n}: {:?}", runs(&[n], made));
        return;
    }
    let numbers = numbers();
    let done = runs(&numbers, made);
    let sum = |of: fn(&Life) -> usize| done.iter().map(of).sum::<usize>();
    println!(
        "{} new groups: {} cut short by the power, {} by a full disk or a refusal, {} without a kept recovery key; \
         {} starts, {} power cuts, {} messages, {} groups closed, {} changes that waited for the person at a chip",
        numbers.len(),
        sum(|l| l.cut),
        sum(|l| l.refused),
        sum(|l| l.unkept),
        sum(|l| l.starts),
        sum(|l| l.cuts),
        sum(|l| l.messages),
        sum(|l| l.closed),
        sum(|l| l.waited),
    );
}

/// Whatever goes wrong while devices join, the group has only those that the
/// person let in, each of them is whole in it, and the next one can join.
#[test]
fn devices_that_join_in_any_trouble_are_in_or_out() {
    if let Some(n) = number("CBB_SIM_JOINED") {
        println!("run {n}: {:?}", runs(&[n], |n| joined(n, true)));
        return;
    }
    let numbers = numbers_and(&FOUND_JOINING);
    let done = runs(&numbers, |n| joined(n, false));
    let sum = |of: fn(&Joined) -> usize| done.iter().map(of).sum::<usize>();
    println!(
        "{} groups that others join: {} devices are in, {} questions, {} of them about devices \
         whose code came over an admin ({} went out), {} devices of admins came in alone, {} times no, {} times wrong digits, \
         {} devices let in that never came, {} removed, {} changes that waited for the person at a chip, {} times the host lost its power, \
         {} times devices that met in their next session, {} messages",
        numbers.len(),
        sum(|j| j.inside),
        sum(|j| j.asked),
        sum(|j| j.over_admins),
        sum(|j| j.carried),
        sum(|j| j.alone),
        sum(|j| j.refused),
        sum(|j| j.wrong),
        sum(|j| j.lost),
        sum(|j| j.removed),
        sum(|j| j.waited),
        sum(|j| j.cuts),
        sum(|j| j.met_late),
        sum(|j| j.messages),
    );
}

/// Whatever goes wrong while the devices are in different networks, sleep or
/// restart, and also when the host is lost and a new device takes the group:
/// nothing happens twice, what a device says of a command is true, and once all
/// are awake they exchange over their servers.
#[test]
fn devices_far_from_each_other_come_together() {
    if let Some(n) = number("CBB_SIM_DISTANT") {
        println!("run {n}: {:?}", runs(&[n], distant));
        return;
    }
    let numbers = numbers_and(&FOUND_DISTANT);
    let done = runs(&numbers, distant);
    let sum = |of: fn(&Distant) -> usize| done.iter().map(of).sum::<usize>();
    println!(
        "{} groups over servers: {} texts, {} commands of which {} were done, {} times a device slept, {} starts, \
         {} hosts lost and replaced, {} groups closed, {} units kept, {} passed on",
        numbers.len(),
        sum(|d| d.copies),
        sum(|d| d.commands),
        sum(|d| d.done),
        sum(|d| d.slept),
        sum(|d| d.starts),
        sum(|d| d.recovered),
        sum(|d| d.closed),
        sum(|d| d.kept),
        sum(|d| d.passed),
    );
}

/// Whatever goes wrong while devices in other networks come with invitations, the
/// person is asked about one device for each and only while it is good, whoever was let in
/// reaches all the others, everybody else hears why not, and no door stays open.
#[test]
fn devices_with_an_invitation_are_in_or_know_why_not() {
    if let Some(n) = number("CBB_SIM_INVITED") {
        println!("run {n}: {:?}", runs(&[n], invited));
        return;
    }
    let numbers = numbers();
    let done = runs(&numbers, invited);
    let sum = |of: fn(&Invited) -> usize| done.iter().map(of).sum::<usize>();
    println!(
        "{} groups that invite: {} invitations, {} devices came and {} are in, {} times no, {} times another one was \
         first, {} closed doors, {} came too late, {} let in and lost, {} removed, {} times a device slept, {} starts, \
         {} units kept, {} passed on",
        numbers.len(),
        sum(|i| i.made),
        sum(|i| i.came),
        sum(|i| i.inside),
        sum(|i| i.refused),
        sum(|i| i.used),
        sum(|i| i.closed),
        sum(|i| i.late),
        sum(|i| i.lost),
        sum(|i| i.removed),
        sum(|i| i.slept),
        sum(|i| i.starts),
        sum(|i| i.kept),
        sum(|i| i.passed),
    );
}

/// The same number is the same run, to the last byte on the network.
#[test]
fn a_number_repeats_its_run() {
    for n in [1, 2, 3, 7] {
        let [a, b] = [0; 2].map(|_| run(n, false).unwrap_or_else(|f| panic!("{f}")));
        assert_eq!(a, b, "run {n}");
        let [a, b] = [0; 2].map(|_| moved(n, false).unwrap_or_else(|f| panic!("{f}")));
        assert_eq!(a, b, "run {n} of a group that moves");
        let [a, b] = [0; 2].map(|_| made(n).unwrap_or_else(|f| panic!("{f}")));
        assert_eq!(a, b, "run {n} of a new group");
        let [a, b] = [0; 2].map(|_| joined(n, false).unwrap_or_else(|f| panic!("{f}")));
        assert_eq!(a, b, "run {n} of a group that others join");
        let [a, b] = [0; 2].map(|_| distant(n).unwrap_or_else(|f| panic!("{f}")));
        assert_eq!(a, b, "run {n} of a group over servers");
        let [a, b] = [0; 2].map(|_| invited(n).unwrap_or_else(|f| panic!("{f}")));
        assert_eq!(a, b, "run {n} of a group that invites");
    }
}
