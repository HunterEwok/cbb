// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a move leaves in the memory of the program (docs/bus-owner.md, "The
//! copy of the group"): nothing of the recovery key it was done with.
#![cfg(target_os = "linux")]

#[allow(dead_code, reason = "the other tests of the engine use the rest of it")]
mod devices;

use std::fs::File;
use std::os::unix::fs::FileExt as _;

use cbb_api::v1::process_answer::{self as answer, Answer as A, Sheet};
use cbb_api::v1::process_open::{ChangeRoot, Kind};
use cbb_api::v1::process_state::State;
use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::sheet;
use cbb_engine::Engine as _;
use cbb_engine::cpb::disk::FOLDER;
use devices::{Device, let_in, scanned, until};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

const MASK: u8 = 0xa5;

/// A secret as it lies in memory nowhere else because of this test.
struct Masked([u8; 32]);

impl Masked {
    fn of(secret: &[u8; 32]) -> Masked {
        Masked(std::array::from_fn(|i| secret[i] ^ MASK))
    }

    /// How often it lies in the memory of this program that can be written.
    fn found(&self) -> usize {
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        let memory = File::open("/proc/self/mem").unwrap();
        let mut page = vec![0_u8; 1 << 20];
        let own = page.as_ptr() as u64..page.as_ptr() as u64 + page.len() as u64;
        let mut found = 0;
        for line in maps.lines() {
            let mut words = line.split(' ');
            let (from, to) = words.next().unwrap().split_once('-').unwrap();
            let [mut at, to] = [from, to].map(|a| u64::from_str_radix(a, 16).unwrap());
            if !words.next().unwrap().starts_with("rw") {
                continue;
            }
            while at < to {
                let len = page.len().min(usize::try_from(to - at).unwrap());
                let Ok(len) = memory.read_at(&mut page[..len], at) else { break };
                let is = |w: &[u8]| w.iter().zip(&self.0).all(|(a, b)| a ^ MASK == *b);
                let there = page[..len].windows(32).enumerate().filter(|(_, w)| is(w));
                found += there.filter(|(n, _)| !own.contains(&(at + *n as u64))).count();
                // One that lies across the end is seen by the next turn.
                at += if len > 31 && at + (len as u64) < to { len as u64 - 31 } else { len as u64 };
            }
        }
        page.fill(0);
        found
    }
}

/// The secrets of the recovery key on this sheet: its seed and the private half
/// that opens the copy of the group.
fn secrets(key: &str) -> [(&'static str, Masked); 2] {
    let read = sheet::read(key).unwrap();
    let mut opens = Zeroizing::new([0; 32]);
    Hkdf::<Sha256>::new(None, read.secret.as_slice()).expand(b"cbb group copy key v1", opens.as_mut_slice()).unwrap();
    [("the seed", Masked::of(&read.secret)), ("the key of the copy", Masked::of(&opens))]
}

fn stays(secrets: &[(&'static str, Masked); 2]) -> [(&'static str, usize); 2] {
    secrets.each_ref().map(|(what, s)| (*what, s.found()))
}

fn state(d: &Device, process: &str) -> (u64, State) {
    let n = api::ProcessNext { process: process.into(), ..Default::default() };
    let R::ProcessState(s) = d.engine.call(Op::ProcessNext(n)).unwrap() else { panic!() };
    (s.version, s.state.unwrap())
}

/// A device takes the group over with the recovery key, after a change of mind.
/// The seed of either recovery key has one place while it is needed, and none
/// before nor after.
#[test]
fn nothing_of_the_recovery_key_stays() {
    let (host, key) = Device::host_and_key("memory");
    let one = Device::new("memory", "Pixel");
    let (joins, code) = one.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let_in((&host, &adds), (&one, &joins));
    until("the member keeps the copy of the group", &[&host, &one], || {
        std::fs::read_dir(one.dir.join(FOLDER))
            .unwrap()
            .flatten()
            .any(|f| f.file_name().to_string_lossy().contains("copy"))
    });
    host.engine.close();

    let used = secrets(&key);
    let nothing = [("the seed", 0), ("the key of the copy", 0)];
    assert_eq!(stays(&used), nothing, "the group is made");
    let shown = || {
        let (process, _) =
            one.open_process(Kind::ChangeRoot(ChangeRoot { keys_in_file: true, ..Default::default() })).unwrap();
        let text = answer::sheet::Sheet::Text(key.clone());
        one.answer(&process, 0, A::Sheet(Sheet { sheet: Some(text) })).unwrap();
        let (version, State::Preview(_)) = state(&one, &process) else { panic!() };
        assert_eq!(stays(&used), [("the seed", 1), ("the key of the copy", 0)], "the list is shown");
        (process, version)
    };
    let (process, _) = shown();
    one.close(&process);
    assert_eq!(stays(&used), nothing, "the person gave it up");

    let (process, version) = shown();
    one.answer(&process, version, A::Confirm(true)).unwrap();
    let (_, State::ShowRecovery(r)) = state(&one, &process) else { panic!() };
    let new = secrets(&r.text.join("\n"));
    assert_eq!(stays(&new)[0].1, 1);
    one.answer(&process, 0, A::Saved(true)).unwrap();
    assert!(matches!(state(&one, &process).1, State::Done(_)));
    assert_eq!((stays(&used), stays(&new)), (nothing, nothing), "the group is here");
}
