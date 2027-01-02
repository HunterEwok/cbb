// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Links a desktop clipboard to the service.
//!
//! It watches the service's control socket: copies on the desktop go to the
//! service, and the writes the service decides on go to the clipboard, in
//! order. A secret it wrote is given up when it expires, unless the user
//! copied something else meanwhile. A text the group does not carry, such as
//! one over 1 MiB, is not sent. When the service goes away, it connects
//! again with a growing pause; while the service refuses to be watched, as
//! on a device in no group yet, it asks again every REFUSED_WAIT, so the
//! first text after the device joins reaches the clipboard soon.
//!
//! A board that has a target offers it for remote paste: the service sends
//! it the pastes an admin signed for this device (docs/design.md, "Remote
//! paste").

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, mpsc};
use std::time::{Duration, Instant};

use cbb_core::media::MAX_MEDIA;
use cbb_core::refusal;

use super::client::{Client, Said};
use super::media::{self, Copies, Image};
use super::stop::Stop;
use super::{Log, downloads, own};
use crate::control::{self, Header, Message};
use crate::error::{Error, Result};
use crate::fail::{Fail, refuse, refuse_as};
use crate::sys::UnixStream;

/// The most text a clipboard gives the group.
pub const MAX_TEXT: usize = 1 << 20;

/// The most plain text that goes beside a copy's image or formatted text.
pub const MAX_ALT_TEXT: usize = 256 << 10;

/// The largest formatted text a board reads or writes; a larger one goes as
/// its plain text alone.
pub const MAX_HTML: usize = 8 << 20;

/// The largest image a board reads or writes: the largest copy the group
/// carries.
pub const MAX_IMAGE: usize = MAX_MEDIA as usize;

/// What the clipboard holds. The texts are the bytes the program gave,
/// which need not be UTF-8.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub text: Vec<u8>,
    /// A password manager marked it; it is never sent.
    pub secret: bool,
    /// It came from another device of the user by the system itself, as
    /// Universal Clipboard does on a Mac.
    pub remote: bool,
    /// The clipboard's image; text is then its plain-text alternative, if
    /// any.
    pub image: Option<Image>,
    /// The absolute paths of the clipboard's files.
    pub files: Vec<PathBuf>,
    /// The clipboard's formatted text; text is then its plain text.
    pub html: Vec<u8>,
}

// What a clipboard holds does not go to a log: only how much.
impl std::fmt::Debug for Item {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Item")
            .field("text", &self.text.len())
            .field("secret", &self.secret)
            .field("image", &self.image)
            .field("files", &self.files.len())
            .field("html", &self.html.len())
            .finish()
    }
}

impl Item {
    /// A text, a secret or not.
    pub fn text(text: &[u8], secret: bool) -> Item {
        Item { text: text.to_vec(), secret, ..Default::default() }
    }

    /// Whether it is an image, files, or formatted text that goes with its
    /// plain text (formatted).
    pub(crate) fn media(&self) -> bool {
        self.image.is_some() || !self.files.is_empty() || self.formatted()
    }

    /// Whether its formatted text goes to the group: a copy whose plain text
    /// fits as its alternative, and which is no secret. The others go as
    /// their plain text alone.
    pub(crate) fn formatted(&self) -> bool {
        let fits = |b: &[u8], most: usize| !b.is_empty() && b.len() <= most && std::str::from_utf8(b).is_ok();
        !self.secret && fits(&self.html, MAX_HTML) && fits(&self.text, MAX_ALT_TEXT)
    }
}

/// What a board takes and gives besides text.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Takes {
    pub images: bool,
    pub files: bool,
    pub html: bool,
}

/// The cause of a board's error when its display connection is gone; run
/// then returns, so that the caller can open the display again.
#[derive(Debug)]
pub struct Gone(pub String);

impl std::fmt::Display for Gone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Gone {}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
impl Gone {
    /// The error of a board whose display connection ended by why.
    pub fn error(why: impl Into<String>) -> Error {
        Error::with("connector: the display connection is gone", Gone(why.into()))
    }
}

