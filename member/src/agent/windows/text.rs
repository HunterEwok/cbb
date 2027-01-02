// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Text on the clipboard of Windows, CF_UNICODETEXT: UTF-16 up to the first
//! NUL, whose lines end with CR LF; the group carries them with LF.

/// The text of a CF_UNICODETEXT block.
pub fn parse(data: &[u8]) -> Vec<u8> {
    let units = data.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).take_while(|u| *u != 0);
    let text: String = char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect();
    text.replace("\r\n", "\n").into_bytes()
}

/// The CF_UNICODETEXT block of a text, up to its first NUL.
pub fn make(text: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(text);
    let text = text.split('\0').next().unwrap_or_default().replace("\r\n", "\n").replace('\n', "\r\n");
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}
