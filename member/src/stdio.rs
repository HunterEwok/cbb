// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a command prints. The standard library's `print!`, `println!` and
//! `eprintln!` panic when nobody reads any more, as after `cbb status | head`;
//! the ones here, which take their place in this crate, end the command
//! quietly instead, as the system ends other programs by SIGPIPE. Rust leaves
//! that signal off, and the service needs it off for its sockets.

use std::fmt::Arguments;
use std::io::{ErrorKind, Write};

/// The exit code of a command whose reader has gone: 128 and SIGPIPE's
/// number, what a shell shows for a program that the signal ended.
pub const READER_GONE: i32 = 141;

/// Writes to the standard output, or ends the command.
pub fn out(text: Arguments) {
    if cfg!(test) {
        // The test runner keeps this output for a test that fails.
        std::print!("{text}");
    } else if let Err(e) = std::io::stdout().write_fmt(text) {
        ends(&e);
    }
}

/// Writes the bytes to the standard output and flushes them; an error is the
/// command's, but a reader that has gone ends it.
pub fn whole(bytes: &[u8]) -> std::io::Result<()> {
    let mut out = std::io::stdout();
    let wrote = out.write_all(bytes).and_then(|()| out.flush());
    if let Err(e) = &wrote
        && e.kind() == ErrorKind::BrokenPipe
    {
        ends(e);
    }
    wrote
}

/// Writes to the standard error; when that fails there is no place left to
/// say so.
pub fn err(text: Arguments) {
    if cfg!(test) {
        std::eprint!("{text}");
    } else {
        let _ = std::io::stderr().write_fmt(text);
    }
}

fn ends(e: &std::io::Error) -> ! {
    if e.kind() == ErrorKind::BrokenPipe {
        std::process::exit(READER_GONE);
    }
    err(format_args!("cbb: {}: {e}\n", tr!("cannot write the text")));
    std::process::exit(1)
}

macro_rules! print {
    ($($text:tt)*) => { $crate::stdio::out(::std::format_args!($($text)*)) };
}

macro_rules! println {
    () => { $crate::stdio::out(::std::format_args!("\n")) };
    ($($text:tt)*) => { $crate::stdio::out(::std::format_args!("{}\n", ::std::format_args!($($text)*))) };
}

macro_rules! eprint {
    ($($text:tt)*) => { $crate::stdio::err(::std::format_args!($($text)*)) };
}

macro_rules! eprintln {
    ($($text:tt)*) => { $crate::stdio::err(::std::format_args!("{}\n", ::std::format_args!($($text)*))) };
}