/// A desktop clipboard.
#[cfg_attr(target_os = "macos", allow(dead_code, reason = "a remote paste on a Mac is the app's"))]
pub trait Board: Send + Sync {
    /// What the clipboard holds now; None if nothing. What cannot be read, or
    /// is of a kind that no Item has, is an error.
    fn current(&self) -> Result<Option<Item>>;
    /// Blocks until the clipboard changes, other than by a write here, and
    /// returns what it holds then; None when stop came.
    fn next(&self, stop: &Stop) -> Result<Option<Item>>;
    /// Puts an item into the clipboard: a text, formatted text with its plain
    /// text, an image with its text, if any, or files, as copied in a file
    /// manager; marked as a secret if it is one.
    fn write(&self, it: &Item) -> Result<()>;
    /// Waits until every program's paste gives what the last write put there:
    /// the paste keys may come to the desktop another way, and ahead of it. An
    /// error when the desktop does not say so in time: no key is pressed then.
    fn settled(&self) -> Result<()>;
    /// Empties the clipboard if it still holds what the last write put there.
    fn clear_if_unchanged(&self) -> Result<()>;
    /// Whether the clipboard still holds text from the board's own write.
    fn holds(&self, text: &[u8]) -> bool;
    /// How many times programs asked for what the last write put there; None
    /// where the system does not tell.
    fn reads(&self) -> Option<u32> {
        None
    }
    /// Waits, for a while, until what reads each new text by itself did so, as
    /// a clipboard manager does and GNOME's compositor: a read after the paste
    /// keys is then the program's with the focus.
    fn read_by_itself(&self) {}
    /// What it takes and gives besides text.
    fn takes(&self) -> Takes;
    /// Where the board pastes; None offers nothing, as an X11 board in a
    /// Wayland session, whose windows its keys would not reach.
    fn target(&self) -> Option<&dyn Target>;
    /// Stops once target is there, for a board whose desktop may start it later
    /// than the clipboard.
    fn target_found(&self) -> Option<Stop> {
        None
    }
    /// Ends the board's connection; what waits on it then fails.
    fn close(&self);
}

/// How a remote paste goes in.
#[derive(Clone, Default, Debug)]
#[cfg_attr(
    any(target_os = "macos", windows),
    allow(dead_code, reason = "a remote paste on a Mac is the app's, and Windows always tells of its lock")
)]
pub struct How {
    /// paste (through the clipboard and the paste keys) or type (key by
    /// key).
    pub method: String,
    /// Press Enter after it.
    pub enter: bool,
    /// The text is a secret: it leaves no copy behind.
    pub secret: bool,
    /// The service's grant of this paste's keys, for the uinput helper.
    pub grant: String,
    /// The session's user allowed Enter, so a paste that did not go in may
    /// be typed out line by line.
    pub enter_allowed: bool,
    /// Paste also where nothing tells whether the session is locked.
    pub no_lock_check: bool,
}

/// Puts a paste where the focus is. It checks first that the session is not
/// locked.
pub trait Target {
    /// What it pastes into, as the watch request offers it.
    fn name(&self) -> &'static str;
    /// Puts text where the focus is, then presses Enter if how says so.
    fn inject(&self, text: &str, how: &How, stop: &Stop) -> Result<(), Fail>;
    /// Pastes images or files: lets write put them into the clipboard, which
    /// keeps them as the group's copy they are, then presses the paste keys.
    fn inject_media(&self, write: &mut dyn FnMut() -> Result<()>, how: &How, stop: &Stop) -> Result<(), Fail>;
}

/// What run links.
pub struct Config {
    /// The control socket.
    pub socket: PathBuf,
    pub board: Arc<dyn Board>,
    /// The folder the received files are kept in, a folder for each copy;
    /// None takes no files.
    pub files: Option<PathBuf>,
    /// The folder that takes the files which other devices send to this one;
    /// None leaves them at the service.
    pub downloads: Option<PathBuf>,
    pub log: Log,
}

const MIN_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(30);
const REFUSED_WAIT: Duration = Duration::from_secs(2);

/// How long a secret stays when the service says no time.
const SECRET_TTL: Duration = Duration::from_secs(60);

/// How a connection to the service ended.
enum End {
    /// The service turned the watch request down.
    Refused(Error),
    Broke(Error),
    /// The board has a target now, which the next watch request offers.
    Found,
}

impl From<Error> for End {
    fn from(e: Error) -> End {
        End::Broke(e)
    }
}

