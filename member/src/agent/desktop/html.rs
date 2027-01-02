// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Formatted text as the programs of a Linux desktop give it.

/// The formatted text of a clipboard's text/html: UTF-8, or UTF-16 with a
/// byte order mark, as some programs on X11 still give it. A UTF-8 byte
/// order mark and trailing NULs go.
pub(crate) fn html_text(data: &[u8]) -> Vec<u8> {
    let wide = |units: &[u8], of: fn([u8; 2]) -> u16| {
        let units = units.as_chunks::<2>().0.iter().map(|u| of(*u));
        char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect::<String>()
    };
    let text = match data {
        [0xff, 0xfe, units @ ..] => wide(units, u16::from_le_bytes).into_bytes(),
        [0xfe, 0xff, units @ ..] => wide(units, u16::from_be_bytes).into_bytes(),
        _ => data.to_vec(),
    };
    let text = text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&text);
    let end = text.iter().rposition(|b| *b != 0).map_or(0, |i| i + 1);
    text[..end].to_vec()
}
