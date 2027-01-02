// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The key events of a remote paste on Windows, as SendInput takes them.

const TAB: u16 = 0x09;
const RETURN: u16 = 0x0d;
const CONTROL: u16 = 0x11;
const V: u16 = 0x56;

/// One event of the keyboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key {
    pub what: What,
    pub up: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    /// A virtual key.
    Virtual(u16),
    /// A UTF-16 unit, which no keyboard layout changes.
    Unit(u16),
}

const KEY_UP: u32 = 0x0002;
const UNICODE: u32 = 0x0004;

impl Key {
    /// The virtual key, the scan code and the flags of KEYBDINPUT.
    pub fn event(&self) -> (u16, u16, u32) {
        let up = if self.up { KEY_UP } else { 0 };
        match self.what {
            What::Virtual(key) => (key, 0, up),
            What::Unit(unit) => (0, unit, UNICODE | up),
        }
    }
}

fn press(what: What) -> [Key; 2] {
    [Key { what, up: false }, Key { what, up: true }]
}

/// Ctrl+V.
pub fn paste() -> Vec<Key> {
    let [down, up] = press(What::Virtual(CONTROL));
    let [v_down, v_up] = press(What::Virtual(V));
    vec![down, v_down, v_up, up]
}

pub fn enter() -> Vec<Key> {
    press(What::Virtual(RETURN)).to_vec()
}

/// The keys that type text: Enter for a line break, Tab for a tab, and each
/// other UTF-16 unit as itself, a surrogate pair as two.
pub fn typing(text: &str) -> Vec<Key> {
    text.encode_utf16()
        .flat_map(|u| {
            press(match u {
                0x0a => What::Virtual(RETURN),
                0x09 => What::Virtual(TAB),
                u => What::Unit(u),
            })
        })
        .collect()
}
