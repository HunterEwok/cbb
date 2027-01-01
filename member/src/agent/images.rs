// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The images of the clipboard as pixels, for the forms in which the systems
//! keep an image besides the file the group carries. A small file can hold
//! far more pixels than bytes, so the pixels are counted before anything
//! decodes them.

use std::io::Cursor;
use std::num::NonZeroU64;

use crate::error::{Context, Error, Result};

/// The most memory that an image takes: its pixels decoded, and the bitmap
/// made of them beside. It holds a photo of 48 megapixels.
const MAX_MEMORY: u64 = 384 << 20;

/// An image's pixels, eight bits each of red, green, blue and opacity, the
/// rows from the top.
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// What a header says of an image.
struct Size {
    width: u32,
    height: u32,
    /// The bytes that decoding a pixel takes beyond the pixel itself.
    more: u64,
}

impl Size {
    fn check(&self) -> Result<()> {
        // The pixels beside what decoding takes, then beside the bitmap.
        let each = 4 + self.more.max(4);
        let all = (u64::from(self.width) * u64::from(self.height)).checked_mul(each);
        if self.width == 0 || self.height == 0 {
            return Err(Error::msg(cbb_core::en!("the image is empty")));
        }
        if all.is_none_or(|n| n > MAX_MEMORY) {
            return Err(too_large(self.width, self.height));
        }
        Ok(())
    }
}

pub fn too_large(width: impl std::fmt::Display, height: impl std::fmt::Display) -> Error {
    Error::msg(cbb_core::en!("the image is too large ({}×{})", width, height))
}

/// Checks by the header of an image of the type kind that it is one that
/// decodes within MAX_MEMORY, for a decoder of the system.
#[cfg(any(target_os = "macos", test))]
pub fn check(kind: &str, data: &[u8]) -> Result<()> {
    use super::media::{GIF, JPEG, PNG};
    match kind {
        PNG => png_reader(data).map(drop),
        JPEG => jpeg_decoder(data).map(drop),
        GIF => gif_decoder(data).map(drop),
        _ => Err(unknown(kind)),
    }
}

/// Decodes an image of the type kind, of a GIF the first frame.
#[cfg(any(windows, test, feature = "fuzzing"))]
pub fn decode(kind: &str, data: &[u8]) -> Result<Pixels> {
    use super::media::{GIF, JPEG, PNG};
    match kind {
        PNG => decode_png(data),
        JPEG => decode_jpeg(data),
        GIF => first_frame(data),
        _ => Err(unknown(kind)),
    }
}

fn unknown(kind: &str) -> Error {
    Error::msg(cbb_core::en!("the clipboard takes no image of the type {}", kind))
}

fn png_reader(data: &[u8]) -> Result<png::Reader<Cursor<&[u8]>>> {
    let mut d = png::Decoder::new(Cursor::new(data));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let r = d.read_info().context(cbb_core::en!("the PNG image is damaged"))?;
    Size { width: r.info().width, height: r.info().height, more: 0 }.check()?;
    Ok(r)
}

#[cfg(any(windows, test, feature = "fuzzing"))]
fn decode_png(data: &[u8]) -> Result<Pixels> {
    let mut r = png_reader(data)?;
    let (width, height) = (r.info().width, r.info().height);
    let size = r.output_buffer_size().ok_or_else(|| too_large(width, height))?;
    let mut buf = vec![0; size];
    r.next_frame(&mut buf).context(cbb_core::en!("the PNG image is damaged"))?;
    let rgba = match r.output_color_type().0 {
        png::ColorType::Rgba => buf,
        _ => buf.as_chunks::<2>().0.iter().flat_map(|&[grey, a]| [grey, grey, grey, a]).collect(),
    };
    whole(Pixels { width, height, rgba }).ok_or_else(|| Error::msg(cbb_core::en!("the PNG image is damaged")))
}

fn bad_jpeg(why: impl std::fmt::Debug) -> Error {
    Error::msg(cbb_core::en!("the JPEG image is damaged: {}", format!("{why:?}")))
}

type Jpeg<'a> = zune_jpeg::JpegDecoder<Cursor<&'a [u8]>>;

