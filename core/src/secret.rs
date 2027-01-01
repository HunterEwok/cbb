// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Secrets in memory and in time: the one comparison the core uses for
//! anything a secret decides (a mark, a confirmation tag, a commitment),
//! and the redacted form a secret takes in `Debug`. Secrets the core holds
//! are wiped when dropped with `zeroize`; docs/core-api.md, "Secrets",
//! lists them.

use core::fmt;

use subtle::ConstantTimeEq;
/// zeroize's types, for the core's callers to keep the secrets the core
/// hands them the same way.
pub use zeroize::{Zeroize, Zeroizing};

/// Whether a and b are equal, in a time that depends only on their
/// lengths. Use it for every comparison one of whose sides is a secret or
/// an authenticator; public values (key hashes, IDs, tags a server sees)
/// may use `==`.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.ct_eq(b).into()
}

/// Writes a secret field in `Debug` as its length only.
pub struct Redacted(pub usize);

impl fmt::Debug for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{} secret bytes>", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ct_eq_is_equality() {
        assert!(ct_eq(b"", b""));
        assert!(ct_eq(&[7; 32], &[7; 32]));
        assert!(!ct_eq(&[7; 32], &[7; 31]));
        let mut b = [7u8; 32];
        for i in 0..32 {
            b[i] ^= 1;
            assert!(!ct_eq(&[7; 32], &b), "{i}");
            b[i] ^= 1;
        }
    }

    #[test]
    fn redacted_shows_no_bytes() {
        assert_eq!(alloc::format!("{:?}", Redacted(32)), "<32 secret bytes>");
    }
}

/// Timing tests in the manner of dudect (Reparaz, Balasch, Verbauwhede,
/// "Dude, is my code constant time?", 2017): two classes of wrong inputs,
/// one that differs from the right value only in its last byte and one
/// that differs in its first, measured in random order; Welch's t-test
/// over the times, the slowest tenth cut off, must not tell the classes
/// apart. They are ignored by default, being slow and sensitive to a busy
/// machine: `cargo test -p cbb-core --release -- --ignored timing --test-threads=1`.
/// A coverage build (cargo llvm-cov sets `coverage`) leaves them out: they
/// never run there, and their own code would count as code not covered.
#[cfg(all(test, not(coverage)))]
mod timing {
    use alloc::vec::Vec;
    use std::time::Instant;

    /// Measurements per class.
    const N: usize = 100_000;
    /// Comparisons in one measurement: a clock that counts in steps of 10 ns
    /// does not see one alone well.
    const CALLS: usize = 16;
    /// The largest |t| taken as no leak. dudect flags 4.5 with far more
    /// measurements; 10 leaves room for a shared machine's noise, and a
    /// comparison that stops at the first different byte gives far more.
    const MAX_T: f64 = 10.0;

    /// The bits of a small generator (SplitMix64), so that the classes'
    /// order is random but each run the same.
    struct Mix(u64);

    impl Mix {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
    }

    /// Welch's t over the two classes' times, the slowest tenth of each cut.
    fn welch(mut a: Vec<f64>, mut b: Vec<f64>) -> f64 {
        let crop = |v: &mut Vec<f64>| {
            v.sort_by(f64::total_cmp);
            v.truncate(v.len() * 9 / 10);
        };
        crop(&mut a);
        crop(&mut b);
        let stats = |v: &[f64]| {
            let n = v.len() as f64;
            let mean = v.iter().sum::<f64>() / n;
            let var = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
            (mean, var, n)
        };
        let ((ma, va, na), (mb, vb, nb)) = (stats(&a), stats(&b));
        (ma - mb) / (va / na + vb / nb).sqrt()
    }

    /// Times check on the two classes of wrong inputs, which differ from the
    /// right value in the byte `at` names for each, in random order, and
    /// returns Welch's t. The classes differ in nothing but the bytes: both
    /// lie in the same place, made by the same steps, and no branch before
    /// or after the measurement asks which one it is.
    fn t_of(right: &[u8], at: [usize; 2], check: impl Fn(&[u8]) -> bool) -> f64 {
        let mut input = right.to_vec();
        let mut times = [Vec::with_capacity(N), Vec::with_capacity(N)];
        let mut mix = Mix(0x5eed);
        // Warm the caches and the branch predictor first.
        for _ in 0..1000 {
            core::hint::black_box(check(core::hint::black_box(&input)));
        }
        while times.iter().any(|t| t.len() < N) {
            let class = (mix.next() & 1) as usize;
            if times[class].len() == N {
                continue;
            }
            let differs = core::hint::black_box(at[class]);
            for (i, (x, r)) in input.iter_mut().zip(right).enumerate() {
                *x = r ^ u8::from(core::hint::black_box(i) == differs);
            }
            let mut ok = false;
            let t = Instant::now();
            for _ in 0..CALLS {
                ok |= core::hint::black_box(check(core::hint::black_box(&input)));
            }
            times[class].push(t.elapsed().as_nanos() as f64);
            assert!(!ok);
        }
        let [a, b] = times;
        let t = welch(a, b);
        std::eprintln!("t = {t:.2}");
        t
    }

    /// A comparison that stops at the first different byte.
    fn stops(a: &[u8], b: &[u8]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| core::hint::black_box(x) == y)
    }

    /// The control: a comparison that stops at the first different byte,
    /// over inputs long enough for the difference to show, is caught.
    #[test]
    #[ignore = "a timing measurement; run with --ignored timing"]
    fn timing_control_catches_an_early_exit() {
        let right = alloc::vec![7u8; 4096];
        let t = t_of(&right, [4095, 0], |x| core::hint::black_box(x) == core::hint::black_box(&right[..]));
        assert!(t.abs() > MAX_T, "t = {t:.1}: the test would not see a leak");
    }

    /// The finest control: an exit one byte later is caught in a secret's 32.
    #[test]
    #[ignore = "a timing measurement; run with --ignored timing"]
    fn timing_control_catches_one_byte() {
        let right = [7u8; 32];
        let t = t_of(&right, [1, 0], |x| stops(x, &right));
        assert!(t.abs() > MAX_T, "t = {t:.1}: the test would not see a leak");
    }

    /// The control of the measurement: it finds no difference between two
    /// classes of the same bytes.
    #[test]
    #[ignore = "a timing measurement; run with --ignored timing"]
    fn timing_control_finds_nothing_in_the_same_bytes() {
        let right = [7u8; 32];
        let t = t_of(&right, [31, 31], |x| super::ct_eq(x, &right));
        assert!(t.abs() < MAX_T, "t = {t:.1}: the measurement itself tells the classes apart");
    }

    #[test]
    #[ignore = "a timing measurement; run with --ignored timing"]
    fn timing_ct_eq() {
        let right = [7u8; 32];
        let t = t_of(&right, [31, 0], |x| super::ct_eq(x, &right));
        assert!(t.abs() < MAX_T, "t = {t:.1}");
    }
}
