// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Images and files on the control socket (docs/protocol.md, section 8):
//! `copy_media`, `copied_media` and `send_media` bring the parts in part and
//! data messages after the request, and `paste_media` gives them back the same
//! way. The bytes go straight between the socket and the engine, which keeps
//! them sealed.
//!
//! The files that another device sends to this one wait in the service's state
//! folder until somebody saves them: the clipboard's agent of the user at the
//! screen in their downloads (`files`), or `cbb paste -o`.

use std::io::{Read, Write};

use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::media::Part;
use cbb_engine::Engine as _;
use cbb_engine::cpb::content::{Fetched, Outgoing};

use super::progress::By;
use super::*;

/// The files that wait are offered to the agents again after this long: the
/// user at the screen may be another one now.
const OFFER_AGAIN: Duration = Duration::from_secs(60);

/// How many bytes of a part go in one data message.
const CHUNK: usize = 1 << 20;

/// With the engine's code, by which an app says it in its own words.
fn too_large(limit: i64) -> Error {
    let text = cbb_core::en!(
        "the copy is larger than this device's limit of {}; cbb config max-copy SIZE raises it, up to 1 GiB",
        copies::size_text(limit)
    );
    let code =
        api::Error { code: "clip/too_large".into(), kind: api::error::Kind::Refused.into(), ..Default::default() };
    Error::with(text, control::EngineError(code))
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
    /// Takes images or files with a request: `copy_media`, a text with its
    /// formatting; `copied_media`, what a watcher saw copied; `send_media`, what
    /// one device gets from the program `by`. `sends` ends as false once the client has sent all of it.
    pub(super) fn take_media<T: Read>(
        &self,
        m: &Message,
        r: &mut control::Reader<T>,
        by: By,
        sends: &mut bool,
    ) -> Result<Message> {
        self.needs_group()?;
        let done = |name: String| control::reply(Header { name, ..Default::default() }, Vec::new());
        if m.header.op == "send_media" {
            return self.send_media(&m.header, r, by, sends).map(done);
        }
        self.copy_media(m, r, sends).map(|()| done(String::new()))
    }

    /// The images or files that a client sends, at most as much as this device
    /// takes too, and what they are.
    fn receive<T: Read>(&self, r: &mut control::Reader<T>, sends: &mut bool) -> Result<(Outgoing, Forms)> {
        let limit = self.limits.lock().unwrap().home;
        let mut media = self.engine().outgoing(u64::try_from(limit).unwrap_or(0)).map_err(group::error)?;
        let has = receive(r, limit, &mut media)?;
        *sends = false;
        Ok((media, has))
    }

    /// `cbb send -on`, or with a method `cbb paste -on` with files: its name
    /// once that device has them.
    fn send_media<T: Read>(&self, h: &Header, r: &mut control::Reader<T>, by: By, sends: &mut bool) -> Result<String> {
        const HERE: &str = cbb_core::en!("files go to another device; this one has them");
        let pastes = !h.method.is_empty();
        let d = self.other(&h.device, if pastes { group::PASTE_HERE } else { HERE })?;
        let (media, _) = self.receive(r, sends)?;
        let id = crate::releases::unhex(&d.id).unwrap_or_default();
        let sent = self.sending(by, |began| match pastes {
            true => self.engine().paste_files(&id, media, h.enter, began),
            false => self.engine().send_files(&id, media, began),
        });
        sent.map(|()| d.name).map_err(group::error)
    }

    /// What was copied here. Images and files stay on this device until they are
    /// sent to another one; the payload is the plain text that goes with them.
    fn copy_media<T: Read>(&self, m: &Message, r: &mut control::Reader<T>, sends: &mut bool) -> Result<()> {
        let reported = m.header.op == "copied_media";
        let text = String::from_utf8(m.payload.clone());
        let text = text.context(cbb_core::en!("the text that goes with the copy is not UTF-8"))?;
        let (media, has) = self.receive(r, sends)?;
        if has == Forms::default() {
            return Err(Error::msg(cbb_core::en!("the copy has no parts")));
        }
        // The same content reported again is no copy of the user's.
        let copied = self.engine().copy_media(text, media, !reported).map_err(group::error)?;
        if let Some(c) = &copied.copy {
            // It goes into this computer's own clipboard too, as a text does.
            self.put(c, Some(has), Via::Copy, reported.then(|| seen(&m.header)));
        }
        // Nobody is here to hear that a reported one is too long for the others.
        copied.over_limit.filter(|_| !reported).map_or(Ok(()), |e| Err(group::error(e)))
    }

    /// Answers `cbb paste -o` and a watcher's fetch: the images or files of
    /// this computer's clipboard, or those that another device sent here with
    /// the ID `copy` (in hex), to paste or to save.
    pub(super) fn paste_media(&self, out: &mut impl Write, copy: &str) -> Result<()> {
        let given = crate::releases::unhex(copy).unwrap_or_default();
        if let Some(files) = self.engine().waiting(&given) {
            return give(out, &files);
        }
        self.needs_group()?;
        let id = if copy.is_empty() { self.media_held()? } else { given };
        let limit = self.limits.lock().unwrap().home;
        let got = self
            .engine()
            .fetch(&id, u64::try_from(limit).unwrap_or(0))
            .map_err(|e| if e.code == "clip/too_large" { too_large(limit) } else { group::error(e) });
        *self.fetch_failed.lock().unwrap() = got.as_ref().err().map(|e| e.message().to_owned()).unwrap_or_default();
        give(out, &got?)
    }

    /// Files of another device came whole: an agent saves them, if the user at
    /// the screen has one. It may run on the group's thread, so another one asks
    /// who is at the screen.
    pub(super) fn files_arrived(self: &Arc<Self>, f: &api::Files) {
        let from = f.origin.as_ref().map(|o| o.name.as_str()).unwrap_or_default();
        (self.log)(&cbb_core::said!("cbb: {} files from {from} wait here", f.parts.len()));
        let me = self.clone();
        std::thread::spawn(move || me.offer_files());
    }

    /// Tells one agent of the user at the screen that files wait here.
    pub(super) fn offer_files(&self) {
        let agents: Vec<_> = {
            let ws = self.watchers.lock().unwrap();
            ws.iter().filter(|w| w.takes.files && w.board).map(|w| (DESKTOP.to_owned(), w.uid, w.tx.clone())).collect()
        };
        let Ok(agents) = orders::paste_takers(agents, false, peer::at_screen) else { return };
        for (_, _, tx) in agents {
            if tx.try_send(ToWatcher::Files).is_ok() {
                return;
            }
        }
    }

    /// Offers the files that wait here every now and then, until the service
    /// stops.
    pub(super) fn keep_offering(&self) {
        let mut last = Instant::now();
        while !STOP.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(500));
            if last.elapsed() >= OFFER_AGAIN {
                if !self.engine().files().is_empty() {
                    self.offer_files();
                }
                last = Instant::now();
            }
        }
    }

    /// The files that have waited here the longest: their ID, and who sent them;
    /// no ID when none wait.
    pub(super) fn files_next(&self) -> Result<Message> {
        let first = self.engine().files().into_iter().next().unwrap_or_default();
        let name = first.origin.map(|o| o.name).unwrap_or_default();
        Ok(control::reply(Header { value: cbb_core::bytes::hex(&first.id), name, ..Default::default() }, Vec::new()))
    }

    /// Somebody saved the files, which two may do at once.
    pub(super) fn files_took(&self, h: &Header) -> Result<Message> {
        match self.engine().files_took(&crate::releases::unhex(&h.value).unwrap_or_default()) {
            Err(e) if e.code != "clip/gone" => Err(group::error(e)),
            _ => Ok(control::reply(Header::default(), Vec::new())),
        }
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
        let media = |c: &api::Copy| !c.media.is_empty();
        now.copy.filter(media).map(|c| c.id).ok_or_else(|| {
            Error::msg(cbb_core::en!("the copy's images or files are no longer kept here; copy them again"))
        })
    }
}

#[cfg(all(test, unix))]
mod tests;
