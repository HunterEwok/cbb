// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! FL: the files that came for the person, those on their way, and those that
//! did not go. It is open for as long as the app runs.
//!
//! The app saves the open files with the system's own sheet and presses FL2 or
//! FL3 once they are there: only then the engine lets go of them. Several
//! sendings run at once, each with its own request; what is done with the files
//! that came goes one request at a time.

use cbb_api::v1::files_screen::{Came, Going, Opened, Sum};
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{self, Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, event::Event as E, request::Op};
use zeroize::Zeroize;

use crate::names::{self, fl as name};
use crate::{Asks as AsksOf, Known, problem};

/// The endings of the names of what a photo library keeps.
const PICTURES: [&str; 13] =
    ["jpg", "jpeg", "png", "gif", "heic", "heif", "webp", "tif", "tiff", "bmp", "mov", "mp4", "m4v"];

/// What the screen asked the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ask {
    /// What waits here and what is on its way.
    List,
    Open,
    /// The engine lets go of the open files: the person has them, or wants
    /// them no more.
    Took,
    /// The sending with this number.
    Send(u64),
}

type Asks = AsksOf<Ask>;

/// Files for another device, until it has them.
#[derive(Debug)]
struct Sending {
    number: u64,
    files: api::ScreenFiles,
    device: api::DeviceRef,
    problem: Option<api::Error>,
}

#[derive(Debug, Default)]
pub struct Files {
    came: Vec<api::Files>,
    moving: Vec<api::FilesMoving>,
    sendings: Vec<Sending>,
    /// The number of the last sending.
    last: u64,
    /// The files that the person opened, and their parts once they are open.
    opened: Option<(Vec<u8>, Option<Vec<api::MediaPart>>)>,
    /// What the engine has not answered about the open files.
    asked: Option<Ask>,
    /// What the engine told since it was asked for the list, which may be older:
    /// the files that came, and whether it told what is on its way.
    since: (Vec<Vec<u8>>, bool),
    gone: bool,
    problem: Option<api::Error>,
    version: u64,
    drawn: Option<api::Screen>,
}

impl Files {
    pub fn open() -> (Files, Asks) {
        (Files::default(), list())
    }

    pub fn press(&mut self, p: api::ScreenPress, known: &Known) -> Asks {
        if !self.buttons().iter().any(|b| b.can && b.name == p.button) {
            crate::wipe::press(&mut { p });
            return Vec::new();
        }
        match (p.button.as_str(), p.with) {
            (name::OPEN, Some(With::Media(m))) if self.came.iter().any(|f| f.id == m.copy) => {
                self.problem = None;
                self.opened = Some((m.copy.clone(), None));
                self.ask(Ask::Open, Op::ClipMedia(m))
            }
            (name::SAVED | name::PHOTOS | name::DELETE, _) => {
                self.problem = None;
                let id = self.opened.as_ref().map(|(id, _)| id.clone()).unwrap_or_default();
                self.ask(Ask::Took, Op::ClipFilesTook(api::ClipFilesTook { id }))
            }
            (name::CLOSE, _) => {
                (self.opened, self.problem) = (None, None);
                Vec::new()
            }
            (name::SEND, Some(With::Files(f))) => self.send(f, known),
            (name::SEND_AGAIN, Some(With::Going(n))) => {
                let Some(s) = self.sendings.iter_mut().find(|s| s.number == n && s.problem.is_some()) else {
                    return Vec::new();
                };
                s.problem = None;
                vec![request(s)]
            }
            (name::DROP, Some(With::Going(n))) => {
                self.sendings.retain(|s| s.number != n || s.problem.is_none());
                Vec::new()
            }
            (button, with) => {
                crate::wipe::press(&mut api::ScreenPress { button: button.into(), with, ..Default::default() });
                Vec::new()
            }
        }
    }

    /// Sends files to the device that they name.
    pub fn send(&mut self, mut files: api::ScreenFiles, known: &Known) -> Asks {
        only_files(&mut files);
        if files.parts.is_empty() || files.device.is_empty() {
            return Vec::new();
        }
        self.last += 1;
        let device = api::DeviceRef { id: files.device.clone(), name: known.name(&files.device) };
        self.sendings.push(Sending { number: self.last, files, device, problem: None });
        self.sendings.last().map(request).into_iter().collect()
    }

