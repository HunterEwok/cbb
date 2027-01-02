// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The forms of a Windows clipboard, and the images that the clipboard of a
//! Mac takes too, by the examples in testdata/agent.

use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use super::{examples, flag, picture, raw, seen, text};
use crate::agent::images::{Pixels, check, decode, first_frame};
use crate::agent::windows::{cf_html, dib, drop, keys, text as wide};

fn bytes(v: &Value) -> Vec<u8> {
    STANDARD.decode(text(v)).unwrap()
}

/// A block of the examples, each of its pieces so many times over; null is
/// one of no bytes.
fn block(v: &Value) -> Vec<u8> {
    let pieces = v.as_array().into_iter().flatten();
    pieces.flat_map(|p| bytes(&p["data"]).repeat(p["times"].as_u64().unwrap() as usize)).collect()
}

/// A picture of the examples is the one got, whose colors may be a little
/// different where near is set: decoders of a JPEG round each their way.
fn shows(got: (u32, u32, Vec<u8>), want: &Value, near: bool, name: &str) {
    assert_eq!(json!([got.0, got.1]), json!([want["width"], want["height"]]), "{name}");
    let want = seen(bytes(&want["rgba"]));
    assert_eq!(got.2.len(), want.len(), "{name}");
    let most = if near { 40 } else { 0 };
    for (at, (g, w)) in got.2.iter().zip(want).enumerate() {
        assert!(g.abs_diff(w) <= most, "{name}: byte {at} is {g}, not {w}");
    }
}

fn parts(p: Pixels) -> (u32, u32, Vec<u8>) {
    (p.width, p.height, seen(p.rgba))
}

#[test]
fn reads_formatted_text() {
    for c in examples("windows.json", "html_read") {
        let data = raw(&c["block"]);
        let want = (!c["want"].is_null()).then(|| raw(&c["want"]));
        assert_eq!(cf_html::parse(&data).map(<[u8]>::to_vec), want, "{}", c["name"]);
    }
}

#[test]
fn writes_formatted_text() {
    for c in examples("windows.json", "html_write") {
        let made = cf_html::make(text(&c["text"]));
        let said = String::from_utf8_lossy(&made);
        assert_eq!(said.trim_end_matches('\0').as_bytes(), raw(&c["want"]), "{said}");
        // Another program finds the text by the offsets, which count bytes.
        let at = |name: &str| -> usize {
            let rest = &said[said.find(name).unwrap() + name.len()..];
            rest[..rest.find('\r').unwrap()].parse().unwrap()
        };
        let fragment = &made[at("StartFragment:")..at("EndFragment:")];
        // A text with the comments of a fragment names its own.
        let (start, end) = ("<!--StartFragment-->", "<!--EndFragment-->");
        let whole = text(&c["text"]);
        let want = match (whole.find(start), whole.rfind(end)) {
            (Some(from), Some(to)) => &whole[from + start.len()..to],
            _ => whole,
        };
        assert_eq!(fragment, want.as_bytes());
        assert_eq!(cf_html::parse(&made).unwrap(), &made[at("StartHTML:")..at("EndHTML:")]);
    }
}

#[test]
fn reads_and_writes_text() {
    for c in examples("windows.json", "text_read") {
        let got = wide::parse(&bytes(&c["data"]));
        assert_eq!(String::from_utf8_lossy(&got), text(&c["want"]), "{}", c["data"]);
    }
    for c in examples("windows.json", "text_write") {
        assert_eq!(wide::make(&raw(&c["text"])), raw(&c["want"]), "{}", c["text"]);
    }
}

