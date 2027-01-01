// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The digits of a new device as a person types them. The screens of the apps
//! take this file too (`screens/src/joining.rs`), so that they never refuse
//! what the core reads: it uses nothing of the core.

/// Each digit of `text` as ASCII has it, without what is there for the eye;
/// `None` in the place of anything else.
pub(crate) fn read(text: &str) -> impl Iterator<Item = Option<u8>> + '_ {
    text.chars().filter(|c| !matches!(c, ' ' | '-' | '\u{a0}')).map(ascii)
}

/// The digit `c` as ASCII has it. A keyboard for Arabic, Persian or Hindi may
/// write the digits of its own script.
fn ascii(c: char) -> Option<u8> {
    let starts = [0x30, 0x660, 0x6f0, 0x966];
    let digit = starts.iter().find_map(|s| u32::from(c).checked_sub(*s).filter(|d| *d < 10));
    digit.and_then(|d| u8::try_from(d).ok()).map(|d| b'0'.saturating_add(d))
}
