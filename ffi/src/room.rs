// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Room on the stack for the engine. The app calls it from threads of its
//! system, and on Apple's those of Swift's tasks and of Dispatch have half a
//! megabyte: the post-quantum signatures, whose matrices lie on the stack, take
//! more, and the app would end. So each call runs on a thread of its own.

/// What a call may take, as Rust gives its own threads. Only the pages that
/// it touches are memory.
const STACK: usize = 2 * 1024 * 1024;

/// Runs `f` with that much room, while the caller waits; a panic goes on in the caller.
/// An error when the system makes no thread.
pub fn with<T: Send>(f: impl FnOnce() -> T + Send) -> std::io::Result<T> {
    std::thread::scope(|s| {
        let call = std::thread::Builder::new().name("cbb-call".into()).stack_size(STACK).spawn_scoped(s, f)?;
        Ok(call.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
    })
}
