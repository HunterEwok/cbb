// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The Huffman code of HPACK (RFC 7541, appendix B). It is canonical: the
//! codes of one length follow each other in the order of their symbols, so
//! the lengths alone say the whole code.

use alloc::vec::Vec;

/// The length of each byte's code in bits, and of the end of a string, which no
/// string may have.
const LENGTHS: [u8; 257] = [
    13, 23, 28, 28, 28, 28, 28, 28, 28, 24, 30, 28, 28, 30, 28, 28, //
    28, 28, 28, 28, 28, 28, 30, 28, 28, 28, 28, 28, 28, 28, 28, 28, //
    6, 10, 10, 12, 13, 6, 8, 11, 10, 10, 8, 11, 8, 6, 6, 6, //
    5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 7, 8, 15, 6, 12, 10, //
    13, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, //
    7, 7, 7, 7, 7, 7, 7, 7, 8, 7, 8, 13, 19, 13, 14, 6, //
    15, 5, 6, 5, 6, 5, 6, 6, 6, 5, 7, 7, 6, 6, 6, 5, //
    6, 7, 6, 5, 5, 6, 7, 7, 7, 7, 7, 15, 11, 14, 13, 28, //
    20, 22, 20, 20, 22, 22, 22, 23, 22, 23, 23, 23, 23, 23, 24, 23, //
    24, 24, 22, 23, 24, 23, 23, 23, 23, 21, 22, 23, 22, 23, 23, 24, //
    22, 21, 20, 22, 22, 23, 23, 21, 23, 22, 22, 24, 21, 22, 23, 23, //
    21, 21, 22, 21, 23, 22, 23, 23, 20, 22, 22, 22, 23, 22, 22, 23, //
    26, 26, 20, 19, 22, 23, 22, 25, 26, 26, 26, 27, 27, 26, 24, 25, //
    19, 21, 26, 27, 27, 26, 27, 24, 21, 21, 26, 26, 28, 27, 27, 27, //
    20, 24, 20, 21, 22, 21, 21, 23, 22, 22, 25, 25, 24, 24, 26, 23, //
    26, 27, 26, 26, 27, 27, 27, 27, 27, 28, 27, 27, 27, 27, 27, 26, //
    30,
];

/// The symbol of the end of a string.
const END: u16 = 256;
/// The longest code.
const LONGEST: usize = 30;

/// The codes of one length.
#[derive(Clone, Copy)]
struct Row {
    /// The first of them, and how many there are.
    first: u32,
    count: u32,
    /// Where their symbols begin in `Code::symbols`.
    at: usize,
}

struct Code {
    /// The code of each symbol.
    codes: [u32; 257],
    rows: [Row; LONGEST + 1],
    /// The symbols in the order of their codes.
    symbols: [u16; 257],
}

static CODE: Code = build();

// It runs while the core is built, where a mistake is an error of the build.
#[allow(clippy::indexing_slicing, clippy::arithmetic_side_effects)]
const fn build() -> Code {
    let mut code = Code { codes: [0; 257], rows: [Row { first: 0, count: 0, at: 0 }; LONGEST + 1], symbols: [0; 257] };
    let (mut next, mut at, mut length) = (0, 0, 1);
    while length <= LONGEST {
        next <<= 1;
        code.rows[length] = Row { first: next, count: 0, at };
        let mut symbol = 0;
        while symbol < LENGTHS.len() {
            if LENGTHS[symbol] as usize == length {
                code.codes[symbol] = next;
                code.symbols[at] = symbol as u16;
                code.rows[length].count += 1;
                next += 1;
                at += 1;
            }
            symbol += 1;
        }
        length += 1;
    }
    code
}
const _: () = assert!(build().codes[256] == (1 << LONGEST) - 1, "the code is not complete");

