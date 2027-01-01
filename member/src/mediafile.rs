// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Files and folders as a copy's parts (docs/design.md, "Images and
//! files"), for the command line and the session's agent: it collects and
//! sends them to the service, and saves the parts the service sends in a
//! folder. The files are read and written as the user who runs it; their
//! bytes go over the control socket.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use cbb_core::media::{MAX_PARTS, MAX_PATH, MAX_PATHS, check_path, clean_name, save_path};

use crate::control::{self, Header, Message, Part};
use crate::error::{Context, Error, Result};

/// The type of a text's formatting.
pub const HTML: &str = "text/html";

/// How many bytes of a file go in one data message.
pub const CHUNK: usize = 1 << 20;

/// A part to send, with the file it comes from; None for a folder.
pub type Sent = (Part, Option<PathBuf>);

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
            return Err(Error::msg(cbb_core::en!("two files would be {} in the copy", format!("{:?}", p.path))));
        }
        self.names += p.path.len();
        if self.parts.len() == MAX_PARTS {
            return Err(Error::msg(cbb_core::en!("a copy has at most {} files and folders", MAX_PARTS)));
        }
        if self.names > MAX_PATHS {
            return Err(Error::msg(cbb_core::en!("the names in the copy are too long together")));
        }
        if p.path.len() > MAX_PATH {
            return Err(Error::msg(cbb_core::en!("the path {} is too long", format!("{:?}", p.path))));
        }
        self.parts.push((p, file));
        Ok(())
    }

    /// Adds the tree under the folder dir, named name in the copy, in the
    /// order of its names, as Go's filepath.WalkDir does.
    fn walk(&mut self, dir: &Path, name: &str) -> Result<()> {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .context(cbb_core::en!("cannot read {}", dir.display()))?
            .collect::<std::io::Result<_>>()
            .context(cbb_core::en!("cannot read {}", dir.display()))?;
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let t = e.file_type().context(cbb_core::en!("cannot read {}", e.path().display()))?;
            let child = format!("{name}/{}", os_name(&e.file_name()));
            if t.is_dir() {
                self.add(Part { path: child.clone(), dir: true, ..Default::default() }, None)?;
                self.walk(&e.path(), &child)?;
            } else if t.is_file() {
                let size = e.metadata().context(cbb_core::en!("cannot read {}", e.path().display()))?.len();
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
pub fn collect<P: AsRef<Path>>(paths: &[P]) -> Result<(Vec<Sent>, usize)> {
    let mut c = Collector::default();
    for arg in paths {
        let arg = arg.as_ref();
        let abs = std::path::absolute(arg).context(cbb_core::en!("cannot find {}", arg.display()))?;
        let info = std::fs::metadata(&abs).context(cbb_core::en!("cannot read {}", arg.display()))?;
        let top = abs.file_name().map_or_else(|| "_".to_string(), os_name);
        if !info.is_dir() {
            if !info.is_file() {
                return Err(Error::msg(cbb_core::en!("{} is not a file or a folder", arg.display())));
            }
            c.add(Part { path: top, size: info.len() as i64, ..Default::default() }, Some(abs))?;
            continue;
        }
        c.add(Part { path: top.clone(), dir: true, ..Default::default() }, None)?;
        c.walk(&abs, &top)?;
    }
    Ok((c.parts, c.skipped))
}

/// Sends the request h with text as the copy's plain-text alternative,
/// each part and its bytes, and the end, as Go's mediafile.Send.
pub fn send(w: &mut impl Write, h: Header, parts: &[Sent], text: &str) -> Result<()> {
    control::write(w, &Message::new(h, text.as_bytes().to_vec()))?;
    let mut buf = vec![0; CHUNK];
    for (p, file) in parts {
        control::write(
            w,
            &Message::new(Header { op: "part".into(), part: Some(p.clone()), ..Default::default() }, Vec::new()),
        )?;
        let Some(file) = file.as_ref().filter(|_| !p.dir) else { continue };
        let mut f = File::open(file).context(cbb_core::en!("cannot read {}", file.display()))?;
        let mut left = p.size as usize;
        while left > 0 {
            let want = left.min(buf.len());
            let n = read_full(&mut f, &mut buf[..want]).context(cbb_core::en!("cannot read {}", file.display()))?;
            if n > 0 {
                control::write(
                    w,
                    &Message::new(Header { op: "data".into(), ..Default::default() }, buf[..n].to_vec()),
                )?;
                left -= n;
            }
            if n < want {
                return Err(Error::msg(cbb_core::en!("{} changed while it was copied", file.display())));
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

/// Writes the parts the service sends into dir until its last answer: files
/// and folders by their names, an image as image.png, image.jpg or
/// image.gif, HTML as clipboard.html. It never replaces a file: what has
/// the name of one that is there gets a number. It writes only into dir and
/// the folders it made there, and makes nothing executable; when it fails, it
/// removes what it made. It returns where the top names are.
pub fn save(next: &mut dyn FnMut() -> Result<Message>, dir: &Path) -> Result<Vec<PathBuf>> {
    let mut made = Vec::new();
    save_parts(next, dir, &mut made).inspect_err(|_| {
        for p in made.iter().rev() {
            let _ = std::fs::remove_file(p).or_else(|_| std::fs::remove_dir(p));
        }
    })
}

fn save_parts(next: &mut dyn FnMut() -> Result<Message>, dir: &Path, made: &mut Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    let mut top = Vec::new();
    // The folders of the copy, and the name in dir that each top one got.
    let mut folders = std::collections::BTreeMap::new();
    let mut names = std::collections::HashSet::new();
    loop {
        let m = next()?;
        if m.header.done {
            return Ok(top);
        }
        let p = m.header.part.ok_or_else(|| Error::msg(cbb_core::en!("the service sent bytes without their part")))?;
        let name = saved_name(&p)?;
        // A number is for what another copy left there, never for a name
        // that this copy holds twice.
        if !names.insert(name.clone()) {
            return Err(Error::msg(cbb_core::en!("two files would be {} in the copy", format!("{name:?}"))));
        }
        let target = match name.rsplit_once('/') {
            Some((parent, own)) => {
                let parent: &PathBuf = folders
                    .get(parent)
                    .ok_or_else(|| Error::msg(cbb_core::en!("the copy puts {} in a folder it does not hold", name)))?;
                parent.join(own)
            }
            None => {
                let target = free_name(dir, &name);
                top.push(target.clone());
                target
            }
        };
        if p.dir {
            std::fs::create_dir(&target).context(cbb_core::en!("cannot make {}", target.display()))?;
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
            let d = next()?;
            let n = d.payload.len() as i64;
            if d.header.part.is_some() || d.header.done || n == 0 || n > p.size - got {
                return Err(Error::msg(cbb_core::en!("the service sent the bytes of a part not as said")));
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
pub fn free_name(dir: &Path, name: &str) -> PathBuf {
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
pub fn saved_name(p: &Part) -> Result<String> {
    Ok(match p.kind.as_str() {
        "" => {
            check_path(&p.path).map_err(|e| Error::msg(e.message()))?;
            save_path(&p.path)
        }
        "image/png" => "image.png".into(),
        "image/jpeg" => "image.jpg".into(),
        "image/gif" => "image.gif".into(),
        HTML => "clipboard.html".into(),
        t => return Err(Error::msg(cbb_core::en!("the clipboard holds {}, which this cbb does not know", t))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::Reader;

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
        let mut r = Reader::new(a);
        save(&mut || r.read()?.ok_or_else(|| Error::msg("the end")), dir)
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
        // The same name twice is no copy, and nothing of it stays.
        for (first, second) in [(false, false), (true, true), (true, false), (false, true)] {
            assert!(saved(&dir, vec![p("two", first, 0), p("two", second, 0)]).is_err(), "{first} {second}");
            assert!(!dir.join("two").exists());
        }
        assert_eq!(std::fs::read_dir(dir.join("mine")).unwrap().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
