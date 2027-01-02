// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How a remote paste's text goes in where the focus is: through the
//! clipboard and the paste keys, or key by key (docs/design.md, "Remote
//! paste").

use std::cell::Cell;
use std::time::{Duration, Instant};

use cbb_core::refusal;

use super::Log;
use super::connector::{Board, How, Item};
use crate::error::Result;
use crate::fail::{Fail, refuse, refuse_as};

/// The most of a paste that is typed out, key by key, instead.
pub(crate) const MAX_TYPED_FALLBACK: usize = 4 << 10;

/// How long the program with the focus has to read a pasted text before the
/// clipboard gets its own back.
pub(crate) const RESTORE_AFTER: Duration = Duration::from_millis(500);

/// How long after that the field with the focus has to show the text before it
/// counts as one that took no paste.
const FIELD_WAIT: Duration = Duration::from_millis(700);
/// The same for a program to ask for the text, where the clipboard tells that:
/// on a busy computer the keys may reach it late.
const READ_WAIT: Duration = Duration::from_millis(2500);
/// How often that is looked at.
const POLL: Duration = Duration::from_millis(20);
/// How long a program that took the text late has for the rest, such as
/// another type of it.
const LATE_READ: Duration = Duration::from_millis(200);

/// Whether the field with the focus took the text that was pasted; None where
/// nothing tells.
pub(crate) type Took<'a> = dyn Fn() -> Option<bool> + 'a;

/// How a desktop puts a text in.
pub(crate) struct Ways<'a> {
    /// Through the clipboard and the paste keys.
    pub paste: &'a dyn Fn(&Took) -> Result<(), Fail>,
    /// Key by key; None where the desktop cannot.
    pub typed: Option<&'a dyn Fn() -> Result<(), Fail>>,
    /// Whether the window with the focus shows another computer's screen or a
    /// virtual machine, where a paste reaches only that window's own
    /// clipboard and typed keys reach the field.
    pub remote: Option<&'a dyn Fn() -> bool>,
    /// The text of the field with the focus: nothing where no field has it, or
    /// one that cannot be read, or one for a password. None where the system
    /// lets no program read a field.
    pub field: Option<&'a dyn Fn() -> Option<String>>,
}

/// Puts text where the focus is, as the computer itself chooses: how's
/// method "type" types it; "paste" types it at once into a remote screen or
/// a virtual machine, else pastes it, and types it into a field that it can
/// read and that did not change. A secret reads no field: it is typed where it
/// could not be pasted. Never both ways: a text that went in would go in
/// twice, and typed lines would run in a terminal.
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
    if let Some(typed) = typed
        && w.remote.is_some_and(|remote| remote())
    {
        return typed();
    }
    let field = w.field.filter(|_| !how.secret);
    let before = field.and_then(|read| read());
    // A field that reads no more, as the focus moved or the field went, took
    // the paste too. Once it did, it did, whatever it shows then.
    let changed = Cell::new(false);
    let took = || {
        let (read, before) = (field?, before.as_ref()?);
        if !changed.get() {
            changed.set(read().as_ref() != Some(before));
        }
        Some(changed.get())
    };
    match ((w.paste)(&took), typed) {
        (Err(Fail::Failed(_)), Some(typed)) if how.secret => return typed(),
        (Err(e), _) => return Err(e),
        (Ok(()), _) => {}
    }
    if took() != Some(false) {
        return Ok(());
    }
    match typed {
        Some(typed) => typed(),
        None if w.typed.is_none() => refuse_as(
            refusal::NO_FIELD,
            "the field with the focus did not take the paste, and this desktop does not type key by key",
        ),
        None if lines => refuse_as(
            refusal::ENTER_OFF,
            "the field with the focus did not take the paste, and typing these lines would press Enter, \
             which this session's user did not allow",
        ),
        None => refuse_as(
            refusal::NO_FIELD,
            "the field with the focus did not take the paste, and the text is too long to type key by key \
             (at most 4 KB)",
        ),
    }
}

/// Puts text into the clipboard, lets press press the paste keys once it is
/// there, and gives the clipboard back what it held, whole, after
/// RESTORE_AFTER, or once a slow program took the text, unless the user copied
/// meanwhile. Where that cannot be, log hears why, and the pasted text stays;
/// but a secret leaves no copy behind.
pub(crate) fn paste_through(
    b: &dyn Board,
    text: &[u8],
    secret: bool,
    press: &dyn Fn() -> Result<(), Fail>,
    took: &Took,
    log: &Log,
) -> Result<(), Fail> {
    let before = b.current();
    b.write(&Item::text(text, secret))?;
    let settled = b.settled();
    // What reads the clipboard by itself at each change, as a clipboard
    // manager does, mostly did so by now.
    let reads = b.reads();
    let pressed = settled.map_err(Fail::from).and_then(|()| press());
    std::thread::sleep(RESTORE_AFTER);
    if pressed.is_ok() {
        wait_for_slow(b, text, reads, took, log);
    }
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

/// Keeps a pasted text in the clipboard for a program that has yet to take it:
/// it would paste what the clipboard held before. The field tells, where it can
/// be read, else the board by its reads since the keys.
fn wait_for_slow(b: &dyn Board, text: &[u8], reads: Option<u32>, took: &Took, log: &Log) {
    let done = || took().or_else(|| Some(b.reads()? != reads?)).unwrap_or(true);
    if done() {
        return;
    }
    let most = if took().is_some() { FIELD_WAIT } else { READ_WAIT };
    let until = Instant::now() + most;
    while !done() {
        if !b.holds(text) {
            return; // the user copied meanwhile
        }
        if Instant::now() >= until {
            log(&cbb_core::said!("cbb: nothing took a pasted text within {:?}", RESTORE_AFTER + most));
            return;
        }
        std::thread::sleep(POLL);
    }
    std::thread::sleep(LATE_READ);
}
