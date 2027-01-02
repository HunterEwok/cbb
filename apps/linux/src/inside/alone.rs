// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the service and its helper do on a computer that has them, around the
//! engine inside the app: the clipboard, the news of the network and the
//! sleep, and the posts of the bug reports (docs/api.md, "The engine inside
//! the app"). It runs on the window's thread.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use cbb_desk::api::{
    self, AppState, ClipMedia, ClipSend, ClipSendMedia, ClipTook, Copy, CopyKind, EngineBugReport, Event,
    HostAbilities, HostBugOutbox, HostBugSent, HostNetwork, HostPause, HostResume, MediaPart, Request, Response,
    Standing, event, request::Op, response::Result as R,
};
use cbb_desk::engine::{Engine, Failure, Says, ask, tell};
use cbb_desk::log::Log;
use cbb_desk::{Later, aside};
use futures_channel::mpsc;
use gtk::glib;

/// More than that of a picture or a formatting goes to the engine by a file.
const INLINE: usize = 1 << 20;
const HTML: &str = "text/html";

/// What the clipboard of the system holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub text: String,
    /// The formatting of the text.
    pub html: String,
    /// The bytes of a picture and their type.
    pub image: Option<(Vec<u8>, String)>,
    /// Marked as one: other programs keep it out of their history.
    pub secret: bool,
}

/// What the system gives to an engine without a service.
pub trait Around {
    /// Nothing when the clipboard holds nothing of what goes to the group.
    fn read(&self) -> Later<Option<Item>>;

    fn write(&self, item: Item);

    /// Empties the clipboard, if it still holds what this app wrote last.
    fn clear_if_unchanged(&self);

    fn has_camera(&self) -> bool;

    /// A new folder for the files of one copy; the caller removes it.
    fn new_folder(&self) -> std::io::Result<PathBuf>;

    /// The model of the computer and the build of the app, for a bug report.
    fn model(&self) -> String;

    fn version(&self) -> String;

    /// Posts a bug report and gives the answer.
    fn post(&self, url: String, body: Vec<u8>) -> Later<Result<Vec<u8>, String>>;
}

#[derive(Clone)]
pub struct Alone(Rc<Inside>);

struct Inside {
    inner: Rc<dyn Engine>,
    around: Rc<dyn Around>,
    log: Rc<Log>,
    /// One piece of work with the clipboard at a time, and one with the posts.
    board: futures_util::lock::Mutex<()>,
    posts: futures_util::lock::Mutex<()>,
    standing: RefCell<Standing>,
    in_group: Cell<bool>,
    /// The place in the group's order of the copy that the clipboard has.
    place: Cell<u64>,
    /// The time of the secret in the clipboard; it goes with this.
    expiry: RefCell<Option<glib::JoinHandle<()>>>,
}

impl Engine for Alone {
    fn call(&self, request: Request) -> Later<Result<Response, Failure>> {
        let this = self.clone();
        let (reads, allows) = match &request.op {
            Some(Op::StateGet(_)) => (true, false),
            Some(Op::EngineBugAnswer(a)) => (false, a.allow),
            _ => (false, false),
        };
        Box::pin(async move {
            let answer = this.0.inner.call(request).await?;
            if let (true, Some(R::State(state))) = (reads, &answer.result) {
                this.stands(state);
            }
            if allows {
                this.does("the bug report", |this| this.post_bugs());
            }
            Ok(answer)
        })
    }

    fn start(&self, says: Box<dyn Fn(Says) + Send + Sync>) {
        let (send, mut said) = mpsc::unbounded();
        self.0.inner.start(Box::new(move |it| {
            _ = send.unbounded_send(match &it {
                Says::Back => None,
                Says::Came(event) => Some(event.clone()),
                Says::Gone(_) => return says(it),
            });
            says(it);
        }));
        let this = self.clone();
        glib::spawn_future_local(async move {
            while let Ok(what) = said.recv().await {
                match what {
                    None => this.does("the start", |this| this.begin()),
                    Some(event) => this.came(*event),
                }
            }
        });
    }
}

impl Alone {
    pub fn new(inner: Rc<dyn Engine>, around: Rc<dyn Around>, log: Rc<Log>) -> Alone {
        Alone(Rc::new(Inside {
            inner,
            around,
            log,
            board: Default::default(),
            posts: Default::default(),
            standing: RefCell::default(),
            in_group: Cell::default(),
            place: Cell::default(),
            expiry: RefCell::default(),
        }))
    }