/// Links the clipboard to the service until stop, or until the display is
/// gone, which is its error. A secret it wrote is given up when it expires,
/// also when the service connection ended meanwhile, and at once at stop.
pub fn run(cfg: Config, stop: &Stop) -> Result<()> {
    let expiry = Expiry::new(&cfg);
    let copies = match (&cfg.files, cfg.board.takes().files) {
        (Some(root), true) => Some(Copies::new(root, &cfg.log)),
        _ => None,
    };
    let cfg = Arc::new(cfg);
    let log = &cfg.log;
    let mut backoff = MIN_BACKOFF;
    // The last refusal logged, so that a waiting connector logs it once.
    let mut refused = String::new();
    loop {
        let start = Instant::now();
        let end = session(stop, &cfg, &expiry, copies.as_ref());
        if stop.stopped() {
            expiry.now();
            return Ok(());
        }
        if start.elapsed() > MAX_BACKOFF {
            backoff = MIN_BACKOFF;
        }
        let wait = match end {
            End::Found => {
                backoff = MIN_BACKOFF;
                continue;
            }
            End::Broke(e) if e.find::<Gone>().is_some() => {
                expiry.forget();
                return Err(e);
            }
            End::Refused(e) => {
                backoff = MIN_BACKOFF;
                if e.message() != refused {
                    refused = e.message().to_string();
                    log(&cbb_core::said!(
                        "cbb: the service does not take the clipboard yet: {}; asking again every {:?}",
                        e.for_log(),
                        REFUSED_WAIT
                    ));
                }
                REFUSED_WAIT
            }
            End::Broke(e) => {
                refused.clear();
                let wait = backoff;
                log(&cbb_core::said!("cbb: the service connection ended: {}; trying again in {:?}", e.for_log(), wait));
                backoff = (backoff * 2).min(MAX_BACKOFF);
                wait
            }
        };
        if stop.wait(wait) {
            expiry.now();
            return Ok(());
        }
    }
}

/// Gives up a written secret when it expires.
struct Expiry {
    board: Arc<dyn Board>,
    log: Log,
    /// The wait of the secret in the clipboard, whose stop forgets it.
    pending: Mutex<Option<Stop>>,
}

impl Expiry {
    fn new(cfg: &Config) -> Arc<Expiry> {
        Arc::new(Expiry { board: cfg.board.clone(), log: cfg.log.clone(), pending: Mutex::new(None) })
    }

    fn lock(&self) -> MutexGuard<'_, Option<Stop>> {
        self.pending.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Starts the wait for a secret just written.
    fn set(self: &Arc<Expiry>, ttl: Duration) {
        let wait = Stop::new();
        if let Some(old) = self.lock().replace(wait.clone()) {
            old.stop();
        }
        let me = Arc::clone(self);
        std::thread::spawn(move || {
            if !wait.wait(ttl) && me.take(&wait) {
                me.clear();
            }
        });
    }

    /// Takes the wait out, if it is still the clipboard's: of the expiry and
    /// a stop at the same moment, one clears.
    fn take(&self, wait: &Stop) -> bool {
        let mut p = self.lock();
        let mine = p.as_ref().is_some_and(|w| w.same(wait));
        if mine {
            *p = None;
        }
        mine
    }

    /// Forgets the secret: another copy took its place, or the display went.
    fn forget(&self) -> bool {
        match self.lock().take() {
            Some(w) => {
                w.stop();
                true
            }
            None => false,
        }
    }

    /// Gives up a pending secret at once.
    fn now(&self) {
        if self.forget() {
            self.clear();
        }
    }

    fn clear(&self) {
        if let Err(e) = self.board.clear_if_unchanged() {
            (self.log)(&cbb_core::said!("cbb: giving up an expired secret: {}", e.for_log()));
        }
    }
}

/// One connection to the service, as its threads share it.
struct Session {
    cfg: Arc<Config>,
    stop: Stop,
    copies: Option<Arc<Copies>>,
    expiry: Arc<Expiry>,
    out: Mutex<UnixStream>,
    /// The last write that the clipboard had. A copy is reported with it: the
    /// service puts the copy back when an older one of the group, on its way
    /// here meanwhile, goes over it.
    seen: Mutex<u64>, // no AtomicU64, which 32-bit MIPS has not
    /// Orders the writes: a copy's, fetched on the side, with the newer ones.
    order: Mutex<()>,
}

