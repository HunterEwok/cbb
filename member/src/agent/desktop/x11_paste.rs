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
use std::collections::HashMap;

use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::screensaver::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, Keycode, Keysym};
use x11rb::protocol::xtest::{self, ConnectionExt as _};

use super::x11::{X11, x11};
use super::{KEY_PAUSE, keys_inject, keys_inject_media, on_wayland, refuse_locked};
use crate::agent::connector::{Board, How, Target};
use crate::agent::put_in::{Ways, paste_through, put_in};
use crate::agent::remote_apps::remote_app;
use crate::agent::stop::Stop;
use crate::error::{Context, Error, Result};
use crate::lockcheck;
use crate::pastehelper::{Fail, refuse};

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

/// The keyboard mapping a paste uses.
struct Keys<'a> {
    b: &'a X11,
    min: Keycode,
    /// Keysyms per keycode.
    per: u8,
    /// per keysyms for each keycode from min.
    syms: Vec<Keysym>,
    spare: Vec<Keycode>,
    /// The spare keycode to give the next keysym.
    next: usize,
    /// The spare keycodes that hold a keysym now.
    given: HashMap<Keysym, Keycode>,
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
        let paste = || {
            let press = || Ok(keys.borrow_mut().press(INSERT, true)?);
            paste_through(self, text.as_bytes(), how.secret, &press, &self.log)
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
        put_in(&Ways { paste: &paste, typed: Some(&typed), remote: Some(&remote) }, text, how)?;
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

impl<'a> Keys<'a> {
    /// Reads the keyboard mapping and finds the spare keycodes: those with no
    /// keysym.
    fn of(b: &'a X11) -> Result<Keys<'a>> {
        let (min, max) = (b.x.setup().min_keycode, b.x.setup().max_keycode);
        let got = b.x.get_keyboard_mapping(min, max - min + 1).map_err(x11)?;
        let got = got.reply().context("reading the keyboard mapping")?;
        let mut keys = Keys {
            b,
            min,
            per: got.keysyms_per_keycode,
            syms: got.keysyms,
            spare: Vec::new(),
            next: 0,
            given: HashMap::new(),
        };
        keys.spare = keys.columns().filter(|(_, syms)| syms.iter().all(|s| *s == 0)).map(|(code, _)| code).collect();
        if keys.spare.is_empty() {
            return Err(Error::msg(cbb_core::en!("the keyboard mapping has no spare keycode to type with")));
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

    /// A keycode for ks: a spare one that holds it already, or the next spare
    /// one, given ks in every column.
    fn keycode(&mut self, ks: Keysym) -> Result<Keycode> {
        if let Some(code) = self.given.get(&ks) {
            return Ok(*code);
        }
        let code = self.spare[self.next % self.spare.len()];
        self.next += 1;
        self.given.retain(|_, c| *c != code);
        let syms = vec![ks; usize::from(self.per)];
        let set = self.b.x.change_keyboard_mapping(1, code, self.per, &syms).map_err(x11)?;
        set.check().context("mapping a keycode for a key")?;
        self.given.insert(ks, code);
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
        if self.given.is_empty() {
            return;
        }
        std::thread::sleep(10 * KEY_PAUSE); // let the last key be read with its keysym
        let none = vec![0; usize::from(self.per)];
        for code in self.given.values() {
            let _ = self.b.x.change_keyboard_mapping(1, *code, self.per, &none);
        }
        // So that the X server has the mappings back before the next paste; the
        // answer itself is not needed.
        let _ = self.settle();
    }
}
