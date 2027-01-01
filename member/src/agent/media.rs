// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images, files and formatted text (docs/design.md, "Images and files"). A
//! copied one goes to the service on a connection of its own, as cbb send
//! does it, so that its bytes do not hold up the watch; a written one comes
//! the same way, as cbb paste -o asks for it, once the service has it whole.
//! Received files are saved in a folder of their own, which the clipboard
//! then points at.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cbb_core::media::MAX_MEDIA;

use super::Log;
use super::client::Client;
use super::connector::{Board, Item, MAX_ALT_TEXT, MAX_HTML, MAX_IMAGE};
use super::stop::Stop;
use crate::control::{Header, Message, Part};
use crate::error::{Context, Error, Result};
use crate::mediafile::{self, CHUNK, HTML};

pub const PNG: &str = "image/png";
pub const JPEG: &str = "image/jpeg";
pub const GIF: &str = "image/gif";

/// How long the folder of received files stays after a newer copy replaced
/// it, for a paste that is still reading it.
const KEEP_COPIES: Duration = Duration::from_secs(600);

/// The most pixels of a GIF's frame that image_forms turns into a PNG: 8K
/// by 4K.
const MAX_FRAME: u64 = 7680 * 4320;

/// Clipboard data of an image type: PNG, JPEG or GIF.
#[derive(Clone, PartialEq, Eq)]
pub struct Image {
    pub kind: String,
    pub data: Arc<Vec<u8>>,
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} of {} bytes", self.kind, self.data.len())
    }
}

/// The forms a board offers img in, by type, the best first: a GIF also as
/// a PNG of its first frame, for the programs that take no GIF, unless its
/// frame is larger than MAX_FRAME.
pub(crate) fn image_forms(img: &Image) -> Vec<(String, Arc<Vec<u8>>)> {
    let mut forms = vec![(img.kind.clone(), Arc::clone(&img.data))];
    if img.kind == GIF
        && let Some(png) = first_frame(&img.data)
    {
        forms.push((PNG.into(), Arc::new(png)));
    }
    forms
}

/// The first frame of a GIF as a PNG; None for one that is not understood
/// or too large.
fn first_frame(data: &[u8]) -> Option<Vec<u8>> {
    let mut o = gif::DecodeOptions::new();
    o.set_color_output(gif::ColorOutput::RGBA);
    let mut d = o.read_info(data).ok()?;
    if u64::from(d.width()) * u64::from(d.height()) > MAX_FRAME {
        return None;
    }
    let frame = d.read_next_frame().ok()??;
    let (w, h) = (u32::from(frame.width), u32::from(frame.height));
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().ok()?;
    w.write_image_data(&frame.buffer).ok()?;
    w.finish().ok()?;
    Some(out)
}

/// Reports a copied image, files or formatted text to the service, until
/// stop.
pub fn send(socket: &Path, it: &Item, seen: u64, stop: &Stop, log: &Log) -> Result<()> {
    let first = Header { op: "copied_media".into(), seq: seen, ..Default::default() };
    let data = |kind: &str, data: &[u8]| Part { kind: kind.into(), size: data.len() as i64, ..Default::default() };
    let what = if let Some(img) = &it.image {
        let text: &[u8] = if it.text.len() <= MAX_ALT_TEXT { &it.text } else { &[] };
        What::Data(data(&img.kind, &img.data), &img.data, text)
    } else if it.formatted() {
        What::Data(data(HTML, &it.html), &it.html, &it.text)
    } else {
        let (parts, skipped) = mediafile::collect(&it.files)?;
        if skipped > 0 {
            log(&cbb_core::said!(
                "cbb: left out {} links and special files of a copy; only files and folders are synced",
                skipped
            ));
        }
        let size: i64 = parts.iter().map(|(p, _)| p.size).sum();
        if size > MAX_MEDIA {
            return Err(Error::msg(cbb_core::en!("the copy is {} bytes; the group carries at most 1 GiB", size)));
        }
        What::Files(parts)
    };
    let (mut c, _closes) = Client::dial(socket, stop)?;
    let sent = match what {
        What::Data(part, data, text) => send_data(&mut c, first, part, data, text),
        What::Files(parts) => mediafile::send(&mut c.writer()?, first, &parts, ""),
    };
    // The service may have refused the copy midway and said why.
    c.receive()?;
    sent
}

enum What<'a> {
    /// A part with its bytes, and the copy's plain text.
    Data(Part, &'a [u8], &'a [u8]),
    Files(Vec<mediafile::Sent>),
}

/// Sends clipboard data from memory, as mediafile::send sends files.
fn send_data(c: &mut Client, first: Header, part: Part, data: &[u8], text: &[u8]) -> Result<()> {
    let op = |op: &str| Header { op: op.into(), ..Default::default() };
    c.send(&Message::new(first, text.to_vec()))?;
    c.send(&Message::new(Header { part: Some(part), ..op("part") }, Vec::new()))?;
    for piece in data.chunks(CHUNK) {
        c.send(&Message::new(op("data"), piece.to_vec()))?;
    }
    c.send(&Message::new(Header { done: true, ..op("part") }, Vec::new()))
}

/// A copy fetched from the service: an image, formatted text or the paths
/// of saved files, and its plain-text alternative.
#[derive(Default, Debug)]
pub struct Media {
    image: Option<Image>,
    html: Option<Vec<u8>>,
    files: Option<Vec<PathBuf>>,
    text: Vec<u8>,
}

impl Media {
    /// Writes the copy into b, in the first form b takes.
    pub fn write(self, b: &dyn Board) -> Result<()> {
        let takes = b.takes();
        let it = match self {
            Media { image: Some(image), text, .. } if takes.images => {
                Item { text, image: Some(image), ..Default::default() }
            }
            Media { html: Some(html), text, .. } if takes.html => Item { text, html, ..Default::default() },
            Media { files: Some(files), .. } if takes.files => Item { files, ..Default::default() },
            _ => return Err(Error::msg(cbb_core::en!("this clipboard does not take the copy"))),
        };
        b.write(&it)
    }
}

