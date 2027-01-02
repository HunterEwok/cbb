// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files on the command line: cbb send -on DEVICE sends files and
//! folders to a device, cbb paste -o DIR saves those that came here, or else
//! what the clipboard holds, cbb paste -on pastes on another device, and cbb
//! copy -type html sends a text with its formatting to the group. The files
//! are read and written as the user who runs cbb; their bytes go over the
//! control socket.

use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use cbb_core::media::MAX_MEDIA;

use crate::cli::usage;
use crate::control::{self, Header, Message, Moved, Part, Reader};
use crate::copies::size_text;
use crate::error::{Context, Error, Result};
use crate::mediafile::{self, HTML, Sent, collect, send};
use crate::{Global, check, flag, open, request};

/// The most text cbb copy and cbb paste -on take, as Go's maxText.
const MAX_TEXT: usize = 1 << 20;

/// The most text a paste typed key by key takes, as Go's MaxTypeText.
const MAX_TYPE_TEXT: usize = 4 << 10;

/// The file at path as clipboard data of the type `kind`.
fn data_of(path: &str, kind: &str) -> Result<Vec<Sent>> {
    let info = std::fs::metadata(path).context(tr!("cannot read {}", path))?;
    if !info.is_file() {
        return Err(Error::msg(tr!("{} is not a file", path)));
    }
    Ok(vec![(Part { kind: kind.into(), size: info.len() as i64, ..Default::default() }, Some(PathBuf::from(path)))])
}

/// The files and folders at paths, and a word about what is left out.
fn files_of(paths: &[String]) -> Result<Vec<Sent>> {
    let (parts, skipped) = collect(paths)?;
    if skipped > 0 {
        eprintln!("{}", tr!("cbb: left out {} links and special files; only files and folders are sent", skipped));
    }
    Ok(parts)
}

/// cbb copy -type html: sends the formatting in the file at path to the
/// group, with text as its plain text.
pub(crate) fn copy_html(g: &Global, path: &str, text: &str) -> Result<Message> {
    upload(g, Header { op: "copy_media".into(), ..Default::default() }, &data_of(path, HTML)?, text)
}

/// cbb send -on DEVICE FILE...: sends files and folders to a device, which
/// saves them, and waits until it has them.
pub(crate) fn send_to(g: &Global, args: &[String]) -> Result<()> {
    const USE: &str = "cbb send -on DEVICE FILE...";
    let (mut on, mut files) = (String::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("on") => on = it.next().cloned().ok_or_else(|| usage(USE))?,
            Some(_) => return Err(usage(USE)),
            None => files.push(a.clone()),
        }
    }
    if on.is_empty() || files.is_empty() {
        return Err(usage(USE));
    }
    let h = Header { op: "send_media".into(), device: on, ..Default::default() };
    let m = upload(g, h, &files_of(&files)?, "")?;
    println!("{}", tr!("Delivered to {}.", m.header.name));
    Ok(())
}

/// Sends the request h with the parts and text, and returns its answer.
fn upload(g: &Global, mut h: Header, parts: &[Sent], text: &str) -> Result<Message> {
    let total: i64 = parts.iter().map(|(p, _)| p.size).sum();
    if total > MAX_MEDIA {
        return Err(Error::msg(tr!("the files are {}; CBB carries at most 1 GiB", size_text(total))));
    }
    // A file or another program gets only the answer.
    let shows = h.op == "send_media" && std::io::stderr().is_terminal();
    h.moved = shows.then(Moved::default);
    let conn = open(g, &mut h, &[])?;
    let mut w = conn.try_clone().context(tr!("cannot reach the service"))?;
    let mut r = Reader::new(conn);
    if let Err(e) = send(&mut w, h, parts, text) {
        // The service may have refused them midway and said why.
        if let Ok(Some(m)) = r.read() {
            check(m)?;
        }
        return Err(e);
    }
    let answer = answer_of(&mut r, &mut std::io::stderr());
    check(answer?.ok_or_else(|| Error::msg(tr!("the service closed the connection")))?)
}

/// The answer to a request with files. Until it comes, one line on `screen` says how
/// far they are, which is gone with the answer.
fn answer_of<T: Read>(r: &mut Reader<T>, screen: &mut impl Write) -> Result<Option<Message>> {
    const BEGIN: &str = "\r\x1b[K";
    let mut shown = false;
    loop {
        let m = r.read();
        let moved = m.as_ref().ok().and_then(Option::as_ref).and_then(|m| m.header.moved);
        if let Some(moved) = moved {
            let percent = moved.done.saturating_mul(100) / moved.total.max(1);
            let total = size_text(i64::try_from(moved.total).unwrap_or(i64::MAX));
            // A terminal that is gone shows nothing; the files go on.
            drop(write!(screen, "{BEGIN}{}", tr!("Sent {}% of {}", percent, total)).and_then(|()| screen.flush()));
            shown = true;
            continue;
        }
        if shown {
            drop(write!(screen, "{BEGIN}").and_then(|()| screen.flush()));
        }
        return m;
    }
}

/// cbb paste -o DIR: saves the files that other devices sent here in dir, one
/// lot after the other, and with none the images or files of the clipboard.
pub(crate) fn paste_to(g: &Global, dir: &str) -> Result<()> {
    if !Path::new(dir).is_dir() {
        return Err(Error::msg(tr!("{} is not a folder", dir)));
    }
    let named = |op: &str, value: String| Header { op: op.into(), value, ..Default::default() };
    let mut saved = false;
    loop {
        let next = request(g, &Message::new(named("files", String::new()), Vec::new()))?.header;
        if next.value.is_empty() {
            break;
        }
        save_to(g, dir, named("paste_media", next.value.clone()))?;
        request(g, &Message::new(named("files_took", next.value), Vec::new()))?;
        saved = true;
    }
    if saved { Ok(()) } else { save_to(g, dir, named("paste_media", String::new())) }
}

