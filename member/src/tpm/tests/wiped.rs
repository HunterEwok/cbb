// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! No block of the heap goes back to the allocator with the secret or the
//! password of its object in it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};

use super::super::chip::{Chip, Watch};
use super::*;

/// The allocator of this test program. On a thread that looks for something
/// it counts the blocks that go back with a part of it.
struct Looking;

/// A part this long is enough of a secret.
const PART: usize = 8;

thread_local! {
    static FOR: RefCell<Vec<[u8; 32]>> = const { RefCell::new(Vec::new()) };
    static ON: Cell<bool> = const { Cell::new(false) };
    static FOUND: Cell<usize> = const { Cell::new(0) };
}

fn on() -> bool {
    ON.try_with(Cell::get).unwrap_or(false)
}

// SAFETY: every call goes on to the system's allocator with its layout.
unsafe impl GlobalAlloc for Looking {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // Zeros, so that what an earlier owner left is not counted again.
        // SAFETY: as the caller promises.
        unsafe { if on() { System.alloc_zeroed(l) } else { System.alloc(l) } }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if on() {
            // SAFETY: the block is still whole, and its bytes are written:
            // by its owner or as zeros above.
            let block = unsafe { std::slice::from_raw_parts(p, l.size()) };
            let has = |what: &[u8; 32]| block.windows(PART).any(|b| what.windows(PART).any(|w| w == b));
            if FOR.with_borrow(|f| f.iter().any(has)) {
                FOUND.set(FOUND.get() + 1);
            }
        }
        // SAFETY: as the caller promises.
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        if !on() {
            // SAFETY: as the caller promises.
            return unsafe { System.realloc(p, l, size) };
        }
        // SAFETY: as the caller promises; the old block goes through dealloc.
        unsafe {
            let new = self.alloc(Layout::from_size_align_unchecked(size, l.align()));
            if !new.is_null() {
                std::ptr::copy_nonoverlapping(p, new, l.size().min(size));
                self.dealloc(p, l);
            }
            new
        }
    }
}

#[global_allocator]
static HEAP: Looking = Looking;

/// How many blocks go back with a part of `what` in them while `work` runs.
fn left<T>(what: &[[u8; 32]], work: impl FnOnce() -> T) -> (usize, T) {
    FOR.set(what.to_vec());
    FOUND.set(0);
    ON.set(true);
    let done = work();
    ON.set(false);
    (FOUND.get(), done)
}

#[test]
fn nothing_of_a_secret_stays_on_the_heap() {
    assert_eq!(left(&[SECRET], || drop(SECRET.to_vec())).0, 1, "a copy that nobody wiped is found");
    let Some(mut chip) = swtpm::start() else { return };
    let mut open = || {
        let watch = Watch { until: Instant::now() + PATIENCE, now: Arc::default(), log: None };
        Chip::new(chip.way(), watch)
    };
    let mut c = open();
    let (found, kept) = left(&[SECRET], || c.seal(&SECRET).unwrap());
    assert_eq!(found, 0, "after sealing");
    drop(c);
    let password = kept.password[..].try_into().unwrap();
    let mut c = open();
    let (found, ()) = left(&[SECRET, password], || assert!(c.unseal(&kept).unwrap()[..] == SECRET));
    assert_eq!(found, 0, "after opening");
}
