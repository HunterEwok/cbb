// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Files on the Linux desktops (docs/design.md, "Images and files"): file
//! managers copy a list of file URIs, as text/uri-list (RFC 2483) and GNOME's
//! x-special/gnome-copied-files, next to the paths as text. A cut is taken
//! as a copy: nothing is ever deleted on the source.
//!
//! A Flatpak app sees only its own sandbox, so a written list also carries a
//! key of the FileTransfer portal, which hands the files into the app's
//! sandbox when it pastes. Files that a Flatpak app copies are under the
//! document portal's /run/user/UID/doc, which the host reads, so a read needs
//! no portal.

use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use crate::agent::downloads::clean;

pub(crate) const URI_LIST: &str = "text/uri-list";
pub(crate) const GNOME_FILES: &str = "x-special/gnome-copied-files";
pub(crate) const PORTAL_FILES: &str = "application/vnd.portal.filetransfer";

/// The types of a list of files, the best first.
pub(crate) const FILE_TYPES: [&str; 2] = [URI_LIST, GNOME_FILES];

/// The longest list of files read from the clipboard.
pub(crate) const MAX_LIST: usize = 1 << 20;

/// The local paths of a list of files of the type typ; none when it holds no
/// file URI of this computer, as a list of links from a browser.
pub(crate) fn file_paths(typ: &str, data: &[u8]) -> Vec<PathBuf> {
    let skip = usize::from(typ == GNOME_FILES); // "copy" or "cut"
    data.split(|b| *b == b'\n').skip(skip).filter_map(|line| path_of(trim(line))).collect()
}

fn trim(line: &[u8]) -> &[u8] {
    match std::str::from_utf8(line) {
        Ok(s) => s.trim().as_bytes(),
        Err(_) => line.trim_ascii(),
    }
}

/// The path that a file URI of this computer names.
fn path_of(uri: &[u8]) -> Option<PathBuf> {
    if uri.starts_with(b"#") {
        return None;
    }
    let cut = |s: &'_ [u8], at: u8| s.iter().position(|b| *b == at);
    let (uri, fragment) = match cut(uri, b'#') {
        Some(i) => (&uri[..i], &uri[i + 1..]),
        None => (uri, &[][..]),
    };
    if uri.iter().any(u8::is_ascii_control) || unescape(fragment).is_none() {
        return None;
    }
    let (scheme, rest) = uri.split_at_checked(b"file:".len())?;
    if !scheme.eq_ignore_ascii_case(b"file:") {
        return None;
    }
    let mut rest = &rest[..cut(rest, b'?').unwrap_or(rest.len())];
    if let Some(at_host) = rest.strip_prefix(b"//") {
        let (host, path) = at_host.split_at(cut(at_host, b'/').unwrap_or(at_host.len()));
        let host = &host[host.iter().rposition(|b| *b == b'@').map_or(0, |i| i + 1)..];
        if !host.is_empty() && host != b"localhost" {
            return None;
        }
        rest = path;
    }
    let path = PathBuf::from(OsString::from_vec(unescape(rest)?));
    path.is_absolute().then(|| clean(&path))
}

/// The bytes of a percent-encoded part; None when an escape is broken.
fn unescape(s: &[u8]) -> Option<Vec<u8>> {
    let digit = |b: Option<&u8>| b.and_then(|b| (*b as char).to_digit(16)).map(|d| d as u8);
    let mut out = Vec::with_capacity(s.len());
    let mut at = 0;
    while let Some(b) = s.get(at) {
        if *b == b'%' {
            out.push(digit(s.get(at + 1))? << 4 | digit(s.get(at + 2))?);
            at += 3;
        } else {
            out.push(*b);
            at += 1;
        }
    }
    Some(out)
}

/// The file URI of an absolute path.
fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    for b in path.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~$&+,/:;=@".contains(b) {
            uri.push(*b as char);
        } else {
            uri.push_str(&format!("%{b:02X}"));
        }
    }
    uri
}

/// What a written list of files holds for each of its types, the best first:
/// the URIs in both forms, and the portal's key, if any.
pub(crate) fn file_data(paths: &[PathBuf], key: &str) -> Vec<(String, Vec<u8>)> {
    let (mut list, mut gnome) = (String::new(), String::from("copy"));
    for p in paths {
        let uri = file_uri(p);
        list.push_str(&uri);
        list.push_str("\r\n");
        gnome.push('\n');
        gnome.push_str(&uri);
    }
    let mut data = vec![(URI_LIST.into(), list.into_bytes()), (GNOME_FILES.into(), gnome.into_bytes())];
    if !key.is_empty() {
        data.push((PORTAL_FILES.into(), key.into()));
    }
    data
}

/// The paths as the text beside a list of files.
pub(crate) fn paths_text(paths: &[PathBuf]) -> Vec<u8> {
    let paths: Vec<&[u8]> = paths.iter().map(|p| p.as_os_str().as_bytes()).collect();
    paths.join(&b'\n')
}
