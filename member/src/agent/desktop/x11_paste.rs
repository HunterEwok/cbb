// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste on X11 (docs/design.md, "Remote paste"): XTEST presses the
//! keys as if the user did, into the window with the focus.
//!
//! A paste puts the text into CLIPBOARD and PRIMARY, presses Shift+Insert,
//! which pastes in GTK, Qt and terminals alike, and gives the clipboard back
//! what it held before, unless the user copied meanwhile. Typing presses a
//! key for each character: the key of a spare keycode that is given that
//! character's keysym in every column, so neither Shift nor the keyboard
//! layout the user chose changes it. The spare keycodes get no keysym again
//! when the text is typed.

use std::cell::RefCell;
use std::collections::VecDeque;

use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::screensaver::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, Keycode, Keysym};
use x11rb::protocol::xtest::{self, ConnectionExt as _};

use super::x11::{X11, x11};
use super::{KEY_PAUSE, keys_inject, keys_inject_media, on_wayland, refuse_locked};
use crate::agent::connector::{Board, How, Target};
use crate::agent::put_in::{Took, Ways, paste_through, put_in};
use crate::agent::remote_apps::remote_app;
use crate::agent::stop::Stop;
use crate::error::{Context, Error, Result};
use crate::fail::{Fail, refuse};
use crate::lockcheck;

// The keysyms the paste presses, from X11's keysymdef.h.
const RETURN: Keysym = 0xff0d;
const TAB: Keysym = 0xff09;
const INSERT: Keysym = 0xff63;
const SHIFT_L: Keysym = 0xffe1;

const NO_KEYS: &str = "this Wayland desktop offers no way to press keys for a paste";

/// The keysym of a character: Latin-1 as it is, the rest by the Unicode
/// keysyms X11 has, 0x1000000 plus the code point.
pub(crate) fn rune_keysym(c: char) -> Keysym {
    match c {
        '\n' => RETURN,
        '\t' => TAB,
        ' '..='~' | '\u{a0}'..='\u{ff}' => c.into(),
        _ => 0x100_0000 + u32::from(c),
    }
}

/// The spare keycodes, each with the keysym it holds now, if any: the one
/// whose key was pressed longest ago first. A program reads what a key gives
/// only after the press and X11 does not say when it did, so that one is the
/// safest to give another keysym.
struct Spare(VecDeque<(Keycode, Option<Keysym>)>);

impl Spare {
    /// The keycode to press for ks, and whether it must be given ks first.
    /// None when there is no spare keycode.
    fn take(&mut self, ks: Keysym) -> Option<(Keycode, bool)> {
        let held = self.0.iter().position(|(_, has)| *has == Some(ks));
        let (code, _) = self.0.remove(held.unwrap_or(0))?;
        self.0.push_back((code, Some(ks)));
        Some((code, held.is_none()))
    }

    /// The keycodes that hold a keysym.
    fn given(&self) -> impl Iterator<Item = Keycode> {
        self.0.iter().filter(|(_, has)| has.is_some()).map(|(code, _)| *code)
    }
}

/// The keyboard mapping a paste uses.
struct Keys<'a> {
    b: &'a X11,
    min: Keycode,
    /// Keysyms per keycode.
    per: u8,
    /// per keysyms for each keycode from min.
    syms: Vec<Keysym>,
    spare: Spare,
}

