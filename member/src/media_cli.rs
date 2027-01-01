// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files on the command line: cbb send -on DEVICE sends files and
//! folders to a device, cbb paste -o DIR saves those that came here, or else
//! what the clipboard holds, cbb paste -on pastes on another device, and cbb
//! copy -type html sends a text with its formatting to the group. The files
//! are read and written as the user who runs cbb; their bytes go over the
//! control socket.

use std::fs::File;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

use cbb_core::media::{MAX_MEDIA, MAX_PARTS, MAX_PATH, MAX_PATHS, check_path, clean_name, save_path};

use crate::cli::usage;
use crate::control::{self, Header, Message, Moved, Part, Reader};
use crate::copies::size_text;
use crate::error::{Context, Error, Result};
use crate::{Global, check, flag, open, request};

/// The most text cbb copy and cbb paste -on take, as Go's maxText.
const MAX_TEXT: usize = 1 << 20;

/// The most text a paste typed key by key takes, as Go's MaxTypeText.
const MAX_TYPE_TEXT: usize = 4 << 10;

/// The type of a text's formatting.
const HTML: &str = "text/html";

/// How many bytes of a file go in one data message.
const CHUNK: usize = 1 << 20;

/// A part to send, with the file it comes from; None for a folder.
type Sent = (Part, Option<PathBuf>);

/// A file's name as a manifest holds it, as Go's clip.CleanName: the bytes
/// that are no UTF-8 become "_".
fn os_name(name: &std::ffi::OsStr) -> String {
    #[cfg(unix)]
    let text = {
        use std::os::unix::ffi::OsStrExt;
        let mut s = String::new();
        for chunk in name.as_bytes().utf8_chunks() {
            s.push_str(chunk.valid());
            if !chunk.invalid().is_empty() {
                s.push('_');
            }
        }
        s
    };
    #[cfg(not(unix))]
    let text = name.to_string_lossy().into_owned();
    clean_name(&text)
}

/// The parts of a copy as they are collected, with the checks of Go's
/// mediafile.Collect.
#[derive(Default)]
struct Collector {
    parts: Vec<Sent>,
    seen: std::collections::HashSet<String>,
    names: usize,
    skipped: usize,
}

impl Collector {
    fn add(&mut self, p: Part, file: Option<PathBuf>) -> Result<()> {
        if !self.seen.insert(p.path.clone()) {
            return Err(Error::msg(tr!("two files would be {} in the copy", format!("{:?}", p.path))));
        }
        self.names += p.path.len();
        if self.parts.len() == MAX_PARTS {
            return Err(Error::msg(tr!("a copy has at most {} files and folders", MAX_PARTS)));
        }
        if self.names > MAX_PATHS {
            return Err(Error::msg(tr!("the names in the copy are too long together")));
        }
        if p.path.len() > MAX_PATH {
            return Err(Error::msg(tr!("the path {} is too long", format!("{:?}", p.path))));
        }
        self.parts.push((p, file));
        Ok(())
    }

    /// Adds the tree under the folder dir, named name in the copy, in the
    /// order of its names, as Go's filepath.WalkDir does.
    fn walk(&mut self, dir: &Path, name: &str) -> Result<()> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .context(tr!("cannot read {}", dir.display()))?
            .collect::<std::io::Result<_>>()
            .context(tr!("cannot read {}", dir.display()))?;
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let t = e.file_type().context(tr!("cannot read {}", e.path().display()))?;
            let child = format!("{name}/{}", os_name(&e.file_name()));
            if t.is_dir() {
                self.add(Part { path: child.clone(), dir: true, ..Default::default() }, None)?;
                self.walk(&e.path(), &child)?;
            } else if t.is_file() {
                let size = e.metadata().context(tr!("cannot read {}", e.path().display()))?.len();
                self.add(Part { path: child, size: size as i64, ..Default::default() }, Some(e.path()))?;
            } else {
                // Links are neither followed nor sent.
                self.skipped += 1;
            }
        }
        Ok(())
    }
}