fn jpeg_decoder(data: &[u8]) -> Result<(Jpeg<'_>, u32, u32)> {
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    let o = DecoderOptions::default()
        .set_max_width(usize::from(u16::MAX))
        .set_max_height(usize::from(u16::MAX))
        .jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(Cursor::new(data), o);
    d.decode_headers().map_err(bad_jpeg)?;
    let i = d.info().ok_or_else(|| bad_jpeg("no header"))?;
    let (width, height) = (u32::from(i.width), u32::from(i.height));
    // A progressive one keeps two bytes for each pixel of each component
    // until its last pass.
    let more = if i.sof.is_progressive() { 2 * u64::from(i.components) } else { 0 };
    Size { width, height, more }.check()?;
    Ok((d, width, height))
}

#[cfg(any(windows, test, feature = "fuzzing"))]
fn decode_jpeg(data: &[u8]) -> Result<Pixels> {
    let (mut d, width, height) = jpeg_decoder(data)?;
    let rgba = d.decode().map_err(bad_jpeg)?;
    whole(Pixels { width, height, rgba }).ok_or_else(|| bad_jpeg("too few pixels"))
}

fn gif_decoder(data: &[u8]) -> Result<gif::Decoder<&[u8]>> {
    let mut o = gif::DecodeOptions::new();
    o.set_color_output(gif::ColorOutput::RGBA);
    if let Some(most) = NonZeroU64::new(MAX_MEMORY / 2) {
        o.set_memory_limit(gif::MemoryLimit::Bytes(most));
    }
    // A frame that reaches out of the image is no larger than it here.
    o.check_frame_consistency(true);
    let d = o.read_info(data).context(cbb_core::en!("the GIF image is damaged"))?;
    Size { width: d.width().into(), height: d.height().into(), more: 0 }.check()?;
    Ok(d)
}

/// The first frame of a GIF.
pub fn first_frame(data: &[u8]) -> Result<Pixels> {
    let damaged = || cbb_core::en!("the GIF image is damaged");
    let mut d = gif_decoder(data)?;
    let f = d.read_next_frame().context(damaged())?.ok_or_else(|| Error::msg(damaged()))?;
    let all = Pixels { width: f.width.into(), height: f.height.into(), rgba: f.buffer.to_vec() };
    whole(all).ok_or_else(|| Error::msg(damaged()))
}

/// The pixels, if there are as many as the size says.
fn whole(p: Pixels) -> Option<Pixels> {
    (p.rgba.len() == p.width as usize * p.height as usize * 4 && !p.rgba.is_empty()).then_some(p)
}

/// The image of width by height as a PNG: row writes the row of its number,
/// counted from the top, as in Pixels. An opaque one has no opacity in the
/// PNG.
pub fn encode_png(width: u32, height: u32, opaque: bool, mut row: impl FnMut(u32, &mut [u8])) -> Result<Vec<u8>> {
    let failed = || cbb_core::en!("cannot make a PNG of the image");
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, width, height);
    e.set_color(if opaque { png::ColorType::Rgb } else { png::ColorType::Rgba });
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().context(failed())?;
    let mut s = w.stream_writer().context(failed())?;
    let mut line = vec![0; width as usize * 4];
    for y in 0..height {
        row(y, &mut line);
        let n = if opaque { without_opacity(&mut line) } else { line.len() };
        std::io::Write::write_all(&mut s, &line[..n]).context(failed())?;
    }
    s.finish().context(failed())?;
    w.finish().context(failed())?;
    Ok(out)
}

/// Moves the colours of a row together; their length.
fn without_opacity(line: &mut [u8]) -> usize {
    let pixels = line.len() / 4;
    for x in 0..pixels {
        line.copy_within(4 * x..4 * x + 3, 3 * x);
    }
    3 * pixels
}

impl Pixels {
    /// Whether nothing shows through the image.
    pub fn opaque(&self) -> bool {
        self.rgba.iter().skip(3).step_by(4).all(|a| *a == u8::MAX)
    }

    pub fn png(&self) -> Result<Vec<u8>> {
        let stride = self.width as usize * 4;
        encode_png(self.width, self.height, self.opaque(), |y, line| {
            line.copy_from_slice(&self.rgba[y as usize * stride..][..stride]);
        })
    }
}