impl Target for X11 {
    fn name(&self) -> &'static str {
        "desktop"
    }

    fn inject(&self, text: &str, how: &How, stop: &Stop) -> Result<(), Fail> {
        let _one = self.inject.lock().unwrap_or_else(|e| e.into_inner());
        if on_wayland() {
            return match &self.keys {
                Some(kb) => keys_inject(&**kb, self, text, how, &self.log),
                None => refuse(NO_KEYS),
            };
        }
        self.can_press(how)?;
        let keys = RefCell::new(Keys::of(self)?);
        if !matches!(how.method.as_str(), "paste" | "type") {
            return refuse(format!("this desktop pastes or types, not {:?}", how.method));
        }
        let paste = |took: &Took| {
            let press = || Ok(keys.borrow_mut().press(INSERT, true)?);
            paste_through(self, text.as_bytes(), how.secret, &press, took, &self.log)
        };
        let typed = || {
            for c in text.chars() {
                if stop.stopped() {
                    return Err(Error::msg(cbb_core::en!("the agent stops")).into());
                }
                keys.borrow_mut().press(rune_keysym(c), false)?;
            }
            Ok(())
        };
        let remote = || self.remote_active();
        put_in(&Ways { paste: &paste, typed: Some(&typed), remote: Some(&remote), field: None }, text, how)?;
        if how.enter {
            keys.borrow_mut().press(RETURN, false)?;
        }
        Ok(())
    }

    fn inject_media(&self, write: &mut dyn FnMut() -> Result<()>, how: &How, _: &Stop) -> Result<(), Fail> {
        let _one = self.inject.lock().unwrap_or_else(|e| e.into_inner());
        if on_wayland() {
            return match &self.keys {
                Some(kb) => keys_inject_media(&**kb, self, write, how),
                None => refuse(NO_KEYS),
            };
        }
        self.can_press(how)?;
        write()?;
        self.settled()?;
        let mut keys = Keys::of(self)?;
        keys.press(INSERT, true)?;
        if how.enter {
            keys.press(RETURN, false)?;
        }
        Ok(())
    }
}

impl X11 {
    /// Refuses where the session cannot take a paste now: no XTEST, the
    /// session is locked, or the screen saver is on.
    fn can_press(&self, how: &How) -> Result<(), Fail> {
        let has = |name| self.x.extension_information(name).ok().flatten().is_some();
        if !has(xtest::X11_EXTENSION_NAME) {
            return refuse("this desktop cannot press keys for a paste: the X server has no XTEST");
        }
        refuse_locked(lockcheck::reason(how.no_lock_check))?;
        let on = has(screensaver::X11_EXTENSION_NAME)
            && self
                .x
                .screensaver_query_info(self.root)
                .ok()
                .and_then(|r| r.reply().ok())
                .is_some_and(|r| r.state == u8::from(screensaver::State::ON));
        refuse_locked(on.then(|| "the screen saver is on".into()))
    }

    /// Whether the active window, by its WM_CLASS, shows another computer's
    /// screen or a virtual machine (remote_app).
    fn remote_active(&self) -> bool {
        let property = |win, name, typ: AtomEnum, most| {
            self.x.get_property(false, win, self.atom(name), typ, 0, most).ok()?.reply().ok()
        };
        let active = property(self.root, "_NET_ACTIVE_WINDOW", AtomEnum::WINDOW, 1);
        let Some(win) = active.and_then(|p| p.value32()?.next()) else { return false };
        let Some(class) = property(win, "WM_CLASS", AtomEnum::STRING, 64).filter(|p| p.format == 8) else {
            return false;
        };
        // WM_CLASS is the instance name and the class name, each ended by a
        // NUL.
        class.value.split(|b| *b == 0).any(|n| !n.is_empty() && remote_app(&String::from_utf8_lossy(n)))
    }
}

fn no_spare() -> Error {
    Error::msg(cbb_core::en!("the keyboard mapping has no spare keycode to type with"))
}

