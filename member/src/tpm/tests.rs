// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The TPM as a chip of swtpm, a software TPM, and as ones that fail
//! (docs/testing.md, "System integrations").

use std::io;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

use super::chip::Way;
use super::*;

#[cfg(target_os = "linux")]
mod changed;
#[cfg(target_os = "linux")]
pub mod swtpm;
#[cfg(target_os = "linux")]
mod wiped;

pub const SECRET: [u8; 32] = *b"A-SECRET-OF-THE-TEST-0123456789A";

/// A TPM that `open` opens.
pub fn with(open: impl Fn() -> device::Opened + Send + Sync + 'static) -> Tpm {
    Tpm { open: Arc::new(open), patience: PATIENCE, log: Arc::new(|_| {}) }
}

/// A computer without a TPM.
#[cfg(unix)]
pub fn none() -> Tpm {
    with(|| Err(NoWay::None("/dev/tpmrm0: not found".into())))
}

/// A chip that is what the function says.
struct Fake<F>(F);

impl<F: FnMut(&[u8]) -> io::Result<Vec<u8>> + Send> Way for Fake<F> {
    fn send(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
        (self.0)(command)
    }
}

pub fn fake(chip: impl Fn(&[u8]) -> io::Result<Vec<u8>> + Clone + Send + Sync + 'static) -> Tpm {
    with(move || Ok(Box::new(Fake(chip.clone()))))
}

/// The answer with a response code alone.
pub fn refusal(code: u32) -> Vec<u8> {
    [&[0x80, 0x01, 0, 0, 0, 10][..], &code.to_be_bytes()].concat()
}

fn kept(storage: bool) -> Kept {
    let blob = chip::Blob { public: vec![1], private: vec![2] };
    Kept { root: vec![0, 0x0B, 3], storage: storage.then(|| blob.clone()), password: vec![4; 32], sealed: blob }
}

fn why_unsealed(tpm: &Tpm) -> Unsealed {
    tpm.seal(&SECRET).err().expect("nothing is sealed")
}

fn why_unopened(tpm: &Tpm) -> Unopened {
    tpm.unseal(kept(false)).expect_err("nothing opens")
}

#[test]
fn only_a_missing_or_closed_tpm_leaves_the_secret_to_a_file() {
    for (way, file) in [
        (NoWay::None("none here".into()), true),
        (NoWay::Denied("denied here".into()), true),
        (NoWay::Failed("failed here".into()), false),
    ] {
        let w = way.clone();
        let tpm = with(move || Err(w.clone()));
        match why_unsealed(&tpm) {
            Unsealed::NoWay(why) => assert!(file && why.ends_with(" here"), "{why}"),
            Unsealed::Failed(why) => assert!(!file && why.ends_with(" here"), "{why}"),
        }
        // What was sealed stays: the TPM may be back at the next start.
        assert!(matches!(why_unopened(&tpm), Unopened::Now(why) if why.ends_with(" here")), "{way:?}");
    }
}

#[test]
fn no_refusal_puts_the_secret_into_a_file_or_calls_it_lost() {
    // Every code of the format with a handle, a parameter or a session, and
    // every warning and error without; the busy ones have a test of their own.
    let codes = (0x080..0x100).chain(0x180..0x200).chain(0x980..0x9C0).chain(0x100..0x180).chain(0x900..0x980);
    for code in codes.filter(|c| !codes::Refusal(*c).is_busy()) {
        let tpm = fake(move |_| Ok(refusal(code)));
        let says = format!("{code:#x}");
        assert!(matches!(why_unsealed(&tpm), Unsealed::Failed(why) if why.contains(&says)), "{says}");
        assert!(matches!(why_unopened(&tpm), Unopened::Now(why) if why.contains(&says)), "{says}");
    }
}

#[test]
fn a_way_that_breaks_is_an_error_with_its_cause() {
    let tpm = fake(|_| Err(io::Error::from(io::ErrorKind::BrokenPipe)));
    let Unsealed::Failed(why) = why_unsealed(&tpm) else { panic!("a file") };
    assert!(why.starts_with("TPM2_CreatePrimary: ") && why.ends_with("(BrokenPipe)"), "{why}");
}

#[test]
fn an_answer_that_is_no_answer_is_refused() {
    for answer in [
        vec![],
        vec![0x80, 0x02, 0, 0, 0],
        // A length that is not its own, then no body, and another tag.
        vec![0x80, 0x02, 0, 0, 0, 11, 0, 0, 0, 0],
        vec![0x80, 0x02, 0, 0, 0, 10, 0, 0, 0, 0],
        refusal(0),
    ] {
        let a = answer.clone();
        let tpm = fake(move |_| Ok(a.clone()));
        assert!(matches!(why_unsealed(&tpm), Unsealed::Failed(_)), "{answer:?}");
        assert!(matches!(why_unopened(&tpm), Unopened::Now(_)), "{answer:?}");
        assert!(matches!(tpm.unseal(kept(true)), Err(Unopened::Now(_))), "{answer:?}");
    }
}

#[test]
fn a_busy_chip_is_asked_again_until_the_time_is_up() {
    let sent = Arc::new(AtomicUsize::new(0));
    let s = sent.clone();
    let tpm = fake(move |_| {
        s.fetch_add(1, Ordering::SeqCst);
        Ok(refusal(0x922))
    });
    // 20 ms, 40 ms, 80 ms, and no 160 ms any more.
    let tpm = Tpm { patience: Duration::from_millis(250), ..tpm };
    let Unsealed::Failed(why) = why_unsealed(&tpm) else { panic!("a file") };
    // On a computer that stood still meanwhile the whole time is up instead.
    assert!(why.contains("TPM_RC_RETRY") || why.contains("no answer in"), "{why}");
    assert!((1..=4).contains(&sent.load(Ordering::SeqCst)), "{sent:?}");
}

#[test]
fn a_silent_chip_holds_nobody() {
    let (free, held) = channel::<()>();
    let held = Arc::new(Mutex::new(held));
    let tpm = fake(move |_| {
        let _ = held.lock().unwrap().recv();
        Err(io::Error::other("let go"))
    });
    let tpm = Tpm { patience: Duration::from_millis(50), ..tpm };
    let Unsealed::Failed(why) = why_unsealed(&tpm) else { panic!("a file") };
    assert_eq!(why, "TPM2_CreatePrimary: no answer in 50ms");
    assert!(matches!(why_unopened(&tpm), Unopened::Now(why) if why.contains("no answer in 50ms")));
    drop(free);
}

#[test]
fn a_panic_is_an_error() {
    let tpm = with(|| panic!("a panic on purpose"));
    assert_eq!(why_unsealed(&tpm), Unsealed::Failed("the thread of the TPM panicked".into()));
}