/// The parts of a copy of the files and folders at paths, as Go's
/// mediafile.Collect: each by its cleaned name, a folder with its tree,
/// links and special files left out (it returns how many).
fn collect(paths: &[String]) -> Result<(Vec<Sent>, usize)> {
    let mut c = Collector::default();
    for arg in paths {
        let abs = std::path::absolute(arg).context(tr!("cannot find {}", arg))?;
        let info = std::fs::metadata(&abs).context(tr!("cannot read {}", arg))?;
        let top = abs.file_name().map_or_else(|| "_".to_string(), os_name);
        if !info.is_dir() {
            if !info.is_file() {
                return Err(Error::msg(tr!("{} is not a file or a folder", arg)));
            }
            c.add(Part { path: top, size: info.len() as i64, ..Default::default() }, Some(abs))?;
            continue;
        }
        c.add(Part { path: top.clone(), dir: true, ..Default::default() }, None)?;
        c.walk(&abs, &top)?;
    }
    Ok((c.parts, c.skipped))
}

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

/// Sends the request h with text as the copy's plain-text alternative,
/// each part and its bytes, and the end, as Go's mediafile.Send.
fn send(w: &mut impl Write, h: Header, parts: &[Sent], text: &str) -> Result<()> {
    control::write(w, &Message::new(h, text.as_bytes().to_vec()))?;
    let mut buf = vec![0; CHUNK];
    for (p, file) in parts {
        control::write(
            w,
            &Message::new(Header { op: "part".into(), part: Some(p.clone()), ..Default::default() }, Vec::new()),
        )?;
        let Some(file) = file.as_ref().filter(|_| !p.dir) else { continue };
        let mut f = File::open(file).context(tr!("cannot read {}", file.display()))?;
        let mut left = p.size as usize;
        while left > 0 {
            let want = left.min(buf.len());
            let n = read_full(&mut f, &mut buf[..want]).context(tr!("cannot read {}", file.display()))?;
            if n > 0 {
                control::write(
                    w,
                    &Message::new(Header { op: "data".into(), ..Default::default() }, buf[..n].to_vec()),
                )?;
                left -= n;
            }
            if n < want {
                return Err(Error::msg(tr!("{} changed while it was copied", file.display())));
            }
        }
    }
    control::write(w, &Message::new(Header { op: "part".into(), done: true, ..Default::default() }, Vec::new()))
}

/// Reads until buf is full or the file ends, as Go's io.ReadFull.
fn read_full(f: &mut File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match f.read(&mut buf[n..])? {
            0 => break,
            m => n += m,
        }
    }
    Ok(n)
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
    let mut made: Vec<PathBuf> = Vec::new();
    match save(&mut r, Path::new(dir), &mut made) {
        Ok(top) => {
            for t in top {
                println!("{}", t.display());
            }
            Ok(())
        }
        Err(e) => {
            for p in made.iter().rev() {
                let _ = std::fs::remove_file(p).or_else(|_| std::fs::remove_dir(p));
            }
            Err(e)
        }
    }
}

/// The service's next message on r.
fn next(r: &mut Reader<crate::sys::UnixStream>) -> Result<Message> {
    let m = r.read()?.ok_or_else(|| Error::msg(tr!("the service closed the connection")))?;
    check(m)
}

/// Writes the parts the service sends into dir until its last answer: files
/// and folders by their names, an image as image.png, image.jpg or
/// image.gif, HTML as clipboard.html. It never replaces a file: what has
/// the name of one that is there gets a number. It writes only into dir and
/// the folders it made there, and makes nothing executable; made lists what
/// it made, for the caller to remove on a failure. It returns where the top
/// names are.
fn save(r: &mut Reader<crate::sys::UnixStream>, dir: &Path, made: &mut Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    let mut top = Vec::new();
    // The folders of the copy, and the name in dir that each top one got.
    let mut folders = std::collections::BTreeMap::new();
    loop {
        let m = next(r)?;
        if m.header.done {
            return Ok(top);
        }
        let p = m.header.part.ok_or_else(|| Error::msg(tr!("the service sent bytes without their part")))?;
        let name = saved_name(&p)?;
        let target = match name.rsplit_once('/') {
            Some((parent, own)) => {
                let parent: &PathBuf = folders
                    .get(parent)
                    .ok_or_else(|| Error::msg(tr!("the copy puts {} in a folder it does not hold", name)))?;
                parent.join(own)
            }
            None => {
                let target = free_name(dir, &name);
                top.push(target.clone());
                target
            }
        };
        if p.dir {
            std::fs::create_dir(&target).context(tr!("cannot make {}", target.display()))?;
            made.push(target.clone());
            folders.insert(name, target);
            continue;
        }
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o644);
        let mut f = o.open(&target).map_err(|e| crate::files::cannot_write(&target, e))?;
        made.push(target.clone());
        let mut got = 0i64;
        while got < p.size {
            let d = next(r)?;
            let n = d.payload.len() as i64;
            if d.header.part.is_some() || d.header.done || n == 0 || n > p.size - got {
                return Err(Error::msg(tr!("the service sent the bytes of a part not as said")));
            }
            f.write_all(&d.payload).map_err(|e| crate::files::cannot_write(&target, e))?;
            got += n;
        }
        f.sync_all().map_err(|e| crate::files::cannot_write(&target, e))?;
        drop(f);
        // From another device: the system checks it before it first opens.
        crate::files::mark_download(&target)?;
    }
}

