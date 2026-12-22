// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A panic stops at the C functions (docs/core-api.md, "Panics"). The
//! apps' library is built with unwinding (the profile `app`), so a panic in
//! a call becomes that call's answer, code 5 `panic`, whose details say
//! what broke and where. The engine answers for its own threads
//! (`cbb_engine::cpb`).
//! Built with `panic = "abort"`, as the computers' `cbb` is, nothing
//! unwinds: the hook still records what broke, then the process ends and
//! the system's service manager starts it again.

use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::{Mutex, Once, PoisonError};

static HOOK: Once = Once::new();
static LAST: Mutex<Option<String>> = Mutex::new(None);

/// What broke and where, as the answer's details carry it:
/// the panic's message, its file, line and column, and the thread.
fn describe(info: &PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    let what = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic without a message".to_string());
    let at = info.location().map(|l| format!(" at {}:{}:{}", l.file(), l.line(), l.column())).unwrap_or_default();
    let thread = std::thread::current();
    let name = thread.name().map(|n| format!(" in thread {n}")).unwrap_or_default();
    format!("panic: {what}{at}{name}")
}

/// Puts the hook in place once, before anything this library runs can
/// panic; the hook it replaces still runs after it.
pub fn install() {
    HOOK.call_once(|| {
        let earlier = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            *LAST.lock().unwrap_or_else(PoisonError::into_inner) = Some(describe(info));
            earlier(info);
        }));
    });
}

/// The description of the last panic, empty when none was recorded.
fn last() -> String {
    LAST.lock().unwrap_or_else(PoisonError::into_inner).clone().unwrap_or_default()
}

/// The answer of a call that panicked.
pub fn panicked() -> Vec<u8> {
    cbb_core::api::panic_answer(&last())
}

/// Runs f, or gives what `fallback` makes when f panics.
pub fn or<T>(fallback: impl FnOnce() -> T, f: impl FnOnce() -> T) -> T {
    install();
    panic::catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| fallback())
}

/// Runs f, which gives an answer, or answers code 5 when it panics.
pub fn answer(f: impl FnOnce() -> Vec<u8>) -> Vec<u8> {
    or(panicked, f)
}

/// The answer of the last panic, for a function that could answer only
/// null; None when nothing panicked.
pub fn last_answer() -> Option<Vec<u8>> {
    LAST.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|d| cbb_core::api::panic_answer(d))
}

/// Panics, inside the guard: the wrappers' tests check that the answer is
/// code 5 and that the app goes on (`cbb_test_panic`).
pub fn test_panic() -> Vec<u8> {
    answer(|| {
        #[allow(clippy::panic, reason = "the wrappers' tests need one panic to catch")]
        {
            panic!("cbb_test_panic: a panic the wrappers' tests ask for")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_is_an_answer() {
        let t = std::thread::Builder::new().name("node".into()).spawn(test_panic).unwrap();
        let a: serde_json::Value = serde_json::from_slice(&t.join().unwrap()).unwrap();
        assert_eq!(a["error"]["code"], 5, "{a}");
        assert_eq!(a["error"]["name"], "panic");
        let details = a["error"]["details"].as_str().unwrap();
        assert!(details.starts_with("panic: cbb_test_panic:") && details.contains("guard.rs:"), "{details}");
        assert!(details.ends_with("in thread node"), "{details}");
        assert_eq!(answer(|| b"{}".to_vec()), b"{}");
        assert!(last_answer().is_some());
    }
}