/// Saves in dir what the service answers to h, and prints where it is.
fn save_to(g: &Global, dir: &str, mut h: Header) -> Result<()> {
    let conn = open(g, &mut h, &[])?;
    let mut w = conn.try_clone().context(tr!("cannot reach the service"))?;
    control::write(&mut w, &Message::new(h, Vec::new()))?;
    let mut r = Reader::new(conn);
    check(next(&mut r)?)?;
    for t in mediafile::save(&mut || next(&mut r), Path::new(dir))? {
        println!("{}", t.display());
    }
    Ok(())
}

/// The service's next message on r.
fn next(r: &mut Reader<crate::sys::UnixStream>) -> Result<Message> {
    let m = r.read()?.ok_or_else(|| Error::msg(tr!("the service closed the connection")))?;
    check(m)
}

/// cbb paste -on DEVICE: pastes standard input, or this clipboard when
/// standard input is a terminal, where the focus is on another device; with
/// files, or -copy, images or files instead, as Go's cmdPasteOn.
pub(crate) fn paste_on(g: &Global, args: &[String]) -> Result<()> {
    fn use_text() -> &'static str {
        "cbb paste -on DEVICE [-type] [-enter] [-hidden] < text\n       cbb paste -on DEVICE [-enter] [-image] FILE...\n       cbb paste -on DEVICE [-enter] -copy"
    }
    let (mut on, mut typed, mut enter, mut hidden, mut image, mut current) =
        (String::new(), false, false, false, false, false);
    let mut files = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match flag(a) {
            Some("on") => on = it.next().cloned().ok_or_else(|| usage(use_text()))?,
            Some("type") => typed = true,
            Some("enter") => enter = true,
            Some("hidden") => hidden = true,
            Some("image") => image = true,
            Some("copy") => current = true,
            Some(_) => return Err(usage(use_text())),
            None => {
                files.push(a.clone());
                files.extend(it.by_ref().cloned());
            }
        }
    }
    let media = !files.is_empty() || current || image;
    if on.is_empty() || media && (typed || hidden) || current && !files.is_empty() || image && files.len() != 1 {
        return Err(usage(use_text()));
    }
    let mut h = Header {
        op: "paste_on".into(),
        device: on.clone(),
        method: "paste".into(),
        enter,
        kind: "text".into(),
        ..Default::default()
    };
    if media {
        if files.is_empty() {
            // What was copied on this device.
            h.kind = "media".into();
            request(g, &Message::new(h, Vec::new()))?;
        } else {
            h.op = "send_media".into();
            let parts = if image {
                let ext =
                    Path::new(&files[0]).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                let kind = match ext.as_str() {
                    "png" => "image/png",
                    "jpg" | "jpeg" => "image/jpeg",
                    _ => return Err(Error::msg(tr!("-image takes a .png or .jpg file, not {}", files[0]))),
                };
                data_of(&files[0], kind)?
            } else {
                files_of(&files)?
            };
            upload(g, h, &parts, "")?;
        }
        println!("{}", tr!("Pasted on {}.", on));
        return Ok(());
    }
    if typed {
        h.method = "type".into();
    }
    if hidden {
        h.kind = "secret".into();
    }
    let text = if std::io::stdin().is_terminal() {
        let m = request(g, &Message::new(Header { op: "paste".into(), ..Default::default() }, Vec::new()))?;
        if m.header.kind == "secret" {
            h.kind = "secret".into();
        }
        m.payload
    } else {
        let mut text = Vec::new();
        std::io::stdin().take(MAX_TEXT as u64 + 1).read_to_end(&mut text).context(tr!("cannot read standard input"))?;
        if text.len() > MAX_TEXT {
            return Err(Error::msg(tr!("the text is larger than 1 MiB")));
        }
        text
    };
    if typed && text.len() > MAX_TYPE_TEXT {
        return Err(Error::msg(tr!(
            "the text is longer than {} bytes, too long to type; paste it without -type",
            MAX_TYPE_TEXT
        )));
    }
    request(g, &Message::new(h, text))?;
    println!("{}", tr!("Pasted on {}.", on));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line says how far the files are, and is gone once the answer is there.
    #[test]
    fn one_line_says_how_far_files_are() {
        let moved = |done| Header { moved: Some(Moved { done, total: 3 << 20 }), ..Default::default() };
        let last = || Header { name: "phone".into(), ..Default::default() };
        let shows = |headers: Vec<Header>| {
            let (mut wire, mut screen) = (Vec::new(), Vec::new());
            for h in headers {
                control::write(&mut wire, &control::reply(h, Vec::new())).unwrap();
            }
            let answer = answer_of(&mut Reader::new(wire.as_slice()), &mut screen).unwrap();
            (answer.map(|m| m.header.name), String::from_utf8(screen).unwrap())
        };
        let line = "\r\x1b[KSent 0% of 3 MiB\r\x1b[KSent 66% of 3 MiB\r\x1b[K";
        assert_eq!(shows(vec![moved(0), moved(2 << 20), last()]), (Some("phone".into()), line.into()));
        assert_eq!(shows(vec![moved(0)]), (None, "\r\x1b[KSent 0% of 3 MiB\r\x1b[K".into()), "the service went");
        assert_eq!(shows(vec![last()]), (Some("phone".into()), String::new()));
    }
}