impl<'a> Keys<'a> {
    /// Reads the keyboard mapping and finds the spare keycodes: those with no
    /// keysym.
    fn of(b: &'a X11) -> Result<Keys<'a>> {
        let (min, max) = (b.x.setup().min_keycode, b.x.setup().max_keycode);
        let got = b.x.get_keyboard_mapping(min, max - min + 1).map_err(x11)?;
        let got = got.reply().context("reading the keyboard mapping")?;
        let (per, syms, spare) = (got.keysyms_per_keycode, got.keysyms, Spare(VecDeque::new()));
        let mut keys = Keys { b, min, per, syms, spare };
        let spare = keys.columns().filter(|(_, syms)| syms.iter().all(|s| *s == 0)).map(|(code, _)| (code, None));
        keys.spare = Spare(spare.collect());
        if keys.spare.0.is_empty() {
            return Err(no_spare());
        }
        Ok(keys)
    }

    /// Each keycode with its keysyms.
    fn columns(&self) -> impl Iterator<Item = (Keycode, &[Keysym])> {
        (self.min..=Keycode::MAX).zip(self.syms.chunks_exact(usize::from(self.per).max(1)))
    }

    /// The keycode that gives ks without a modifier, in the first column.
    fn mapped(&self, ks: Keysym) -> Option<Keycode> {
        self.columns().find(|(_, syms)| syms.first() == Some(&ks)).map(|(code, _)| code)
    }

    /// A keycode for ks: a spare one that holds it already, or the one pressed
    /// longest ago, given ks in every column.
    fn keycode(&mut self, ks: Keysym) -> Result<Keycode> {
        let (code, give) = self.spare.take(ks).ok_or_else(no_spare)?;
        if !give {
            return Ok(code);
        }
        let syms = vec![ks; usize::from(self.per)];
        let set = self.b.x.change_keyboard_mapping(1, code, self.per, &syms).map_err(x11)?;
        set.check().context("mapping a keycode for a key")?;
        std::thread::sleep(KEY_PAUSE); // the programs reread the mapping on MappingNotify
        Ok(code)
    }

    /// Presses and releases the key of ks, with Shift held when shift is set.
    /// Return, Insert and Shift use the keyboard's own keys.
    fn press(&mut self, ks: Keysym, shift: bool) -> Result<()> {
        let own = if matches!(ks, RETURN | INSERT) { self.mapped(ks) } else { None };
        let code = match own {
            Some(code) => code,
            None => self.keycode(ks)?,
        };
        let shift = match shift.then(|| self.mapped(SHIFT_L)) {
            None => None,
            Some(Some(code)) => Some(code),
            Some(None) => return Err(Error::msg(cbb_core::en!("the keyboard mapping has no Shift key"))),
        };
        let down = shift.into_iter().chain([code]).map(|c| (KEY_PRESS_EVENT, c));
        let up = [code].into_iter().chain(shift).map(|c| (KEY_RELEASE_EVENT, c));
        for (event, code) in down.chain(up) {
            self.b.x.xtest_fake_input(event, code, x11rb::CURRENT_TIME, x11rb::NONE, 0, 0, 0).map_err(x11)?;
        }
        self.settle().context("pressing a key")?;
        std::thread::sleep(KEY_PAUSE);
        Ok(())
    }

    /// A round trip, which makes sure that the server took what came before.
    fn settle(&self) -> std::result::Result<(), x11rb::errors::ReplyError> {
        self.b.x.get_input_focus()?.reply().map(|_| ())
    }
}

/// Gives the spare keycodes it used no keysym again.
impl Drop for Keys<'_> {
    fn drop(&mut self) {
        if self.spare.given().next().is_none() {
            return;
        }
        std::thread::sleep(10 * KEY_PAUSE); // let the last key be read with its keysym
        let none = vec![0; usize::from(self.per)];
        for code in self.spare.given() {
            let _ = self.b.x.change_keyboard_mapping(1, code, self.per, &none);
        }
        // So that the X server has the mappings back before the next paste; the
        // answer itself is not needed.
        let _ = self.settle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key pressed again a moment ago keeps its keysym; the one pressed
    /// longest ago gets the next one.
    #[test]
    fn the_key_pressed_longest_ago_changes() {
        let mut spare = Spare([10, 11, 12].map(|code| (code, None)).into());
        let mut take = |ks| spare.take(ks).unwrap();
        assert_eq!([take(1), take(2), take(3)], [(10, true), (11, true), (12, true)]);
        assert_eq!(take(1), (10, false));
        assert_eq!([take(4), take(1), take(5), take(2)], [(11, true), (10, false), (12, true), (11, true)]);
        assert_eq!(spare.given().collect::<Vec<_>>(), [10, 12, 11]);
        assert_eq!(Spare(VecDeque::new()).take(1), None);
    }
}