/// Asks the service for the clipboard's copy, or with id for the group's
/// copy of a remote paste: of an image, the GIF if it has one, else the PNG,
/// else the JPEG, and its formatted text, if any; files are saved in a new
/// folder of copies, if any.
pub fn fetch(socket: &Path, copies: Option<&Copies>, id: &str, stop: &Stop) -> Result<Media> {
    let (mut c, _closes) = Client::dial(socket, stop)?;
    let h = Header { op: "paste_media".into(), value: id.into(), ..Default::default() };
    let text = c.request(&Message::new(h, Vec::new()))?.payload;
    let mut first = Some(c.receive()?);
    let files = first.as_ref().and_then(|m| m.header.part.as_ref()).is_some_and(|p| p.dir || !p.path.is_empty());
    let mut next = || match first.take() {
        Some(m) => Ok(m),
        None => Ok(c.receive()?),
    };
    if files {
        let Some(copies) = copies else {
            return Err(Error::msg(cbb_core::en!("this clipboard takes no files")));
        };
        let dir = copies.fresh()?;
        let files = mediafile::save(&mut next, &dir).inspect_err(|_| copies.forget(&dir))?;
        return Ok(Media { files: Some(files), text, ..Default::default() });
    }
    let mut parts = receive_data(&mut next)?;
    let mut take = |kind: &str| {
        let i = parts.iter().position(|(k, _)| k == kind)?;
        Some(parts.swap_remove(i).1)
    };
    let image =
        [GIF, PNG, JPEG].iter().find_map(|k| take(k).map(|data| Image { kind: (*k).into(), data: Arc::new(data) }));
    let html = take(HTML);
    if image.is_none() && html.is_none() {
        return Err(Error::msg(cbb_core::en!("the copy holds no image or formatted text")));
    }
    Ok(Media { image, html, files: None, text })
}

/// Collects the parts of clipboard data that follow paste_media's first
/// answer, by type.
fn receive_data(next: &mut dyn FnMut() -> Result<Message>) -> Result<Vec<(String, Vec<u8>)>> {
    let mut parts: Vec<(Part, Vec<u8>)> = Vec::new();
    let mut size = 0usize;
    loop {
        let m = next()?;
        if m.header.done {
            return Ok(parts.into_iter().map(|(p, data)| (p.kind, data)).collect());
        }
        if let Some(p) = m.header.part {
            let bytes = usize::try_from(p.size).unwrap_or(usize::MAX);
            size = size.saturating_add(bytes);
            if size > MAX_IMAGE {
                return Err(Error::msg(cbb_core::en!("the copy is larger than {} bytes", MAX_IMAGE)));
            }
            if p.kind == HTML && bytes > MAX_HTML {
                return Err(Error::msg(cbb_core::en!("the formatted text is larger than {} bytes", MAX_HTML)));
            }
            parts.push((p, Vec::new()));
            continue;
        }
        let Some((p, data)) = parts.last_mut() else {
            return Err(Error::msg("the service sent bytes before a part"));
        };
        if (data.len() + m.payload.len()) as u64 > p.size.unsigned_abs() {
            return Err(Error::msg("the service sent more bytes than a part has"));
        }
        data.extend_from_slice(&m.payload);
    }
}

/// The folders of received files: one for each copy, readable only by the
/// user, the older ones removed KEEP_COPIES after a newer one came, and all
/// of them when the agent starts.
pub struct Copies {
    root: PathBuf,
    current: Mutex<Option<PathBuf>>,
}

impl Copies {
    /// The folders under root, emptied.
    pub fn new(root: &Path, log: &Log) -> Arc<Copies> {
        for e in std::fs::read_dir(root).into_iter().flatten().flatten() {
            let dir = e.file_type().is_ok_and(|t| t.is_dir());
            let gone = if dir { std::fs::remove_dir_all(e.path()) } else { std::fs::remove_file(e.path()) };
            if let Err(err) = gone {
                log(&cbb_core::said!("cbb: removing old received files: {}", err));
            }
        }
        Arc::new(Copies { root: root.to_path_buf(), current: Mutex::new(None) })
    }

    /// Makes the folder for a new copy.
    fn fresh(&self) -> Result<PathBuf> {
        private_dir(&self.root).context(cbb_core::en!("cannot make {}", self.root.display()))?;
        let dir = temp_dir(&self.root, "copy-")?;
        let old = self.current.lock().unwrap_or_else(|e| e.into_inner()).replace(dir.clone());
        if let Some(old) = old {
            std::thread::spawn(move || {
                std::thread::sleep(KEEP_COPIES);
                let _ = std::fs::remove_dir_all(old);
            });
        }
        Ok(dir)
    }

    /// Removes the folder of a copy that did not arrive.
    fn forget(&self, dir: &Path) {
        let mut cur = self.current.lock().unwrap_or_else(|e| e.into_inner());
        if cur.as_deref() == Some(dir) {
            *cur = None;
        }
        drop(cur);
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn private_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)
}

/// Makes a folder in dir that only the user reads, its name prefix and a
/// random end.
pub fn temp_dir(dir: &Path, prefix: &str) -> Result<PathBuf> {
    use std::os::unix::fs::DirBuilderExt;
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).context("cannot get random bytes")?;
    let at = dir.join(format!("{prefix}{:016x}", u64::from_ne_bytes(b)));
    std::fs::DirBuilder::new().mode(0o700).create(&at).context(cbb_core::en!("cannot make {}", at.display()))?;
    Ok(at)
}
