// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files on the control socket (docs/protocol.md, section 8):
//! `copy_media` and `copied_media` bring the parts of a copy in part and data
//! messages after the request, and `paste_media` gives them back the same
//! way. The bytes go straight between the socket and the engine, which keeps
//! them sealed: the service writes them nowhere.

use std::io::{Read, Write};

use cbb_api::v1::{self as api, CopyKind, request::Op, response::Result as R};
use cbb_core::media::Part;
use cbb_engine::Engine as _;
use cbb_engine::cpb::content::{Fetched, Outgoing};

use super::*;

/// How many bytes of a part go in one data message.
const CHUNK: usize = 1 << 20;

fn too_large(limit: i64) -> Error {
    Error::msg(cbb_core::en!(
        "the copy is larger than this device's limit of {}; cbb config max-copy SIZE raises it, up to 1 GiB",
        copies::size_text(limit)
    ))
}

/// What a clipboard takes besides text, or what a copy has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Forms {
    pub images: bool,
    pub files: bool,
    pub html: bool,
}

impl Forms {
    /// Of the parts with these types, each with whether it has a path.
    pub fn of<'a>(parts: impl Iterator<Item = (&'a str, bool)>) -> Forms {
        let mut f = Forms::default();
        for (kind, path) in parts {
            f.files |= path;
            f.html |= kind == "text/html";
            f.images |= kind.starts_with("image/");
        }
        f
    }

    /// Whether a clipboard that takes these takes all of a copy that has
    /// `has`.
    pub fn whole(self, has: Forms) -> bool {
        if has.files { self.files } else { has.images && self.images || has.html && self.html }
    }
}

impl WriteReq {
    /// The write for a watcher whose clipboard takes these: whole, or the
    /// text alone; None when it can write nothing of it.
    pub(super) fn to(&self, takes: Forms) -> Option<WriteReq> {
        let Some(has) = self.media else { return Some(self.clone()) };
        if takes.whole(has) {
            return Some(self.clone());
        }
        (!self.text.is_empty()).then(|| WriteReq { kind: Kind::Text, media: None, ..self.clone() })
    }
}

/// Reads the parts of a copy into `to`: each part's description, then its
/// bytes in data messages, until a part message with done. A copy larger than
/// `limit` is refused.
fn receive<T: Read>(r: &mut control::Reader<T>, limit: i64, to: &mut Outgoing) -> Result<Forms> {
    let mut total: i64 = 0;
    let mut kinds = Vec::new();
    loop {
        let m = r.read()?.ok_or_else(|| Error::msg(cbb_core::en!("the copy ended before its last part")))?;
        if m.header.op != "part" {
            return Err(Error::msg(cbb_core::en!("expected a part, got {}", format!("{:?}", m.header.op))));
        }
        if m.header.done {
            break;
        }
        let p = m.header.part.filter(|p| p.size >= 0);
        let p = p.ok_or_else(|| Error::msg(cbb_core::en!("a part without its description")))?;
        total = total.saturating_add(p.size);
        if total > limit {
            return Err(too_large(limit));
        }
        kinds.push((p.kind.clone(), p.dir || !p.path.is_empty()));
        if p.dir {
            to.folder(&p.path).map_err(group::error)?;
            continue;
        }
        to.part(&p.kind, &p.path).map_err(group::error)?;
        let mut left = p.size;
        while left > 0 {
            let d = r.read()?.filter(|d| d.header.op == "data" && !d.payload.is_empty());
            let d = d.filter(|d| i64::try_from(d.payload.len()).is_ok_and(|n| n <= left));
            let d = d.ok_or_else(|| Error::msg(cbb_core::en!("the bytes of a part did not come as said")))?;
            to.write(&d.payload).map_err(group::error)?;
            left -= d.payload.len() as i64;
        }
    }
    Ok(Forms::of(kinds.iter().map(|(kind, path)| (kind.as_str(), *path))))
}