    /// Runs it by itself. What goes wrong is no answer to the person, so the log has it.
    fn does<F: Future<Output = Result<(), Failure>> + 'static>(
        &self,
        what: &'static str,
        work: impl FnOnce(Alone) -> F,
    ) {
        let (log, work) = (self.0.log.clone(), work(self.clone()));
        glib::spawn_future_local(async move {
            if let Err(e) = work.await {
                log.write(&format!("{what}: {e}"));
            }
        });
    }

    async fn says(&self, op: Op) -> Result<R, Failure> {
        ask(&*self.0.inner, op).await
    }

    async fn begin(self) -> Result<(), Failure> {
        self.says(Op::HostAbilities(HostAbilities { camera: self.0.around.has_camera(), ..HostAbilities::default() }))
            .await?;
        self.post_bugs().await
    }

    fn came(&self, event: Event) {
        match event.event {
            Some(event::Event::ClipArrived(copy)) => self.does("a copy that came", |this| this.arrived(copy)),
            Some(event::Event::ClipStanding(standing)) => _ = self.0.standing.replace(standing),
            Some(event::Event::StateChanged(state)) => self.stands(&state),
            Some(event::Event::EngineBug(bug)) => self.does("the bug report", |this| this.report(bug)),
            _ => {}
        }
    }

    fn stands(&self, state: &AppState) {
        let in_group = state.engine.as_ref().is_some_and(|e| !e.group.is_empty());
        if in_group && !self.0.in_group.replace(in_group) {
            // A group that opens, at the start or later, sleeps until the app says that it is there.
            self.sleeps(false);
        }
        self.0.in_group.set(in_group);
        if let Some(standing) = &state.standing {
            self.0.standing.replace(standing.clone());
        }
    }

    // MARK: The clipboard

    /// A person or a program copied something.
    pub fn copied(&self) {
        self.does("a copy", |this| this.send());
    }

    async fn send(self) -> Result<(), Failure> {
        if !self.0.in_group.get() || self.0.standing.borrow().sync_off {
            return Ok(());
        }
        let _one = self.0.board.lock().await;
        // What a password manager marked stays on this computer.
        let Some(item) = self.0.around.read().await.filter(|item| !item.secret) else { return Ok(()) };
        self.forget();
        let (kind, bytes, path) = match item.image {
            Some((bytes, kind)) => {
                let path = format!("image.{}", kind.rsplit('/').next().unwrap_or_default());
                (kind, bytes, path)
            }
            None if item.text.is_empty() => return Ok(()),
            None if item.html.is_empty() => {
                let sent = self.says(Op::ClipSend(ClipSend { text: item.text, ..ClipSend::default() })).await?;
                if let R::ClipSend(sent) = sent {
                    self.has(sent.copy.as_ref());
                }
                return Ok(());
            }
            None => (HTML.to_owned(), item.html.into_bytes(), String::new()),
        };
        let mut part = MediaPart { r#type: kind, path, size: bytes.len() as u64, ..MediaPart::default() };
        let mut folder = None;
        if bytes.len() <= INLINE {
            part.data = bytes;
        } else {
            let new = self.0.around.new_folder().map_err(no_folder)?;
            let file = new.join("copy");
            folder = Some(new);
            part.file = file.to_string_lossy().into_owned();
            aside(move || std::fs::write(file, bytes)).await.map_err(no_folder)?;
        }
        let media = ClipSendMedia { text: item.text, parts: vec![part], ..ClipSendMedia::default() };
        let sent = self.says(Op::ClipSendMedia(media)).await;
        self.drops(folder.as_deref());
        if let R::ClipSendMedia(sent) = sent? {
            self.has(sent.copy.as_ref());
        }
        Ok(())
    }

    /// The clipboard has this copy of the group.
    fn has(&self, copy: Option<&Copy>) {
        self.0.place.set(self.0.place.get().max(copy.map_or(0, |c| c.place)));
    }

    async fn arrived(self, copy: Copy) -> Result<(), Failure> {
        let hidden = matches!(copy.kind(), CopyKind::Files | CopyKind::SecretHidden);
        if copy.unread || hidden || self.0.standing.borrow().sync_off {
            return Ok(());
        }
        let _one = self.0.board.lock().await;
        if copy.place != 0 && copy.place < self.0.place.get() {
            // The clipboard has a newer one already.
            return Ok(());
        }
        let secret = copy.kind() == CopyKind::Secret;
        let item = if copy.media.is_empty() {
            Item { text: copy.text.clone(), secret, ..Item::default() }
        } else {
            match self.fetched(&copy).await {
                Some(item) => item,
                None => return Ok(()),
            }
        };
        self.has(Some(&copy));
        self.forget();
        self.0.around.write(item);
        if secret {
            // It leaves the clipboard when its time in the group ends.
            let lives = if copy.ttl_ms == 0 { 60_000 } else { copy.ttl_ms };
            let left = Duration::from_millis(lives.saturating_sub(copy.age_ms).max(1000));
            let around = self.0.around.clone();
            self.0.expiry.replace(Some(glib::spawn_future_local(async move {
                glib::timeout_future(left).await;
                around.clear_if_unchanged();
            })));
        }
        self.says(Op::ClipTook(ClipTook { copy: copy.id })).await?;
        Ok(())
    }

    fn forget(&self) {
        if let Some(expiry) = self.0.expiry.take() {
            expiry.abort();
        }
    }

    /// The picture or the formatting of a copy; its text alone when they do not come.
    async fn fetched(&self, copy: &Copy) -> Option<Item> {
        let plain = || Item { text: copy.text.clone(), ..Item::default() };
        let got = match self.0.around.new_folder() {
            Ok(folder) => {
                let got = self.parts(copy, &folder).await;
                self.drops(Some(&folder));
                got
            }
            Err(e) => Err(no_folder(e)),
        };
        match got {
            Ok(Some((kind, bytes))) if kind == HTML => {
                return Some(Item { html: String::from_utf8_lossy(&bytes).into_owned(), ..plain() });
            }
            Ok(Some((kind, bytes))) => return Some(Item { image: Some((bytes, kind)), ..plain() }),
            Ok(None) => {}
            Err(e) => self.0.log.write(&format!("the picture or the formatting of a copy: {e}")),
        }
        (!copy.text.is_empty()).then(plain)
    }

    async fn parts(&self, copy: &Copy, folder: &Path) -> Result<Option<(String, Vec<u8>)>, Failure> {
        let into = folder.join("parts").to_string_lossy().into_owned();
        let got = self.says(Op::ClipMedia(ClipMedia { copy: copy.id.clone(), into, ..ClipMedia::default() })).await?;
        let R::ClipMedia(got) = got else { return Err(Failure::other_answer("clip.media")) };
        let image = got.parts.iter().find(|p| p.r#type.starts_with("image/"));
        let Some(part) = image.or_else(|| got.parts.iter().find(|p| p.r#type == HTML)) else { return Ok(None) };
        let (kind, file) = (part.r#type.clone(), part.file.clone());
        if file.is_empty() {
            return Ok(Some((kind, part.data.clone())));
        }
        let bytes = aside(move || std::fs::read(file)).await.map_err(no_folder)?;
        Ok(Some((kind, bytes)))
    }

    fn drops(&self, folder: Option<&Path>) {
        if let Some(Err(e)) = folder.map(std::fs::remove_dir_all) {
            self.0.log.write(&format!("a folder of the app stays: {e}"));
        }
    }

    // MARK: What the system says

    /// The computer goes to sleep, or woke.
    pub fn sleeps(&self, now: bool) {
        if !self.0.in_group.get() {
            return;
        }
        let op = if now { Op::HostPause(HostPause {}) } else { Op::HostResume(HostResume {}) };
        self.does("the sleep", |this| async move { this.says(op).await.map(|_| ()) });
    }

    /// Another network, or other addresses.
    pub fn network_changed(&self) {
        self.does("another network", |this| async move {
            this.says(Op::HostNetwork(HostNetwork {})).await?;
            this.post_bugs().await
        });
    }

    // MARK: The bug reports

    async fn report(self, bug: api::Error) -> Result<(), Failure> {
        self.0.log.write(&format!("the engine broke: {}", tell(&bug)));
        let (build, model) = (self.0.around.version(), self.0.around.model());
        let arch = std::env::consts::ARCH.to_owned();
        let (kind, app, names) = ("panic".to_owned(), "tray".to_owned(), Vec::new());
        let report = EngineBugReport { kind, error: Some(bug), app, build, model, arch, names };
        self.says(Op::EngineBugReport(report)).await?;
        self.post_bugs().await
    }

    /// Posts the reports that the person allowed; one that does not go waits for the next time.
    async fn post_bugs(self) -> Result<(), Failure> {
        let _one = self.0.posts.lock().await;
        let R::HostBugOutbox(out) = self.says(Op::HostBugOutbox(HostBugOutbox {})).await? else {
            return Err(Failure::other_answer("host.bug.outbox"));
        };
        for post in out.posts {
            let answer = self.0.around.post(post.url, post.body).await;
            if let Err(e) = &answer {
                self.0.log.write(&format!("a bug report did not go: {e}"));
            }
            let (ok, fixed_in) = (answer.is_ok(), fixed_in(&answer.unwrap_or_default()));
            self.says(Op::HostBugSent(HostBugSent { fingerprint: post.fingerprint, ok, fixed_in })).await?;
        }
        Ok(())
    }
}

/// The release that the server names as the one with the fix.
fn fixed_in(answer: &[u8]) -> String {
    let answer: serde_json::Value = serde_json::from_slice(answer).unwrap_or_default();
    answer.get("fixed_in").and_then(|v| v.as_str()).unwrap_or_default().to_owned()
}

fn no_folder(e: std::io::Error) -> Failure {
    Failure::Said(String::new(), format!("a folder of the app: {e}"))
}

#[cfg(test)]
mod tests;
