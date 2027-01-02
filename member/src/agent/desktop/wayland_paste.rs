// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste on Wayland (docs/design.md, "Remote paste"): a virtual
//! keyboard (zwp_virtual_keyboard_v1, in sway, Hyprland, labwc and other
//! wlroots compositors) presses the keys into the window with the focus.
//!
//! The virtual keyboard brings its own keymap: one key for each character of
//! the text, by its Unicode keysym, so any character is typed whatever layout
//! the user chose. A paste puts the text into the clipboard and the primary
//! selection through data-control, presses Shift+Insert, and gives the
//! clipboard back what it held, unless the user copied meanwhile.

use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::MutexGuard;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use super::wayland::{Kind, Wayland};
use super::wl::Request;
use super::{KEY_PAUSE, keys_inject, keys_inject_media, refuse_locked};
use crate::agent::connector::{Board, Gone, How, Target};
use crate::agent::put_in::{Took, Ways, paste_through, put_in};
use crate::agent::stop::Stop;
use crate::error::{Context, Error, Result};
use crate::fail::{Fail, refuse};
use crate::lockcheck;

pub(super) const VIRTUAL_KEYBOARDS: &str = "zwp_virtual_keyboard_manager_v1";

// Opcodes of the virtual keyboard protocol.
const MANAGER_CREATE: u16 = 0;
const KEYBOARD_KEYMAP: u16 = 0;
const KEYBOARD_KEY: u16 = 1;
const KEYBOARD_MODIFIERS: u16 = 2;

const KEYMAP_XKB_V1: u32 = 1;
const PRESSED: u32 = 1;
const RELEASED: u32 = 0;
const SHIFT: u32 = 1;

/// How many keys one keymap holds: keycodes 9 to 255.
const KEYS_PER_MAP: usize = 247;

/// How long the compositor has to answer.
const ANSWER: Duration = Duration::from_secs(5);

/// The paste state of a board, which one paste at a time has.
#[derive(Default)]
pub(crate) struct Inject {
    keyboard: Option<Keyboard>,
}

/// The virtual keyboard, made at the first paste.
struct Keyboard {
    id: u32,
    /// The keys' timestamps count from here.
    start: Instant,
    /// The keysyms of the keymap it has now.
    syms: Vec<String>,
}

/// The name xkbcommon knows a character's keysym by.
pub(crate) fn keysym_name(c: char) -> String {
    match c {
        '\n' => "Return".into(),
        '\t' => "Tab".into(),
        _ => format!("U{:04X}", u32::from(c)),
    }
}

/// A keymap with one key for each keysym, keycode 9 for the first.
pub(crate) fn keymap(syms: &[String]) -> String {
    let mut m = format!("xkb_keymap {{\nxkb_keycodes \"cbb\" {{\nminimum = 8;\nmaximum = {};\n", 9 + syms.len());
    for i in 0..syms.len() {
        let _ = writeln!(m, "<K{i}> = {};", 9 + i);
    }
    m.push_str("};\nxkb_types \"cbb\" { include \"complete\" };\n");
    m.push_str("xkb_compatibility \"cbb\" { include \"complete\" };\nxkb_symbols \"cbb\" {\n");
    for (i, s) in syms.iter().enumerate() {
        let _ = writeln!(m, "key <K{i}> {{[ {s} ]}};");
    }
    m.push_str("};\n};\n");
    m
}

impl Target for Wayland {
    fn name(&self) -> &'static str {
        "desktop"
    }

    fn inject(&self, text: &str, how: &How, stop: &Stop) -> Result<(), Fail> {
        let mut inject = self.injecting();
        let Some(manager) = self.keyboards else {
            return match &self.keys {
                Some(kb) => keys_inject(&**kb, self, text, how, &self.log),
                None => refuse("this compositor offers no virtual keyboard to paste with"),
            };
        };
        refuse_locked(lockcheck::reason(how.no_lock_check))?;
        let keyboard = std::cell::RefCell::new(self.keyboard(&mut inject, manager)?);
        if !matches!(how.method.as_str(), "paste" | "type") {
            return refuse(format!("this desktop pastes or types, not {:?}", how.method));
        }
        let paste = |took: &Took| {
            let press = || Ok(self.press(&mut keyboard.borrow_mut(), &["Insert".into()], SHIFT)?);
            paste_through(self, text.as_bytes(), how.secret, &press, took, &self.log)
        };
        let typed = || {
            self.sync()?; // a compositor that hangs gets no keys to press later
            self.type_text(&mut keyboard.borrow_mut(), text, stop)
        };
        // Wayland tells no program which window has the focus, nor what its
        // field holds: a paste stays a paste here.
        put_in(&Ways { paste: &paste, typed: Some(&typed), remote: None, field: None }, text, how)?;
        self.enter(&mut keyboard.borrow_mut(), how)
    }

    fn inject_media(&self, write: &mut dyn FnMut() -> Result<()>, how: &How, _: &Stop) -> Result<(), Fail> {
        let mut inject = self.injecting();
        let Some(manager) = self.keyboards else {
            return match &self.keys {
                Some(kb) => keys_inject_media(&**kb, self, write, how),
                None => refuse("this compositor offers no virtual keyboard to paste with"),
            };
        };
        refuse_locked(lockcheck::reason(how.no_lock_check))?;
        let keyboard = self.keyboard(&mut inject, manager)?;
        write()?;
        self.settled()?;
        self.press(keyboard, &["Insert".into()], SHIFT)?;
        self.enter(keyboard, how)
    }
}