/// Runs one connection to the service. The watch request tells the service
/// what the clipboard holds now, without an event.
fn session(stop: &Stop, cfg: &Arc<Config>, expiry: &Arc<Expiry>, copies: Option<&Arc<Copies>>) -> End {
    let stop = stop.child();
    let found = Arc::new(AtomicBool::new(false));
    let _ends = if cfg.board.target().is_none() { cfg.board.target_found() } else { None }.map(|there| {
        let (found, stop) = (Arc::clone(&found), stop.clone());
        there.on_stop(move || {
            found.store(true, Ordering::SeqCst);
            stop.stop();
        })
    });
    let end = linked(&stop, cfg, expiry, copies);
    if found.load(Ordering::SeqCst) {
        return End::Found;
    }
    match end {
        Ok(end) => End::Broke(end),
        Err(end) => end,
    }
}

fn linked(
    stop: &Stop,
    cfg: &Arc<Config>,
    expiry: &Arc<Expiry>,
    copies: Option<&Arc<Copies>>,
) -> std::result::Result<Error, End> {
    // Stopping it closes the connection, the watch request's wait included:
    // a service that accepts but never answers would otherwise hold run.
    let stop = stop.child();
    let (mut client, _closes) = Client::dial(&cfg.socket, &stop)?;
    let takes = cfg.board.takes();
    let mut watch = Header {
        op: "watch".into(),
        inject: cfg.board.target().map(|t| t.name().to_string()).unwrap_or_default(),
        act: true,
        images: takes.images,
        html: takes.html,
        files: copies.is_some(),
        ..Default::default()
    };
    let mut holds = Vec::new();
    if let Ok(Some(it)) = cfg.board.current()
        && !it.media()
        && let Some(m) = report("clipboard", it)
    {
        watch.kind = m.header.kind;
        watch.via = m.header.via;
        holds = m.payload;
    }
    let first = client.request(&Message::new(watch, holds)).map_err(|e| match e {
        Said::Refused(e) => End::Refused(e),
        Said::Broke(e) => End::Broke(e),
    })?;
    let s = Arc::new(Session {
        cfg: Arc::clone(cfg),
        out: Mutex::new(client.writer()?),
        stop: stop.clone(),
        copies: copies.cloned(),
        expiry: Arc::clone(expiry),
        seen: Mutex::new(first.header.seq),
        order: Mutex::new(()),
    });
    let (tx, ended) = mpsc::channel();
    let watcher = {
        let (s, tx) = (Arc::clone(&s), tx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(s.watch());
        })
    };
    std::thread::spawn(move || {
        let _ = tx.send(s.apply(&mut client));
    });
    let end = ended.recv().unwrap_or_else(|_| Error::msg(cbb_core::en!("the service connection ended")));
    stop.stop();
    // The next connection's watch is the only one that takes the changes.
    let _ = watcher.join();
    Ok(end)
}

/// The message for a clipboard item: a copy, or, for a marked secret, only
/// what the clipboard holds, so the service remembers it. None for a text
/// the group does not carry: empty, larger than MAX_TEXT, or not UTF-8.
pub(super) fn report(op: &str, it: Item) -> Option<Message> {
    if it.text.is_empty() || it.text.len() > MAX_TEXT || std::str::from_utf8(&it.text).is_err() {
        return None;
    }
    let (kind, op) = if it.secret { ("secret", "clipboard") } else { ("text", op) };
    let via = if it.remote { "universal-clipboard" } else { "copy" };
    Some(Message::new(Header { op: op.into(), kind: kind.into(), via: via.into(), ..Default::default() }, it.text))
}

impl Session {
    fn send(&self, m: &Message) -> Result<()> {
        control::write(&mut *self.out.lock().unwrap_or_else(|e| e.into_inner()), m)
    }

    fn log(&self, line: &str) {
        (self.cfg.log)(line);
    }

    /// Reports clipboard changes to the service until the connection or the
    /// display ends, and returns why it ended. An image or files go on the
    /// side, and a newer copy stops them.
    fn watch(self: &Arc<Session>) -> Error {
        let mut media: Option<Stop> = None;
        let end = loop {
            let it = match self.cfg.board.next(&self.stop) {
                Ok(Some(it)) => it,
                Ok(None) if self.stop.stopped() => break stopped(),
                Ok(None) => continue,
                Err(e) => break e,
            };
            if let Some(m) = media.take() {
                m.stop();
            }
            if it.media() {
                if it.secret {
                    continue; // it stays on this computer
                }
                let stop = self.stop.child();
                media = Some(stop.clone());
                let (me, seen) = (Arc::clone(self), self.seen());
                std::thread::spawn(move || me.send_media(&it, seen, &stop));
                continue;
            }
            let bytes = it.text.len();
            let Some(mut m) = report("copied", it) else {
                if bytes > 0 {
                    self.log(&cbb_core::said!(
                        "cbb: a copy of {} bytes is not synced: larger than 1 MiB, or not UTF-8 text",
                        bytes
                    ));
                }
                continue;
            };
            if m.header.op == "copied" {
                m.header.seq = self.seen();
            }
            if let Err(e) = self.send(&m) {
                break e;
            }
        };
        if let Some(m) = media {
            m.stop();
        }
        end
    }