/// Where name goes in dir: under itself, or when that is taken with a number
/// before its ending, as "photo (2).png".
fn free_name(dir: &Path, name: &str) -> PathBuf {
    let taken = |at: &Path| at.symlink_metadata().is_ok();
    let (stem, ending) = match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    };
    let numbered = (2..).map(|n: u32| dir.join(format!("{stem} ({n}){ending}")));
    let mut names = std::iter::once(dir.join(name)).chain(numbered);
    names.find(|at| !taken(at)).unwrap_or_else(|| dir.join(name))
}

/// Where a part goes in the folder: its path, checked again, with the
/// device names of Windows renamed, or a name for its type, as Go's
/// mediafile.SavedName.
fn saved_name(p: &Part) -> Result<String> {
    Ok(match p.kind.as_str() {
        "" => {
            check_path(&p.path).map_err(|e| Error::msg(e.message()))?;
            save_path(&p.path)
        }
        "image/png" => "image.png".into(),
        "image/jpeg" => "image.jpg".into(),
        "image/gif" => "image.gif".into(),
        HTML => "clipboard.html".into(),
        t => return Err(Error::msg(tr!("the clipboard holds {}, which this cbb does not know", t))),
    })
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

    #[test]
    fn collects_a_tree() {
        let dir = std::env::temp_dir().join(format!("cbb-collect-{}", crate::files::random_name()));
        std::fs::create_dir_all(dir.join("top/sub")).unwrap();
        std::fs::write(dir.join("top/b.txt"), b"bb").unwrap();
        std::fs::write(dir.join("top/sub/a:b.txt"), b"a").unwrap();
        std::fs::write(dir.join("one.pdf"), b"pdf").unwrap();
        let args = [dir.join("top").display().to_string(), dir.join("one.pdf").display().to_string()];
        let (parts, skipped) = collect(&args).unwrap();
        let got: Vec<(String, bool, i64)> = parts.iter().map(|(p, _)| (p.path.clone(), p.dir, p.size)).collect();
        assert_eq!(
            got,
            [
                ("top".to_string(), true, 0),
                ("top/b.txt".to_string(), false, 2),
                ("top/sub".to_string(), true, 0),
                ("top/sub/a_b.txt".to_string(), false, 1),
                ("one.pdf".to_string(), false, 3),
            ]
        );
        assert_eq!(skipped, 0);
        assert!(collect(&[args[1].clone(), args[1].clone()]).is_err(), "the same name twice");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn types_and_names() {
        let p = |kind: &str, path: &str| Part { kind: kind.into(), path: path.into(), ..Default::default() };
        assert_eq!(saved_name(&p("image/png", "")).unwrap(), "image.png");
        assert_eq!(saved_name(&p("", "com0.txt")).unwrap(), "com0_.txt");
        assert!(saved_name(&p("", "CON.txt")).is_err());
        assert!(saved_name(&p("", "../x")).is_err());
        assert!(saved_name(&p("image/bmp", "")).is_err());
        for (kind, want) in [("image/jpeg", "image.jpg"), ("image/gif", "image.gif"), ("text/html", "clipboard.html")] {
            assert_eq!(saved_name(&p(kind, "")).unwrap(), want);
        }
    }

    /// A copy holds at most MAX_PARTS parts, MAX_PATHS bytes of names
    /// together and MAX_PATH bytes in one path (docs/protocol.md,
    /// section 1), as Go's mediafile.Collect checks; a name with bytes that
    /// are no UTF-8 reads them as "_".
    #[test]
    fn a_copy_keeps_to_the_manifests_limits() {
        let part = |path: String| Part { path, ..Default::default() };
        let mut c = Collector::default();
        for n in 0..MAX_PARTS {
            c.add(part(format!("f{n}")), None).unwrap();
        }
        let e = c.add(part("one more".into()), None).unwrap_err();
        assert!(e.to_string().contains(&format!("at most {MAX_PARTS}")), "{e}");

        let mut c = Collector::default();
        let e = c.add(part("a".repeat(MAX_PATH + 1)), None).unwrap_err();
        assert!(e.to_string().contains("is too long"), "{e}");
        let mut c = Collector::default();
        let mut n = 0;
        let e = loop {
            match c.add(part(format!("{n}{}", "b".repeat(MAX_PATH - 8))), None) {
                Ok(()) => n += 1,
                Err(e) => break e,
            }
        };
        assert!(e.to_string().contains("too long together"), "{e}");
        assert_eq!(c.parts.len(), MAX_PATHS / (MAX_PATH - 7));

        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            assert_eq!(os_name(std::ffi::OsStr::from_bytes(b"caf\xff.txt")), "caf_.txt");
        }
    }

    /// Saves what `parts` sends into dir, as cbb paste -o does.
    fn saved(dir: &Path, parts: Vec<Part>) -> Result<Vec<PathBuf>> {
        let (a, b) = crate::sys::UnixStream::pair().unwrap();
        let mut w = b;
        for p in parts {
            let size = usize::try_from(p.size).unwrap();
            control::write(&mut w, &Message::new(Header { part: Some(p), ..Default::default() }, Vec::new())).unwrap();
            if size > 0 {
                control::write(&mut w, &Message::new(Header::default(), vec![b'x'; size])).unwrap();
            }
        }
        control::write(&mut w, &Message::new(Header { done: true, ..Default::default() }, Vec::new())).unwrap();
        drop(w);
        let mut made = Vec::new();
        let got = save(&mut Reader::new(a), dir, &mut made);
        if got.is_err() {
            for p in made.iter().rev() {
                let _ = std::fs::remove_file(p).or_else(|_| std::fs::remove_dir(p));
            }
        }
        got
    }

    #[test]
    fn a_copy_writes_only_into_the_folders_it_made() {
        let dir = std::env::temp_dir().join(format!("cbb-save-{}", crate::files::random_name()));
        std::fs::create_dir_all(dir.join("mine")).unwrap();
        let p = |path: &str, dir: bool, size: i64| Part { path: path.into(), dir, size, ..Default::default() };
        let top = saved(&dir, vec![p("trip", true, 0), p("trip/a.txt", false, 2), p("trip/in", true, 0)]).unwrap();
        assert_eq!(top, [dir.join("trip")]);
        assert_eq!(std::fs::read(dir.join("trip/a.txt")).unwrap(), b"xx");
        // A folder that was there takes nothing, nor does one the copy does
        // not hold; what has the name of one that is there gets a number.
        assert!(saved(&dir, vec![p("mine/a", false, 1)]).is_err());
        assert!(saved(&dir, vec![p("mine/d", true, 0)]).is_err());
        let again = || saved(&dir, vec![p("trip", true, 0), p("trip/a.txt", false, 1)]).unwrap();
        assert_eq!((again(), again()), (vec![dir.join("trip (2)")], vec![dir.join("trip (3)")]));
        assert_eq!(std::fs::read(dir.join("trip/a.txt")).unwrap(), b"xx");
        assert_eq!(std::fs::read(dir.join("trip (2)/a.txt")).unwrap(), b"x");
        let one = || saved(&dir, vec![p("a.tar.gz", false, 1)]).unwrap();
        assert_eq!((one(), one()), (vec![dir.join("a.tar.gz")], vec![dir.join("a.tar (2).gz")]));
        assert_eq!(free_name(&dir, ".x"), dir.join(".x"));
        assert!(saved(&dir, vec![p("none/a", false, 1)]).is_err());
        assert_eq!(std::fs::read_dir(dir.join("mine")).unwrap().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