    fn ask(&mut self, ask: Ask, op: Op) -> Asks {
        self.asked = Some(ask);
        vec![(ask, op)]
    }

    pub fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        if self.asked == Some(ask) {
            self.asked = None;
        }
        let bug = || problem("engine/bug", "The engine's answer is not the one asked for.");
        match (ask, result) {
            (Ask::List, Some(R::ClipFiles(l))) => self.listed(l),
            (Ask::Open, Some(R::ClipMedia(m))) => {
                if let Some((_, parts)) = &mut self.opened {
                    *parts = Some(m.parts);
                }
            }
            (Ask::Took, Some(R::Done(_))) => self.took(),
            // They went already, as by another program of this device.
            (Ask::Open | Ask::Took, Some(R::Error(e))) if e.code == "clip/gone" => {
                self.took();
                self.problem = (ask == Ask::Open).then_some(e);
            }
            (Ask::Send(n), Some(R::ClipSendMedia(_))) => self.sendings.retain(|s| s.number != n),
            (Ask::Send(n), other) => {
                let why = if let Some(R::Error(e)) = other { e } else { bug() };
                self.sendings.iter_mut().filter(|s| s.number == n).for_each(|s| s.problem = Some(why.clone()));
            }
            (_, other) => {
                self.problem = Some(if let Some(R::Error(e)) = other { e } else { bug() });
                if ask == Ask::Open {
                    self.opened = None;
                }
            }
        }
        Vec::new()
    }

    fn listed(&mut self, l: api::ClipFilesResult) {
        let (came, moved) = std::mem::take(&mut self.since);
        self.came.retain(|f| came.contains(&f.id) && !l.files.iter().any(|old| old.id == f.id));
        self.came.splice(..0, l.files);
        if !moved {
            self.moving = l.moving;
        }
    }

    /// The open files wait here no longer.
    fn took(&mut self) {
        if let Some((id, _)) = self.opened.take() {
            self.came.retain(|f| f.id != id);
        }
    }

    pub fn event(&mut self, e: E) {
        match e {
            E::ClipFilesArrived(f) => {
                self.came.retain(|old| old.id != f.id);
                self.moving.retain(|m| m.id != f.id);
                self.since.0.push(f.id.clone());
                self.came.push(f);
            }
            E::ClipFilesMoving(m) => (self.moving, self.since.1) = (m.moving, true),
            _ => {}
        }
    }

    pub fn gone(&mut self) -> Asks {
        (self.gone, self.asked) = (true, None);
        // Nobody knows what became of these: the person sends them again.
        for s in self.sendings.iter_mut().filter(|s| s.problem.is_none()) {
            s.problem = Some(problem("host/unreachable", "The engine went away while the files were on their way."));
        }
        self.moving.clear();
        if self.opened.as_ref().is_some_and(|(_, parts)| parts.is_none()) {
            self.opened = None;
        }
        Vec::new()
    }

    pub fn back(&mut self) -> Asks {
        (self.gone, self.since) = (false, Default::default());
        list()
    }

    fn buttons(&self) -> Vec<Button> {
        let free = !self.gone && self.asked.is_none();
        let mut out = Vec::new();
        let mut add = |name: &str, can| out.push(Button { name: name.into(), can, confirm: false });
        if let Some((_, parts)) = &self.opened {
            if let Some(parts) = parts {
                add(name::SAVED, free);
                if pictures(parts) {
                    add(name::PHOTOS, free);
                }
                add(name::SHARE, free);
                add(name::DELETE, free);
            }
            // While the engine opens or erases them there is nothing to close.
            add(name::CLOSE, self.asked.is_none());
        } else if !self.came.is_empty() {
            add(name::OPEN, free);
        }
        if self.sendings.iter().any(|s| s.problem.is_some()) {
            add(name::SEND_AGAIN, !self.gone);
            add(name::DROP, true);
        }
        add(name::SEND, !self.gone);
        out
    }

    /// What goes to other devices, the sendings of this screen first. The
    /// engine names no sending of theirs: one is found by its device and size.
    fn going(&self) -> Vec<Going> {
        let mut moving: Vec<_> = self.moving.iter().filter(|m| !m.incoming).collect();
        let mut out = Vec::new();
        for s in &self.sendings {
            let sum = sum(&s.files.parts);
            let to = |m: &&api::FilesMoving| m.device.as_ref().is_some_and(|d| d.id == s.device.id);
            let at = if s.problem.is_some() {
                None
            } else {
                // The same content twice counts once there.
                let same = moving.iter().position(|m| to(m) && m.total == sum.size);
                same.or_else(|| moving.iter().position(|m| to(m) && m.total < sum.size))
            };
            let (done, total) = at.map(|i| moving.remove(i)).map_or((0, 0), |m| (m.done, m.total));
            out.push(Going {
                number: s.number,
                lot: s.files.lot.clone(),
                device: Some(s.device.clone()),
                sum: Some(sum),
                done,
                total,
                problem: s.problem.clone(),
            });
        }
        out.extend(moving.into_iter().map(|m| Going {
            device: m.device.clone(),
            done: m.done,
            total: m.total,
            ..Default::default()
        }));
        out
    }

    /// The screen, when it is another one than the app has.
    pub fn shown(&mut self) -> Option<api::Screen> {
        let came = self.came.iter().map(|f| Came {
            id: f.id.clone(),
            origin: f.origin.clone(),
            sum: Some(sum(&f.parts)),
            time_ms: f.time_ms,
        });
        let content = api::FilesScreen {
            came: came.collect(),
            coming: self.moving.iter().filter(|m| m.incoming).cloned().collect(),
            going: self.going(),
            opened: self
                .opened
                .as_ref()
                .and_then(|(id, parts)| parts.as_ref().map(|parts| Opened { id: id.clone(), parts: parts.clone() })),
        };
        let wait = if self.gone { Some(What::Engine) } else { self.asked.map(|_| What::Moment) };
        let mut screen = api::Screen {
            name: names::FL.into(),
            version: self.version,
            buttons: self.buttons(),
            problem: self.problem.clone(),
            wait: wait.map(|w| screen::Wait { what: w as i32 }),
            now: String::new(),
            content: Some(Content::Files(content)),
        };
        if self.drawn.as_ref() == Some(&screen) {
            return None;
        }
        self.version += 1;
        screen.version = self.version;
        self.drawn = Some(screen.clone());
        Some(screen)
    }
}

