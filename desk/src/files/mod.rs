// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The files that the person sends, and those that came.

pub mod downloads;
pub mod names;
pub mod tree;

/// Bytes as the lower-case hex text by which the window and the service name a device.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The bytes of a hex text; none when it is no such text.
pub fn unhex(text: &str) -> Vec<u8> {
    let all: Option<Vec<u8>> = (text.len().is_multiple_of(2) && text.is_ascii())
        .then(|| (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect())
        .flatten();
    all.unwrap_or_default()
}

#[cfg(test)]
mod tests;
