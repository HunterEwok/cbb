// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How a remote paste's text goes in where the focus is: through the
//! clipboard and the paste keys, or key by key (docs/design.md, "Remote
//! paste").

use std::time::Duration;

use super::Log;
use super::connector::{Board, How, Item};
use crate::error::Result;
use crate::pastehelper::{Fail, refuse};

/// The most of a paste that is typed out, key by key, instead.
pub(crate) const MAX_TYPED_FALLBACK: usize = 4 << 10;

/// How long the program with the focus has to read a pasted text before the
/// clipboard gets its own back.
pub(crate) const RESTORE_AFTER: Duration = Duration::from_millis(500);

/// How a desktop puts a text in.
pub(crate) struct Ways<'a> {
    /// Through the clipboard and the paste keys.
    pub paste: &'a dyn Fn() -> Result<(), Fail>,
    /// Key by key; None where the desktop cannot.
    pub typed: Option<&'a dyn Fn() -> Result<(), Fail>>,
    /// Whether the window with the focus shows another computer's screen or a
    /// virtual machine, where a paste reaches only that window's own
    /// clipboard and typed keys reach the field.
    pub remote: Option<&'a dyn Fn() -> bool>,
}

/// Puts text where the focus is, as the computer itself chooses: how's
/// method "type" types it; "paste" types it at once into a remote screen or
/// a virtual machine, else pastes it. A secret that could not be pasted is
/// typed. Never both ways: a text that went in would go in twice, and typed
/// lines would run in a terminal.
pub(crate) fn put_in(w: &Ways, text: &str, how: &How) -> Result<(), Fail> {
    if how.method == "type" {
        return match w.typed {
            Some(typed) => typed(),
            None => refuse("this desktop pastes but does not type key by key; send it as a paste"),
        };
    }
    // Typed lines press Return, which runs them in a terminal: a paste with
    // lines is typed out only where the session's user allowed Enter.
    let lines = text.contains(['\r', '\n']) && !how.enter_allowed;
    let typed = w.typed.filter(|_| text.len() <= MAX_TYPED_FALLBACK && !lines);
    match typed {
        Some(typed) if w.remote.is_some_and(|remote| remote()) => typed(),
        Some(typed) if how.secret => match (w.paste)() {
            Err(Fail::Failed(_)) => typed(),
            done => done,
        },
        _ => (w.paste)(),
    }
}

/// Puts text into the clipboard, lets press press the paste keys once it is
/// there, and gives
/// the clipboard back what it held, whole, after RESTORE_AFTER, unless the
/// user copied meanwhile. Where that cannot be, log hears why, and the pasted
/// text stays; but a secret leaves no copy behind.
pub(crate) fn paste_through(
    b: &dyn Board,
    text: &[u8],
    secret: bool,
    press: &dyn Fn() -> Result<(), Fail>,
    log: &Log,
) -> Result<(), Fail> {
    let before = b.current();
    b.write(&Item::text(text, secret))?;
    let pressed = b.settled().map_err(Fail::from).and_then(|()| press());
    std::thread::sleep(RESTORE_AFTER);
    if !b.holds(text) {
        return pressed; // the user copied meanwhile
    }
    let back = match before {
        Ok(Some(it)) => b.write(&it),
        Ok(None) => b.clear_if_unchanged(),
        Err(e) => Err(e),
    };
    // The paste itself went in, or not, whatever came of this: the sender must
    // not take it for one that failed, and send it again.
    if let Err(e) = back {
        log(&cbb_core::said!("cbb: what the clipboard held before a paste does not come back: {}", e.for_log()));
        if secret && let Err(e) = b.clear_if_unchanged() {
            log(&cbb_core::said!("cbb: giving up an expired secret: {}", e.for_log()));
        }
    }
    pressed
}