/// Answers `paste_media`: the plain text with kind media, then each part and
/// its bytes, then done.
fn give(out: &mut impl Write, f: &Fetched) -> Result<()> {
    let reply = |h: Header, payload: Vec<u8>| Message::new(Header { op: "reply".into(), ..h }, payload);
    control::write(out, &reply(Header { kind: "media".into(), ..Default::default() }, f.text.as_bytes().to_vec()))?;
    for p in &f.manifest.parts {
        let Part { kind, path, dir, size, .. } = p.clone();
        let part = control::Part { kind, path, dir, size };
        control::write(out, &reply(Header { part: Some(part), ..Default::default() }, Vec::new()))?;
        let mut sent = 0;
        while sent < size {
            let bytes = f.read(p, u64::try_from(sent).unwrap_or(0), CHUNK).map_err(group::error)?;
            sent += bytes.len() as i64;
            control::write(out, &reply(Header::default(), bytes.to_vec()))?;
        }
    }
    control::write(out, &reply(Header { done: true, ..Default::default() }, Vec::new()))
}

impl Service {
    /// Takes `cbb copy FILE`, or with `reported` what a watcher saw copied,
    /// whose payload is the plain text that goes with it, and sends it to the
    /// group.
    /// `sends` ends as false once the client has sent all of it.
    pub(super) fn copy_media<T: Read>(&self, m: &Message, r: &mut control::Reader<T>, sends: &mut bool) -> Result<()> {
        let reported = m.header.op == "copied_media";
        self.needs_group()?;
        let text = String::from_utf8(m.payload.clone());
        let text = text.context(cbb_core::en!("the text that goes with the copy is not UTF-8"))?;
        let limit = self.limits.lock().unwrap().home;
        let mut media = self.engine().outgoing(u64::try_from(limit).unwrap_or(0)).map_err(group::error)?;
        let has = receive(r, limit, &mut media)?;
        *sends = false;
        if has == Forms::default() {
            return Err(Error::msg(cbb_core::en!("the copy has no parts")));
        }
        // The same content reported again is no copy of the user's.
        self.engine().copy_media(text.clone(), media, !reported).map_err(group::error)?;
        self.clipboard.media(&text);
        if !reported {
            // It goes into this computer's own clipboard too, as a text does.
            self.deliver(WriteReq {
                text,
                kind: Kind::Media,
                media: Some(has),
                via: Via::Copy,
                seq: self.next_write(),
                ttl: None,
            });
        }
        Ok(())
    }

    /// Answers `cbb paste -o` and a watcher's fetch: the images or files of
    /// this computer's clipboard, or of the group's copy with the ID `copy`
    /// (in hex) of a remote paste.
    pub(super) fn paste_media(&self, out: &mut impl Write, copy: &str) -> Result<()> {
        self.needs_group()?;
        let id = if copy.is_empty() { self.media_held()? } else { crate::releases::unhex(copy).unwrap_or_default() };
        let limit = self.limits.lock().unwrap().home;
        let got = self
            .engine()
            .fetch(&id, u64::try_from(limit).unwrap_or(0))
            .map_err(|e| if e.code == "clip/too_large" { too_large(limit) } else { group::error(e) });
        *self.fetch_failed.lock().unwrap() = got.as_ref().err().map(|e| e.message().to_owned()).unwrap_or_default();
        give(out, &got?)
    }

    /// The ID of the copy whose images or files this computer's clipboard
    /// holds.
    pub(super) fn media_held(&self) -> Result<Vec<u8>> {
        if !self.clipboard.is_media() {
            return Err(Error::msg(cbb_core::en!("the clipboard holds no images or files")));
        }
        let R::ClipCurrent(now) = self.engine().call(Op::ClipCurrent(api::ClipCurrent {})).map_err(group::error)?
        else {
            return Err(group::other_answer("clip.current"));
        };
        let media = |c: &api::Copy| matches!(c.kind(), CopyKind::Media | CopyKind::Files);
        now.copy.filter(media).map(|c| c.id).ok_or_else(|| {
            Error::msg(cbb_core::en!("the copy's images or files are no longer kept here; copy them again"))
        })
    }
}

#[cfg(all(test, unix))]
mod tests;
