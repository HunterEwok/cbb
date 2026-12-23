// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Random bytes for what runs on the bus: from the platform. The tests'
//! simulation draws them from the number of its run instead, so that the run
//! repeats (docs/testing.md, "The simulation").

/// Fills `bytes` from the platform.
pub(crate) fn fill(bytes: &mut [u8]) -> Result<(), getrandom::Error> {
    #[cfg(all(feature = "std", feature = "testkit"))]
    if testing::fill(bytes) {
        return Ok(());
    }
    getrandom::fill(bytes)
}

/// Randomness from a number, for tests; never in a release.
#[cfg(all(feature = "std", feature = "testkit"))]
pub mod testing {
    use core::cell::RefCell;
    use core::marker::PhantomData;

    use chacha20::ChaCha20Rng;
    use chacha20::rand_core::{Rng, SeedableRng};

    std::thread_local! {
        static DRAWN: RefCell<Option<ChaCha20Rng>> = const { RefCell::new(None) };
    }

    /// While it lives, this thread draws its random bytes from a number.
    pub struct Repeats(PhantomData<*const ()>);

    impl Repeats {
        /// Draws from `number` from now on.
        pub fn from(number: u64) -> Repeats {
            DRAWN.with_borrow_mut(|d| *d = Some(ChaCha20Rng::seed_from_u64(number)));
            Repeats(PhantomData)
        }
    }

    impl Drop for Repeats {
        fn drop(&mut self) {
            DRAWN.with_borrow_mut(|d| *d = None);
        }
    }

    /// Fills `bytes` if this thread draws from a number.
    pub(super) fn fill(bytes: &mut [u8]) -> bool {
        DRAWN.with_borrow_mut(|d| d.as_mut().map(|r| r.fill_bytes(bytes)).is_some())
    }
}
