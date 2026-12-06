// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The group simulator guided by coverage: the input is a schedule of
//! bytes (cbb_core::sim::run_bytes), a failed check panics, and besides
//! the code it runs the fuzzer sees the kinds of group state the run
//! reached, as libFuzzer's extra counters, so that an input reaching a new
//! kind of state is kept even when it runs no new code (docs/testing.md,
//! "The simulation").

#![no_main]

use core::sync::atomic::{AtomicU8, Ordering};
use std::sync::LazyLock;

use cbb_core::sim::FACTS;

/// libFuzzer reads this section after each run as more coverage
/// (`__libfuzzer_extra_counters`, Linux) and clears it before the next.
#[used]
#[unsafe(link_section = "__libfuzzer_extra_counters")]
static STATE: [AtomicU8; FACTS as usize] = [const { AtomicU8::new(0) }; FACTS as usize];

/// SIM_FACTS=0 hides the states, so that a merge keeps only what runs new
/// code (tools/sim/fuzz.sh keep).
static FACTS_ON: LazyLock<bool> = LazyLock::new(|| std::env::var("SIM_FACTS").as_deref() != Ok("0"));

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let facts = cbb_core::sim::fuzz(data);
    if *FACTS_ON {
        for f in facts {
            STATE[f as usize].store(1, Ordering::Relaxed);
        }
    }
});