#[test]
fn reads_and_writes_the_paths_of_files() {
    let ansi = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    for c in examples("windows.json", "files_read") {
        let got = drop::parse(&bytes(&c["data"]), ansi);
        assert_eq!(json!(got.ok()), c["want"], "{}", c["name"]);
    }
    for c in examples("windows.json", "files_write") {
        let paths: Vec<Vec<u16>> =
            c["paths"].as_array().unwrap().iter().map(|p| text(p).encode_utf16().collect()).collect();
        let made = drop::make(paths.iter().map(Vec::as_slice));
        assert_eq!(made, bytes(&c["want"]), "{}", c["paths"]);
        assert_eq!(json!(drop::parse(&made, ansi).unwrap()), c["paths"]);
    }
}

#[test]
fn reads_bitmaps() {
    for c in examples("windows.json", "bitmap_read") {
        let name = text(&c["name"]);
        let got = dib::to_png(&block(&c["bitmap"]));
        if c["want"].is_null() && c["solid"].is_null() {
            assert!(got.is_err(), "{name}: read");
            continue;
        }
        let got = picture(&got.unwrap_or_else(|e| panic!("{name}: {}", e.for_log())));
        if c["solid"].is_null() {
            shows(got, &c["want"], false, name);
            continue;
        }
        assert_eq!(json!([got.0, got.1]), json!([c["solid"]["width"], c["solid"]["height"]]), "{name}");
        let color = bytes(&c["solid"]["rgba"]);
        assert!(got.2.chunks(4).all(|p| p == color), "{name}");
    }
}

/// A header too short for the masks that it says it has is refused, however
/// many bytes come after it.
#[test]
fn refuses_a_bitmap_whose_masks_do_not_fit() {
    for (masks, count) in [(3u32, 3), (6, 4)] {
        for size in 41u32..56 {
            for more in [0, 4, 16] {
                let mut b = vec![0; size as usize + more];
                b[..4].copy_from_slice(&size.to_le_bytes());
                b[4] = 1;
                b[8] = 1;
                b[14] = 32;
                b[16..20].copy_from_slice(&masks.to_le_bytes());
                // Whatever it answers, it reads nothing past the end.
                let got = dib::to_png(&b);
                assert!(got.is_err() || size >= 40 + 4 * count, "{masks}, {size} and {more} bytes: read");
            }
        }
    }
}

/// An image goes to the clipboard as a bitmap that every program reads: with
/// the header of version 5, which says where the opacity is.
#[test]
fn writes_images_as_bitmaps() {
    for c in examples("windows.json", "bitmap_write") {
        let (name, kind, data) = (text(&c["name"]), text(&c["type"]), bytes(&c["data"]));
        let got = decode(kind, &data);
        if c["want"].is_null() {
            assert!(got.is_err(), "{name}: read");
            continue;
        }
        let got = got.unwrap_or_else(|e| panic!("{name}: {}", e.for_log()));
        check(kind, &data).unwrap_or_else(|e| panic!("{name}: {}", e.for_log()));
        let (width, height) = (got.width, got.height);
        let made = dib::make(&got);
        let word = |at: usize| u32::from_le_bytes(made[at..at + 4].try_into().unwrap());
        assert_eq!((word(0), word(4), word(8)), (124, width, height), "{name}");
        assert_eq!((word(12), word(16)), (32 << 16 | 1, 3), "{name}: one plane, 32 bits, with masks");
        assert_eq!([word(40), word(44), word(48), word(52)], [0xff_0000, 0xff00, 0xff, 0xff00_0000], "{name}");
        assert_eq!(word(56), 0x7352_4742, "{name}: sRGB");
        assert_eq!(made.len(), 124 + (width * height * 4) as usize, "{name}");
        shows(picture(&dib::to_png(&made).unwrap()), &c["want"], flag(&c["near"]), name);
        shows(picture(&dib::made_to_png(&made, width, height).unwrap()), &c["want"], flag(&c["near"]), name);
        shows(picture(&got.png().unwrap()), &c["want"], flag(&c["near"]), name);
        let opaque = bytes(&c["want"]["rgba"]).chunks(4).all(|p| p[3] == 255);
        assert_eq!(got.opaque(), opaque, "{name}");
        if kind == "image/gif" {
            shows(parts(first_frame(&data).unwrap()), &c["want"], false, name);
        }
        shows(parts(got), &c["want"], flag(&c["near"]), name);
    }
}

