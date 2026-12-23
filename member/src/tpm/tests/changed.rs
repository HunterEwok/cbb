// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Whoever sits between the program and the chip and changes any one byte
//! gets a refusal, never another secret or a blob that opens to one.

use super::*;

/// Where a byte changes: in which message, in the answer or the command, at
/// which place.
type Change = (usize, bool, usize);

/// The TPM of `to`, with the change in the first way that is opened.
fn between(to: &Tpm, change: Change) -> Tpm {
    let (to, sent) = (to.clone(), Arc::new(AtomicUsize::new(0)));
    with(move || {
        let (mut way, sent) = ((to.open)()?, sent.clone());
        Ok(Box::new(Fake(move |command: &[u8]| {
            let n = sent.fetch_add(1, Ordering::SeqCst);
            let mut command = command.to_vec();
            let (at, in_answer, byte) = change;
            if at == n && !in_answer {
                command[byte] ^= 1;
            }
            let mut answer = way.send(&command)?;
            if let Some(b) = answer.get_mut(byte).filter(|_| at == n && in_answer) {
                *b ^= 1;
            }
            Ok(answer)
        })))
    })
}

/// Every change of one byte that `work` meets on its way.
fn changes(chip: &swtpm::Swtpm, work: impl Fn()) -> Vec<Change> {
    chip.crossed.lock().unwrap().clear();
    work();
    let crossed = chip.crossed.lock().unwrap();
    let all = crossed.iter().enumerate().flat_map(|(n, (command, answer))| {
        (0..command.len()).map(move |b| (n, false, b)).chain((0..answer.len()).map(move |b| (n, true, b)))
    });
    all.collect()
}

/// Has the chip forget what a changed command left in it, as a resource
/// manager does when a program goes.
fn forget(chip: &mut swtpm::Swtpm) {
    for handle in chip.holds() {
        let command = [&[0x80, 1, 0, 0, 0, 14, 0, 0, 1, 0x65][..], &handle.to_be_bytes()].concat();
        chip.way().send(&command).unwrap();
    }
}

fn every_byte(mut chip: swtpm::Swtpm) {
    let tpm = chip.tpm();
    let kept = serde_json::to_string(&tpm.seal(&SECRET).unwrap()).unwrap();
    let kept = || serde_json::from_str::<Kept>(&kept).unwrap();

    let mut refused = 0;
    for change in changes(&chip, || drop(tpm.unseal(kept()).unwrap())) {
        match between(&tpm, change).unseal(kept()) {
            Ok(secret) => assert_eq!(secret[..], SECRET, "another secret, {change:?}"),
            Err(_) => refused += 1,
        }
        forget(&mut chip);
    }
    assert!(refused > 500, "{refused}");

    let mut refused = 0;
    for change in changes(&chip, || drop(tpm.seal(&SECRET).unwrap())) {
        match between(&tpm, change).seal(&SECRET) {
            // At the first seal nothing is known of the chip yet: a changed
            // Name makes a blob that later belongs to another chip.
            Ok(made) => match tpm.unseal(made) {
                Ok(secret) => assert_eq!(secret[..], SECRET, "another secret, {change:?}"),
                Err(e) => assert!(matches!(e, Unopened::Lost(_)), "{change:?}: {e:?}"),
            },
            Err(Unsealed::Failed(_)) => refused += 1,
            Err(Unsealed::NoWay(why)) => panic!("into a file, {change:?}: {why}"),
        }
        forget(&mut chip);
    }
    assert!(refused > 500, "{refused}");
}

#[test]
fn any_changed_byte_is_refused() {
    let Some(chip) = swtpm::start() else { return };
    every_byte(chip);
}

#[test]
fn any_changed_byte_is_refused_as_on_windows() {
    let Some(mut chip) = swtpm::start() else { return };
    chip.as_windows();
    every_byte(chip);
}