fn list() -> Asks {
    vec![(Ask::List, Op::ClipFiles(api::ClipFiles {}))]
}

fn request(s: &Sending) -> (Ask, Op) {
    let (parts, device) = (s.files.parts.clone(), s.device.id.clone());
    (Ask::Send(s.number), Op::ClipSendMedia(api::ClipSendMedia { parts, device, ..Default::default() }))
}

/// Takes the bytes out of the parts: files go by where they lie.
pub fn only_files(files: &mut api::ScreenFiles) {
    files.parts.iter_mut().for_each(|p| p.data.zeroize());
    files.parts.retain(|p| p.dir || !p.file.is_empty());
}

/// What a person reads of `parts`.
pub fn sum(parts: &[api::MediaPart]) -> Sum {
    let mut names: Vec<String> = Vec::new();
    for p in parts {
        let top = p.path.split('/').next().unwrap_or_default();
        if !names.iter().any(|n| n == top) {
            names.push(top.into());
        }
    }
    let files = parts.iter().filter(|p| !p.dir).count().try_into().unwrap_or(u32::MAX);
    Sum { names, files, size: parts.iter().map(|p| p.size).sum() }
}

/// Whether a photo library keeps all of them.
fn pictures(parts: &[api::MediaPart]) -> bool {
    let picture = |p: &api::MediaPart| {
        let ending = p.path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
        !p.dir && !p.path.contains('/') && ending.is_some_and(|e| PICTURES.contains(&e.as_str()))
    };
    !parts.is_empty() && parts.iter().all(picture)
}