    fn seen(&self) -> u64 {
        *self.seen.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn send_media(&self, it: &Item, seen: u64, stop: &Stop) {
        let Err(e) = media::send(&self.cfg.socket, it, seen, stop, &self.cfg.log) else { return };
        if stop.stopped() {
            return;
        }
        let what = if it.formatted() {
            "a copied formatted text"
        } else if it.image.is_none() {
            "copied files"
        } else {
            "a copied image"
        };
        self.log(&cbb_core::said!("cbb: {} not synced: {}", what, e.for_log()));
    }

    /// Writes what the service sends into the clipboard, in order, and sets
    /// the expiry of a secret; it hands remote pastes to the target, one at a
    /// time, and answers each. An image is fetched on the side, and written
    /// only if no newer write came meanwhile. It returns why it ended.
    fn apply(self: &Arc<Session>, client: &mut Client) -> Error {
        let saver = downloads::Saver::start(
            self.cfg.socket.clone(),
            self.cfg.downloads.clone(),
            self.stop.clone(),
            self.cfg.log.clone(),
        );
        let mut media: Option<Stop> = None;
        let mut last = 0;
        loop {
            let m = match client.receive() {
                Ok(m) => m,
                Err(_) if self.stop.stopped() => return stopped(),
                Err(e) => return e.into(),
            };
            let answer = match m.header.op.as_str() {
                "inject" if m.header.kind == "media" => {
                    let _order = self.order.lock().unwrap_or_else(|e| e.into_inner());
                    self.inject_media(&m)
                }
                "inject" => self.inject(&m),
                "act" => self.act(&m),
                "files" => {
                    saver.look();
                    continue;
                }
                "write" if m.header.seq > last => {
                    last = m.header.seq;
                    if let Some(old) = media.take() {
                        old.stop();
                    }
                    if m.header.kind == "media" {
                        let stop = self.stop.child();
                        media = Some(stop.clone());
                        let me = Arc::clone(self);
                        std::thread::spawn(move || me.write_media(&m, &stop));
                    } else {
                        self.write_text(&m);
                    }
                    continue;
                }
                _ => continue,
            };
            if let Err(e) = self.send(&answer) {
                return e;
            }
        }
    }

    fn write_text(&self, m: &Message) {
        let secret = m.header.kind == "secret";
        let res = {
            let _order = self.order.lock().unwrap_or_else(|e| e.into_inner());
            let res = self.cfg.board.write(&Item::text(&m.payload, secret));
            *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = m.header.seq;
            res
        };
        if let Err(e) = res {
            self.log(&cbb_core::said!("cbb: writing the clipboard: {}", e.for_log()));
            return;
        }
        if secret {
            let ttl = u64::try_from(m.header.ttl_ms).ok().filter(|t| *t > 0).map(Duration::from_millis);
            self.expiry.set(ttl.unwrap_or(SECRET_TTL));
        } else {
            self.expiry.forget();
        }
    }

    /// Fetches the group's copy that the write m is of and writes it, or its
    /// plain text when it cannot be had.
    fn write_media(&self, m: &Message, stop: &Stop) {
        let got = media::fetch(&self.cfg.socket, self.copies.as_deref(), "", stop);
        let _order = self.order.lock().unwrap_or_else(|e| e.into_inner());
        if stop.stopped() {
            return; // a newer write came
        }
        let board = &*self.cfg.board;
        let mut res = got.map_err(|e| e.context("fetching it")).and_then(|g| g.write(board));
        if let Err(e) = &res {
            self.log(&cbb_core::said!("cbb: the group's copy of images, files or formatted text: {}", e.for_log()));
            if !m.payload.is_empty() {
                res = board.write(&Item::text(&m.payload, false)); // its plain-text alternative instead
                if let Err(e) = &res {
                    self.log(&cbb_core::said!("cbb: writing the clipboard: {}", e.for_log()));
                }
            }
        }
        *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = m.header.seq;
        if res.is_ok() {
            self.expiry.forget();
        }
    }

    /// Carries out an inject and makes its answer.
    fn inject(&self, m: &Message) -> Message {
        let Some(target) = self.cfg.board.target() else {
            return answer(m, "injected", "", refuse("this watcher does not paste"));
        };
        let res = match std::str::from_utf8(&m.payload) {
            Ok(text) => consented(m, true).and_then(|how| target.inject(text, &how, &self.stop)),
            Err(_) => refuse("the text is not UTF-8"),
        };
        if let Err(Fail::Failed(e)) = &res {
            self.log(&cbb_core::said!("cbb: a remote paste failed: {}", e.for_log()));
        }
        answer(m, "injected", &format!("the {} target could not paste", target.name()), res)
    }

    /// Carries out a remote paste of the group's copy of images or files that
    /// m names: it fetches the copy, and the target writes it into the
    /// clipboard and presses the paste keys.
    fn inject_media(&self, m: &Message) -> Message {
        let Some(target) = self.cfg.board.target() else {
            let res = refuse("this paste target pastes only text, not images or files");
            return answer(m, "injected", "", res);
        };
        let id = String::from_utf8_lossy(&m.payload);
        let mut write = || {
            media::fetch(&self.cfg.socket, self.copies.as_deref(), &id, &self.stop)
                .map_err(|e| e.context("fetching the copy"))?
                .write(&*self.cfg.board)
        };
        let res = consented(m, false).and_then(|how| target.inject_media(&mut write, &how, &self.stop));
        if let Err(Fail::Failed(e)) = &res {
            self.log(&cbb_core::said!("cbb: a remote paste of images or files failed: {}", e.for_log()));
        }
        let failed = format!("the {} target could not paste the images or files", target.name());
        answer(m, "injected", &failed, res)
    }

    /// Runs a quick action, the system's or the user's own command, and makes
    /// its answer.
    fn act(&self, m: &Message) -> Message {
        let h = &m.header;
        let res = if h.command.is_empty() {
            super::system::preset(&h.name)
        } else {
            own::allowed(&h.name, &h.command).and_then(|()| Ok(own::run(&h.command, &self.stop)?))
        };
        if let Err(Fail::Failed(e)) = &res {
            self.log(&cbb_core::said!("cbb: the action {} failed: {}", h.name, e.for_log()));
        }
        answer(m, "acted", &format!("the session could not run {}", h.name), res)
    }
}

fn stopped() -> Error {
    Error::msg(cbb_core::en!("the agent stops"))
}

/// The answer op to m. A refusal's reason is for the sender as it is; a
/// failure is the text failed, with its cause in the detail.
fn answer(m: &Message, op: &str, failed: &str, res: Result<(), Fail>) -> Message {
    let mut h = Header { op: op.into(), seq: m.header.seq, ..Default::default() };
    match res {
        Ok(()) => {}
        Err(Fail::Refused { why, reason }) => {
            h.error = reason;
            h.why = why.into();
            h.refused = true;
        }
        Err(Fail::Failed(e)) => {
            h.error = failed.into();
            h.detail = e.for_log();
        }
    }
    Message::new(h, Vec::new())
}

/// Checks an inject against what the session's user allows as that user
/// (actions::PASTE_CONSENT_FILE), beyond the service's switches: Enter, and
/// with typing a line break, which presses Return, only when the user
/// allowed Enter; pasting where nothing tells whether the session is locked
/// only when the user allowed that too. It returns how the paste may go in.
fn consented(m: &Message, text: bool) -> Result<How, Fail> {
    let h = &m.header;
    let Some(dir) = crate::actions::own_settings_dir() else {
        return refuse("this session cannot find its user's settings");
    };
    let c = match crate::actions::paste_consent(&dir) {
        Ok(c) => c,
        Err(e) => {
            return refuse(format!("this session cannot read its user's consent to remote paste: {}", e.message()));
        }
    };
    let line_break = text && h.method == "type" && m.payload.iter().any(|b| matches!(b, b'\r' | b'\n'));
    if (h.enter || line_break) && !c.enter {
        return refuse_as(
            refusal::ENTER_OFF,
            "this session presses Enter only when its user allowed it as this user (cbb paste-receive on -enter)",
        );
    }
    Ok(How {
        method: h.method.clone(),
        enter: h.enter,
        secret: h.kind == "secret",
        grant: h.keys.clone(),
        enter_allowed: c.enter,
        no_lock_check: h.no_lock_check && c.no_lock_check,
    })
}