impl Wayland {
    fn injecting(&self) -> MutexGuard<'_, Inject> {
        self.inject.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn keyboard<'a>(&self, inject: &'a mut Inject, manager: u32) -> Result<&'a mut Keyboard> {
        if inject.keyboard.is_none() {
            let args = |id| Request::new().uint(self.seat).uint(id);
            let id = self.conn.create(manager, MANAGER_CREATE, Kind::Silent, args)?;
            inject.keyboard = Some(Keyboard { id, start: Instant::now(), syms: Vec::new() });
        }
        inject.keyboard.as_mut().ok_or_else(|| Error::msg("this compositor made no keyboard"))
    }

    fn enter(&self, k: &mut Keyboard, how: &How) -> Result<(), Fail> {
        if how.enter {
            self.press(k, &["Return".into()], 0)?;
        }
        Ok(())
    }

    /// Types text key by key, a keymap for every KEYS_PER_MAP different
    /// characters; it ends early at the stop.
    fn type_text(&self, k: &mut Keyboard, text: &str, stop: &Stop) -> Result<(), Fail> {
        let syms: Vec<String> = text.chars().map(keysym_name).collect();
        let mut rest = &syms[..];
        while !rest.is_empty() {
            if stop.stopped() {
                return Err(Error::msg(cbb_core::en!("the agent stops")).into());
            }
            let mut seen = std::collections::HashSet::new();
            let n = rest
                .iter()
                .position(|s| {
                    let over = seen.len() == KEYS_PER_MAP && !seen.contains(s);
                    seen.insert(s);
                    over
                })
                .unwrap_or(rest.len());
            self.press(k, &rest[..n], 0)?;
            rest = &rest[n..];
        }
        Ok(())
    }

    /// Presses and releases a key for each keysym in syms, at most
    /// KEYS_PER_MAP different ones, with the modifiers mods held: it gives the
    /// keyboard a keymap of those keysyms first, unless it has them.
    fn press(&self, k: &mut Keyboard, syms: &[String], mods: u32) -> Result<()> {
        if !syms.iter().all(|s| k.syms.contains(s)) {
            let mut all: Vec<String> = Vec::new();
            for s in syms {
                if !all.contains(s) {
                    all.push(s.clone());
                }
            }
            self.give_keymap(k, all)?;
        }
        let modifiers =
            |mods: u32| self.conn.send(k.id, KEYBOARD_MODIFIERS, &Request::new().uint(mods).uint(0).uint(0).uint(0));
        if mods != 0 {
            modifiers(mods)?;
        }
        for s in syms {
            // The protocol's keys are evdev codes, 8 below the keymap's.
            let code = k.syms.iter().position(|have| have == s).unwrap_or_default() as u32 + 1;
            for state in [PRESSED, RELEASED] {
                let at = k.start.elapsed().as_millis() as u32; // it wraps, as the protocol says
                self.conn.send(k.id, KEYBOARD_KEY, &Request::new().uint(at).uint(code).uint(state))?;
            }
            std::thread::sleep(KEY_PAUSE);
        }
        if mods != 0 {
            modifiers(0)?;
        }
        self.sync()
    }

    fn give_keymap(&self, k: &mut Keyboard, syms: Vec<String>) -> Result<()> {
        let making = || "making the keymap";
        let mut text = keymap(&syms).into_bytes();
        text.push(0);
        // A file in memory with no name, for the compositor to map.
        let fd = rustix::fs::memfd_create(c"cbb-keymap", rustix::fs::MemfdFlags::CLOEXEC)
            .map_err(std::io::Error::from)
            .context(making())?;
        let mut file = std::fs::File::from(fd);
        file.write_all(&text).context(making())?;
        let fd = file.into();
        self.conn.send(k.id, KEYBOARD_KEYMAP, &Request::new().uint(KEYMAP_XKB_V1).fd(&fd).uint(text.len() as u32))?;
        k.syms = syms;
        self.sync()?;
        std::thread::sleep(10 * KEY_PAUSE); // the programs take the new keymap
        Ok(())
    }

    /// Waits until the compositor handled every request sent before.
    pub(super) fn sync(&self) -> Result<()> {
        match self.conn.sync()?.recv_timeout(ANSWER) {
            Ok(()) => Ok(()),
            Err(RecvTimeoutError::Timeout) => Err(Error::msg(cbb_core::en!("the compositor did not answer"))),
            Err(RecvTimeoutError::Disconnected) => Err(self
                .changes
                .gone()
                .unwrap_or_else(|| Gone::error(cbb_core::en!("wayland: the connection to the compositor ended")))),
        }
    }
}
