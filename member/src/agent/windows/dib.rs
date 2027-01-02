// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Bitmaps on the clipboard of Windows (DIB): a BITMAPINFOHEADER, or one of
//! its longer versions, the color masks or the palette, and the rows of
//! pixels, from the bottom unless the height is negative. They are read as
//! the PNG the group carries, and written from the image it carries.

use crate::agent::images::{Pixels, encode_png, too_large};
use crate::error::{Error, Result};

const BI_RGB: u32 = 0;
const BI_BITFIELDS: u32 = 3;
const BI_ALPHABITFIELDS: u32 = 6;
/// 'sRGB'.
const LCS_SRGB: u32 = 0x7352_4742;
const LCS_GM_IMAGES: u32 = 4;
const PLAIN_HEADER: usize = 40;
const V5_HEADER: usize = 124;

/// The most pixels of a bitmap on the clipboard: an 8K screen has 33.2
/// million.
const MAX_PIXELS: u64 = 1 << 25;

fn word(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..)?.first_chunk().map(|b| u32::from_le_bytes(*b))
}

fn half(b: &[u8], at: usize) -> Option<u16> {
    b.get(at..)?.first_chunk().map(|b| u16::from_le_bytes(*b))
}

fn short(what: &str) -> Error {
    Error::msg(format!("a bitmap without its {what}"))
}

/// The PNG of a bitmap, as CF_DIB or CF_DIBV5 holds it.
pub fn to_png(dib: &[u8]) -> Result<Vec<u8>> {
    decode(dib)?.png()
}

/// How a row's bytes are its pixels.
enum Rows {
    Palette {
        bits: usize,
        colours: Vec<[u8; 4]>,
    },
    /// Three bytes: blue, green, red.
    Plain,
    /// Two or four bytes, and the masks of red, green, blue and opacity.
    Masks {
        bytes: usize,
        masks: [u32; 4],
    },
}

/// Where the rows start, and how they are read.
fn rows(dib: &[u8], header: usize, bits: usize, used: u32) -> Result<(usize, Rows)> {
    let compression = word(dib, 16).ok_or_else(|| short("header"))?;
    let mut at = header;
    let mut masks = match bits {
        16 => [0x7C00, 0x03E0, 0x001F, 0], // 5 bits each
        _ => [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000],
    };
    match compression {
        BI_RGB => {}
        BI_BITFIELDS | BI_ALPHABITFIELDS => {
            // After a plain header the masks follow it; the longer ones hold
            // them, from the fourth version on that of the opacity too.
            let alpha = compression == BI_ALPHABITFIELDS || header >= 56;
            let n = if alpha { 4 } else { 3 };
            if header == PLAIN_HEADER {
                at += 4 * n;
            } else if header < PLAIN_HEADER + 4 * n {
                return Err(short("color masks"));
            }
            masks[3] = 0;
            for (i, m) in masks.iter_mut().take(n).enumerate() {
                *m = word(dib, PLAIN_HEADER + 4 * i).ok_or_else(|| short("color masks"))?;
            }
            if bits != 16 && bits != 32 {
                return Err(Error::msg(format!("a {bits}-bit bitmap with color masks")));
            }
        }
        c => return Err(Error::msg(format!("a compressed bitmap ({c})"))),
    }
    let rows = match bits {
        1 | 4 | 8 => {
            let most = 1 << bits;
            let n = usize::try_from(used).ok().filter(|n| (1..=most).contains(n)).unwrap_or(most);
            let palette = dib.get(at..at + 4 * n).ok_or_else(|| short("palette"))?;
            at += 4 * n;
            let colours = palette.as_chunks::<4>().0.iter().map(|&[b, g, r, _]| [r, g, b, u8::MAX]).collect();
            Rows::Palette { bits, colours }
        }
        // A palette of these only says which colours a screen of few colours
        // shows best: the rows come after it.
        24 | 16 | 32 => {
            let skip = usize::try_from(used).ok().and_then(|n| n.checked_mul(4)).and_then(|n| n.checked_add(at));
            at = skip.ok_or_else(|| short("palette"))?;
            if bits == 24 { Rows::Plain } else { Rows::Masks { bytes: bits / 8, masks } }
        }
        _ => return Err(Error::msg(format!("a {bits}-bit bitmap"))),
    };
    Ok((at, rows))
}