/// The JPEGs in testdata/agent/jpeg show one color, in every layout that a
/// JPEG keeps its colors in.
#[test]
fn reads_jpegs_of_every_layout() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/agent/jpeg");
    let mut read = 0;
    for f in std::fs::read_dir(dir).unwrap() {
        let path = f.unwrap().path();
        let p = decode("image/jpeg", &std::fs::read(&path).unwrap()).unwrap();
        assert_eq!((p.width, p.height), (1024, 768), "{}", path.display());
        let gray = path.file_name().unwrap().to_str().unwrap().starts_with("gray");
        let want = if gray { [127, 127, 127, 255] } else { [51, 103, 153, 255] };
        for px in p.rgba.chunks(4) {
            assert!(px.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= 3), "{}: {px:?}, not {want:?}", path.display());
        }
        read += 1;
    }
    assert_eq!(read, 6);
}

/// What a JPEG's markers say is not believed: a broken one is refused by its
/// header, and nothing reads past its end.
#[test]
fn refuses_jpegs_with_broken_headers() {
    let frame = |marker: u8, more: &[u8]| [&[0xff, 0xd8, 0xff, marker], more].concat();
    for (name, data) in [
        ("only its first marker", vec![0xff, 0xd8]),
        ("the end at once", vec![0xff, 0xd8, 0xff, 0xd9]),
        ("no first marker", vec![0xff, 0xd9]),
        ("a byte that is no marker", vec![0xff, 0xd8, 0, 0xc0]),
        ("a part without its length", frame(0xe0, &[0])),
        ("a part that ends before it begins", frame(0xe0, &[0, 1])),
        ("a part past the end", frame(0xe0, &[0, 9, 0])),
        ("a frame too short", frame(0xc0, &[0, 5, 8, 0, 1])),
        ("a frame past the end", frame(0xc2, &[0, 40])),
        ("no components", frame(0xc0, &[0, 8, 8, 0, 1, 0, 1, 0])),
        ("components cut off", frame(0xc0, &[0, 11, 8, 0, 1, 0, 1, 3, 1, 0x11, 0])),
        ("the picture before its frame", frame(0xda, &[0, 2])),
    ] {
        assert!(decode("image/jpeg", &data).is_err(), "{name}: read");
        assert!(check("image/jpeg", &data).is_err(), "{name}: passed the check");
    }
}

#[test]
fn presses_the_keys() {
    let events = |keys: Vec<keys::Key>| json!(keys.iter().map(keys::Key::event).collect::<Vec<_>>());
    let paste = examples("windows_keys.json", "paste");
    assert_eq!(events(keys::paste()), json!(paste));
    assert_eq!(events(keys::enter()), json!(examples("windows_keys.json", "enter")));
    for c in examples("windows_keys.json", "typed") {
        assert_eq!(events(keys::typing(text(&c["text"]))), c["keys"], "{}", c["text"]);
    }
}

/// A small file can hold very many pixels: what does not fit is refused by
/// its header.
#[test]
fn counts_the_pixels_first() {
    for c in examples("windows.json", "image_size") {
        let (name, kind, data) = (text(&c["name"]), text(&c["type"]), block(&c["data"]));
        assert_eq!(check(kind, &data).is_ok(), flag(&c["fits"]), "{name}");
        assert_eq!(decode(kind, &data).is_ok(), flag(&c["fits"]), "{name}");
    }
}

/// The memory that the images take, as the system counts it.
#[cfg(target_os = "linux")]
mod memory {
    use super::*;
    use crate::agent::tests::alone;

    /// What an image may take, and the memory of the reading itself.
    const MOST: u64 = (384 + 48) << 20;