/// How many bytes `text` takes in the code.
pub fn encoded_len(text: &[u8]) -> usize {
    let bits =
        text.iter().filter_map(|b| LENGTHS.get(usize::from(*b))).fold(0usize, |n, l| n.saturating_add(usize::from(*l)));
    bits.div_ceil(8)
}

/// Adds `text` in the code to `out`.
pub fn encode(text: &[u8], out: &mut Vec<u8>) {
    // The bits not written yet stand at the low end of `held`: up to 7 of them
    // and one code.
    let (mut held, mut bits) = (0u64, 0u32);
    for b in text {
        let at = usize::from(*b);
        let (Some(code), Some(length)) = (CODE.codes.get(at), LENGTHS.get(at)) else { continue };
        held = held << length | u64::from(*code);
        bits = bits.saturating_add(u32::from(*length));
        while bits >= 8 {
            bits = bits.saturating_sub(8);
            out.push((held >> bits) as u8);
        }
    }
    if bits > 0 {
        // The rest of the last byte is filled with ones.
        let left = 8u32.saturating_sub(bits);
        out.push((held << left) as u8 | 0xffu8.checked_shr(bits).unwrap_or(0));
    }
}

/// Reads a string in the code; None if it is none.
pub fn decode(text: &[u8]) -> Option<Vec<u8>> {
    // The shortest code has 5 bits.
    let mut out = Vec::with_capacity(text.len().saturating_mul(8).div_ceil(5));
    let (mut code, mut length) = (0u32, 0usize);
    for bit in text.iter().flat_map(|b| (0..8).rev().map(move |i| u32::from(b >> i & 1))) {
        code = code << 1 | bit;
        length = length.saturating_add(1);
        // No code is longer.
        let row = CODE.rows.get(length)?;
        let Some(nth) = code.checked_sub(row.first).filter(|n| *n < row.count) else { continue };
        let symbol = *CODE.symbols.get(row.at.saturating_add(nth as usize))?;
        if symbol == END {
            return None;
        }
        out.push(symbol as u8);
        (code, length) = (0, 0);
    }
    // Less than a byte of ones may be left.
    let ones = 1u32.checked_shl(length as u32)?.checked_sub(1)?;
    (length < 8 && code == ones).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strings of RFC 7541, appendix C.
    #[test]
    fn the_strings_of_the_standard() {
        for (text, code) in [
            ("www.example.com", "f1e3c2e5f23a6ba0ab90f4ff"),
            ("no-cache", "a8eb10649cbf"),
            ("custom-key", "25a849e95ba97d7f"),
            ("custom-value", "25a849e95bb8e8b4bf"),
            ("302", "6402"),
            ("private", "aec3771a4b"),
            ("Mon, 21 Oct 2013 20:13:21 GMT", "d07abe941054d444a8200595040b8166e082a62d1bff"),
            ("https://www.example.com", "9d29ad171863c78f0b97c8e9ae82ae43d3"),
        ] {
            let mut out = Vec::new();
            encode(text.as_bytes(), &mut out);
            assert_eq!(crate::bytes::hex(&out), code, "{text}");
            assert_eq!(encoded_len(text.as_bytes()), out.len());
            assert_eq!(decode(&out).unwrap(), text.as_bytes());
        }
    }

    #[test]
    fn every_byte_comes_back() {
        let all: Vec<u8> = (0..=255).chain((0..=255).rev()).collect();
        for part in [&all[..], &all[3..200], &all[..1], &[]] {
            let mut out = Vec::new();
            encode(part, &mut out);
            assert_eq!(out.len(), encoded_len(part));
            assert_eq!(decode(&out).unwrap(), part);
        }
    }

    #[test]
    fn what_is_no_string() {
        assert_eq!(decode(&[0xff]), None, "a whole byte of filling");
        assert_eq!(decode(&[0xff; 4]), None, "the end of a string in it");
        assert_eq!(decode(&[0x00]), None, "filled with zeros");
        assert_eq!(decode(&[0x07]).unwrap(), b"0", "the code of 0 and three ones");
    }
}