fn decode(dib: &[u8]) -> Result<Pixels> {
    let header = || short("header");
    let size = word(dib, 0).and_then(|n| usize::try_from(n).ok());
    let size = size.filter(|n| (PLAIN_HEADER..=dib.len()).contains(n)).ok_or_else(header)?;
    let signed = |at| word(dib, at).map(u32::cast_signed).ok_or_else(header);
    let (width, height) = (signed(4)?, signed(8)?);
    let (w, h) = (u32::try_from(width).unwrap_or(0), height.unsigned_abs());
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(too_large(width, height));
    }
    let bits = usize::from(half(dib, 14).ok_or_else(header)?);
    let (at, rows) = rows(dib, size, bits, word(dib, 32).ok_or_else(header)?)?;
    let stride = (w as usize * bits).div_ceil(32) * 4;
    let data = dib.get(at..).filter(|d| d.len() >= stride * h as usize).ok_or_else(|| short("last rows"))?;

    let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h as usize {
        let y = if height < 0 { y } else { h as usize - 1 - y };
        line(&data[y * stride..][..stride], w as usize, &rows, &mut rgba)?;
    }
    // Most programs leave the fourth byte at zero: an opaque image, not an
    // invisible one.
    if matches!(rows, Rows::Masks { masks, .. } if masks[3] != 0) && rgba.iter().skip(3).step_by(4).all(|a| *a == 0) {
        rgba.iter_mut().skip(3).step_by(4).for_each(|a| *a = u8::MAX);
    }
    Ok(Pixels { width: w, height: h, rgba })
}

/// Adds the pixels of a row to out.
fn line(row: &[u8], width: usize, rows: &Rows, out: &mut Vec<u8>) -> Result<()> {
    match rows {
        Rows::Palette { bits, colours } => {
            for x in 0..width {
                let i = row[x * bits / 8] >> (8 - bits - x * bits % 8) & u8::MAX >> (8 - bits);
                let c = colours.get(usize::from(i));
                out.extend(c.ok_or_else(|| Error::msg("a bitmap with a pixel outside its palette"))?);
            }
        }
        Rows::Plain => {
            for &[b, g, r] in row.as_chunks::<3>().0.iter().take(width) {
                out.extend([r, g, b, u8::MAX]);
            }
        }
        Rows::Masks { bytes, masks } => {
            for p in row.chunks_exact(*bytes).take(width) {
                let v = p.iter().rev().fold(0, |v, b| v << 8 | u32::from(*b));
                let [r, g, b, a] = masks.map(|m| channel(v, m));
                out.extend([r, g, b, if masks[3] == 0 { u8::MAX } else { a }]);
            }
        }
    }
    Ok(())
}

/// The bits of mask out of v, scaled to eight.
fn channel(v: u32, mask: u32) -> u8 {
    let bits = mask.count_ones();
    let Some(x) = (v & mask).checked_shr(mask.trailing_zeros()) else { return 0 }; // an empty mask
    (match bits {
        8.. => x >> (bits - 8),
        _ => x * 0xFF / ((1 << bits) - 1),
    }) as u8
}

/// The bitmap of CF_DIBV5 of an image: 32 bits a pixel, from the bottom,
/// with a mask of opacity, in sRGB. Windows makes the older forms from it.
pub fn make(p: &Pixels) -> Vec<u8> {
    let stride = p.width as usize * 4;
    let mut b = Vec::with_capacity(V5_HEADER + p.rgba.len());
    b.resize(V5_HEADER, 0);
    let mut put = |at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
    put(0, V5_HEADER as u32);
    put(4, p.width);
    put(8, p.height);
    put(12, 32 << 16 | 1); // one plane, 32 bits
    put(16, BI_BITFIELDS);
    put(20, p.rgba.len() as u32);
    put(24, 2835); // 72 dots an inch
    put(28, 2835);
    put(40, 0x00FF_0000);
    put(44, 0x0000_FF00);
    put(48, 0x0000_00FF);
    put(52, 0xFF00_0000);
    put(56, LCS_SRGB);
    put(108, LCS_GM_IMAGES);
    for row in p.rgba.rchunks_exact(stride) {
        b.extend(row.as_chunks::<4>().0.iter().flat_map(|&[r, g, b, a]| [b, g, r, a]));
    }
    b
}

/// The PNG of the bitmap that make made of an image of width by height: made
/// from the bitmap, once the pixels are gone.
pub fn made_to_png(dib: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    let pixels = &dib[V5_HEADER..];
    let stride = width as usize * 4;
    let opaque = pixels.iter().skip(3).step_by(4).all(|a| *a == u8::MAX);
    encode_png(width, height, opaque, |y, line| {
        let row = &pixels[(height - 1 - y) as usize * stride..][..stride];
        for (to, &[b, g, r, a]) in line.as_chunks_mut::<4>().0.iter_mut().zip(row.as_chunks::<4>().0) {
            *to = [r, g, b, a];
        }
    })
}