    /// How much more memory the process took at once in f than before it.
    fn peak<T>(f: impl FnOnce() -> T) -> (T, u64) {
        let status = |name: &str| -> u64 {
            let all = std::fs::read_to_string("/proc/self/status").unwrap();
            let line = all.lines().find(|l| l.starts_with(name)).unwrap();
            line.split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() << 10
        };
        std::fs::write("/proc/self/clear_refs", "5").unwrap(); // the peak begins anew
        let before = status("VmRSS:");
        let got = f();
        (got, status("VmHWM:").saturating_sub(before))
    }

    /// Reads the image and makes the bitmap of it, or refuses it before it
    /// takes the memory.
    fn holds(kind: &str, data: &[u8], name: &str) -> bool {
        let (read, took) = peak(|| match decode(kind, data) {
            Ok(p) => {
                dib::make(&p);
                true
            }
            Err(_) => false,
        });
        let most = if read { MOST } else { 16 << 20 };
        assert!(took <= most, "{name}: took {} MiB, read: {read}", took >> 20);
        read
    }

    fn png(width: u32, height: u32, color: png::ColorType, depth: png::BitDepth, see_through: bool) -> Vec<u8> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, width, height);
        e.set_color(color);
        e.set_depth(depth);
        e.set_compression(png::Compression::Fast);
        if color == png::ColorType::Indexed {
            e.set_palette(vec![1, 2, 3]);
        }
        if see_through {
            e.set_trns(vec![
                0;
                if color == png::ColorType::Rgb {
                    6
                } else if color == png::ColorType::Indexed {
                    1
                } else {
                    2
                }
            ]);
        }
        let bits = color.samples() * depth as usize;
        let row = vec![0; (width as usize * bits).div_ceil(8)];
        let mut w = e.write_header().unwrap();
        let mut rows = w.stream_writer().unwrap();
        for _ in 0..height {
            std::io::Write::write_all(&mut rows, &row).unwrap();
        }
        rows.finish().unwrap();
        std::mem::drop(w);
        out
    }

    /// Every kind of PNG, at a size that the plainest may have.
    #[test]
    fn an_image_takes_no_more_than_it_may() {
        if !alone("agent::tests::forms::memory::an_image_takes_no_more_than_it_may", &[]) {
            return;
        }
        use png::{BitDepth::*, ColorType::*};
        for (color, depth, see_through) in [
            (Grayscale, One, false),
            (Grayscale, Eight, true),
            (GrayscaleAlpha, Sixteen, false),
            (Indexed, Eight, true),
            (Rgb, Eight, false),
            (Rgb, Sixteen, true),
            (Rgba, Eight, false),
            (Rgba, Sixteen, false),
        ] {
            let name = format!("{color:?} of {depth:?}, see-through: {see_through}");
            holds("image/png", &png(8192, 6100, color, depth, see_through), &name);
        }
        for c in examples("windows.json", "image_size") {
            let read = holds(text(&c["type"]), &block(&c["data"]), text(&c["name"]));
            assert_eq!(read, flag(&c["fits"]), "{}", c["name"]);
        }
    }

    /// A progressive JPEG keeps all of its picture at once in twice the
    /// memory, so it is refused at a size that another one may have.
    #[test]
    fn a_progressive_jpeg_is_counted_as_it_is_read() {
        if !alone("agent::tests::forms::memory::a_progressive_jpeg_is_counted_as_it_is_read", &[]) {
            return;
        }
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/agent/jpeg");
        for (file, marker) in [("ycbcr420-progressive.jpg", 0xc2), ("cmyk-progressive.jpg", 0xc2)] {
            let mut data = std::fs::read(dir.join(file)).unwrap();
            let at = data.windows(2).position(|w| w == [0xff, marker]).unwrap();
            data[at + 5..at + 9].copy_from_slice(&[0x1a, 0x90, 0x1a, 0x90]); // 6,800 by 6,800
            assert!(!holds("image/jpeg", &data, file), "{file}: read");
            assert!(check("image/jpeg", &data).is_err(), "{file}: passed the check");
        }
    }
}
