// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The simulation of a group (docs/testing.md, "The simulation"): each run
//! draws everything from its number, so that the number repeats it.

#[allow(dead_code, reason = "the tests of bus.rs use the rest of it")]
mod group;
mod sim;

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use sim::{Done, Failure, run};

/// The runs of an ordinary `cargo test`.
const RUNS: u64 = 40;

/// The first number that fails without the fix of a bug the simulation found.
const FOUND: [(u64, &str); 8] = [
    (3, "a removed device did not start"),
    (4, "no new session after a refused signature"),
    (6, "a busy loop for a stalled message"),
    (7, "no word to a device that slept through more than 16 owner keys"),
    (17, "no new session after a record that was not written"),
    (24, "the news of a new epoch lost, and a device left behind that said it was well"),
    (137, "a busy loop on a host with a full disk"),
    (293, "a device that did not know its host for want of its certificate"),
];

fn number(name: &str) -> Option<u64> {
    let value = std::env::var(name).ok()?;
    Some(value.parse().unwrap_or_else(|_| panic!("{name}={value} is no number")))
}

/// Runs these numbers, on every processor; `close`: with a close look at
/// each.
fn runs(numbers: &[u64], close: bool) -> Vec<Done> {
    let (next, done, failed) = (AtomicUsize::new(0), Mutex::new(Vec::new()), Mutex::new(Vec::<Failure>::new()));
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let Some(n) = numbers.get(next.fetch_add(1, Ordering::Relaxed)) else { return };
                    match run(*n, close) {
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

/// Whatever happens to the devices, the network, the disks and the owner's
/// work, once it is quiet the group is as its owner left it.
#[test]
fn a_group_in_any_trouble_ends_as_its_owner_left_it() {
    if let Some(n) = number("CBB_SIM_RUN") {
        println!("run {n}: {:?}", runs(&[n], true));
        return;
    }
    let asked = (number("CBB_SIM_FIRST"), number("CBB_SIM_RUNS"));
    let (first, count) = (asked.0.unwrap_or(1), asked.1.unwrap_or(RUNS));
    let mut numbers: Vec<u64> = (first..first + count).collect();
    if asked == (None, None) {
        numbers.extend(FOUND.iter().map(|(n, _)| *n).filter(|n| *n > RUNS));
    }
    let done = runs(&numbers, false);
    let sum = |of: fn(&Done) -> usize| done.iter().map(of).sum::<usize>();
    println!(
        "{} runs: {} messages, {} power cuts, {} owner keys, {} devices removed, {} groups closed, \
         {} devices left behind, {} signatures lost with the power, {} times devices that met in their next session",
        numbers.len(),
        sum(|d| d.messages),
        sum(|d| d.cuts),
        sum(|d| d.keys),
        sum(|d| d.removed),
        sum(|d| d.closed),
        sum(|d| d.behind),
        sum(|d| d.lost_signatures),
        sum(|d| d.met_late),
    );
}

/// The same number is the same run, to the last byte on the network.
#[test]
fn a_number_repeats_its_run() {
    for n in [1, 2, 3] {
        let [a, b] = [0; 2].map(|_| run(n, false).unwrap_or_else(|f| panic!("{f}")));
        assert_eq!(a, b, "run {n}");
    }
}
