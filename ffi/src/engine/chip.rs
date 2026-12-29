// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The security chip of a phone, which makes the owner key of a group and signs
//! with it (docs/bus-owner.md, "An owner key born in the chip"). The app has it and
//! asks the person; here is the way there. A signature waits for the person, so
//! the app's callback returns at once, and `cbb_chip_signed` brings the answer.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, MutexGuard, PoisonError};

use cbb_engine::cpb::chip::{ChipError, ChipKey, OwnerChip, Purpose};

use super::Host;

/// Makes an owner key in the chip, without asking the person. The key's
/// reference goes to `out` (16384 bytes of room), its length to `out_len`, and the
/// 2592 bytes of the public key to `public_key`. An outcome of [`answer`]; with
/// another one than 0, `out` gets the cause as UTF-8 text, or nothing.
pub type ChipMakeFn =
    unsafe extern "C" fn(ctx: *mut core::ffi::c_void, out: *mut u8, out_len: *mut usize, public_key: *mut u8) -> i32;

/// Has the chip sign the `len` bytes at `bytes` with the key of `reference` once
/// the person confirmed it. Returns at once; `cbb_chip_signed` answers `request`.
/// The person is asked anew for a `purpose` of 0, a group made here, and 1, one
/// that moves here; for 2, a change, a confirmation of the last 30 seconds may do.
pub type ChipSignFn = unsafe extern "C" fn(
    ctx: *mut core::ffi::c_void,
    request: u64,
    purpose: i32,
    reference: *const u8,
    reference_len: usize,
    bytes: *const u8,
    len: usize,
);

/// Takes the question about a signature from the screen, if there is one.
pub type ChipCancelFn = unsafe extern "C" fn(ctx: *mut core::ffi::c_void);

/// Erases every owner key in the chip but the `count` ones whose references are at
/// `references`, with their lengths at `lens`.
pub type ChipKeepOnlyFn =
    unsafe extern "C" fn(ctx: *mut core::ffi::c_void, references: *const *const u8, lens: *const usize, count: usize);

const DONE: i32 = 0;
const DECLINED: i32 = 1;
const LOST: i32 = 2;
const UNSUPPORTED: i32 = 3;

/// Room for a reference, and for the cause of a failure.
const ROOM: usize = 16 << 10;
/// The public key of ML-DSA-87.
const PUBLIC: usize = 2592;

type Answer = Result<Vec<u8>, ChipError>;

static NEXT: AtomicU64 = AtomicU64::new(1);

/// Who waits for which signature, in the whole process: an answer may come after
/// its engine closed.
static WAITING: Mutex<BTreeMap<u64, Sender<Answer>>> = Mutex::new(BTreeMap::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the app's `outcome` with `bytes` means.
fn answer(outcome: i32, bytes: &[u8]) -> Answer {
    let why = || match String::from_utf8_lossy(bytes).trim() {
        "" => format!("the app answered {outcome}"),
        said => said.to_owned(),
    };
    match outcome {
        DONE if bytes.is_empty() => Err(ChipError::now("the app answered nothing")),
        DONE => Ok(bytes.to_vec()),
        DECLINED => Err(ChipError::declined()),
        LOST => Err(ChipError::lost(why())),
        UNSUPPORTED => Err(ChipError::Unsupported(why())),
        _ => Err(ChipError::now(why())),
    }
}

/// The app's answer to `request`. One that nobody waits for goes nowhere.
pub fn signed(request: u64, outcome: i32, bytes: &[u8]) {
    give(request, answer(outcome, bytes));
}

fn give(request: u64, answer: Answer) {
    let waits = lock(&WAITING).remove(&request);
    // Whoever waited may be gone.
    waits.map(|w| w.send(answer).ok());
}

#[derive(Default)]
struct State {
    closed: bool,
    /// The signature that the app was asked for.
    asked: Option<u64>,
}

pub struct Chip {
    host: Host,
    make: ChipMakeFn,
    sign: ChipSignFn,
    cancel: ChipCancelFn,
    keep_only: ChipKeepOnlyFn,
    /// Held while the app hears of a question or of its end, so that it hears of
    /// them in their order.
    state: Mutex<State>,
}

impl Chip {
    /// The chip that the app gives; None when it gives none.
    pub fn of(host: Host) -> Option<Chip> {
        let (make, sign) = (host.chip_make?, host.chip_sign?);
        let (cancel, keep_only) = (host.chip_cancel?, host.chip_keep_only?);
        Some(Chip { host, make, sign, cancel, keep_only, state: Mutex::default() })
    }

    /// The engine closed: the question goes, and none comes any more.
    pub fn close(&self) {
        lock(&self.state).closed = true;
        self.cancel();
    }
}

impl OwnerChip for Chip {
    fn make(&self) -> Result<ChipKey, ChipError> {
        let (mut out, mut public) = (vec![0; ROOM], vec![0; PUBLIC]);
        let mut len = 0;
        // SAFETY: the host's contract: it writes at most ROOM bytes to out, their
        // number to len, and PUBLIC bytes to public, with its ctx.
        let outcome = unsafe { (self.make)(self.host.ctx, out.as_mut_ptr(), &mut len, public.as_mut_ptr()) };
        let reference = answer(outcome, out.get(..len).unwrap_or_default())?;
        Ok(ChipKey { reference, public })
    }

    fn sign(&self, reference: &[u8], content: &[u8], purpose: Purpose) -> Result<Vec<u8>, ChipError> {
        let purpose = match purpose {
            Purpose::Create => 0,
            Purpose::Move => 1,
            Purpose::Change => 2,
        };
        let request = NEXT.fetch_add(1, Ordering::Relaxed);
        let (tells, hears) = channel();
        {
            let mut state = lock(&self.state);
            if state.closed {
                return Err(ChipError::declined());
            }
            state.asked = Some(request);
            lock(&WAITING).insert(request, tells);
            // SAFETY: the host's contract: it reads both lengths before it returns,
            // with its ctx.
            unsafe {
                (self.sign)(
                    self.host.ctx,
                    request,
                    purpose,
                    reference.as_ptr(),
                    reference.len(),
                    content.as_ptr(),
                    content.len(),
                );
            }
        }
        let answer = hears.recv().unwrap_or_else(|_| Err(ChipError::now("nobody answers for the app")));
        let mut state = lock(&self.state);
        if state.asked == Some(request) {
            state.asked = None;
        }
        answer
    }

    fn cancel(&self) {
        let mut state = lock(&self.state);
        if let Some(request) = state.asked.take() {
            give(request, Err(ChipError::declined()));
            // SAFETY: the host's contract, with its ctx.
            unsafe { (self.cancel)(self.host.ctx) };
        }
    }

    fn keep_only(&self, references: &[Vec<u8>]) {
        let (at, lens): (Vec<_>, Vec<_>) = references.iter().map(|r| (r.as_ptr(), r.len())).unzip();
        // SAFETY: the host's contract: it reads count pointers and lengths, and what
        // they name, before it returns, with its ctx.
        unsafe { (self.keep_only)(self.host.ctx, at.as_ptr(), lens.as_ptr(), at.len()) };
    }
}
