// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste on GNOME and KDE (docs/design.md, "Remote paste"): their
//! compositors give no client a virtual keyboard, so the keys go through the
//! RemoteDesktop portal, which hands out an ei connection to the compositor.
//! The device's user allows it once in the portal's dialog; the restore token
//! that the portal returns keeps the consent, so later sessions start without
//! asking. The keys follow the user's layout, so the portal only pastes
//! (Shift+Insert after the clipboard write) and presses Enter: both are the
//! same key on every layout.

use std::os::fd::OwnedFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use cbb_core::refusal;

use super::{Keyboard, ei};
use crate::agent::Log;
use crate::agent::stop::Stop;
use crate::dbus::{Bus, Object, Refused, Value};
use crate::error::{Context, Error, Result};
use crate::fail::{Fail, refuse_as};
use crate::uinput::{Key, PASTE, RETURN};

const BUS: &str = "org.freedesktop.portal.Desktop";
const PORTAL: Object =
    Object { bus: BUS, path: "/org/freedesktop/portal/desktop", interface: "org.freedesktop.portal.RemoteDesktop" };
const PROPERTIES: Object = Object { interface: "org.freedesktop.DBus.Properties", ..PORTAL };

/// The device type of a keyboard, and a consent that lasts until the user
/// revokes it.
const KEYBOARD: u32 = 1;
const UNTIL_REVOKED: u32 = 2;

/// The first version that hands out ei connections.
const WITH_EI: u32 = 2;

/// How long a paste waits for the session before it tells the sender that
/// the device's user is asked; longer when the restore token stands for their
/// yes, so that most likely nobody is asked.
const ANSWER: Duration = Duration::from_secs(2);
const ALLOWED: Duration = Duration::from_secs(4);
/// How long the portal has to end a session.
const END: Duration = Duration::from_secs(1);
/// How long the portal has for a call, which should answer at once.
const CALL: Duration = Duration::from_secs(25);
/// How long the clipboard waits for the portal to say its version: at sign-in
/// the desktop starts it beside the agent, and it may take minutes.
const AT_ONCE: Duration = Duration::from_secs(1);
/// How long until a portal that did not answer is asked again, twice as long
/// each time.
const AGAIN: Duration = Duration::from_secs(5);
const AGAIN_MOST: Duration = Duration::from_secs(300);
/// How long the user has in the dialog.
const DIALOG: Duration = Duration::from_secs(600);
/// How long the compositor has to give a keyboard.
const EI: Duration = Duration::from_secs(5);

const TOKEN_FILE: &str = "portal-restore-token";

/// A RemoteDesktop session's keyboard, set up at the first paste. Whether the
/// desktop has such a portal shows only once it runs.
pub struct Portal(Arc<Inner>);

struct Inner {
    log: Log,
    /// The directory of the restore token.
    state: Option<PathBuf>,
    bus: OnceLock<Arc<Bus>>,
    /// Stops once the portal is there, and hands out ei connections.
    found: Stop,
    /// Stops when the agent needs the portal no more.
    over: Stop,
    now: Mutex<Now>,
    told: Condvar,
}

#[derive(Default)]
struct Now {
    /// The portal was asked once, whatever it said.
    asked: bool,
    session: Option<Arc<Session>>,
    starting: bool,
    /// The user said no in the dialog.
    declined: bool,
    /// Why the last start failed.
    failed: Option<String>,
}

/// A session of the portal: its object, and its keyboard.
struct Session {
    path: String,
    keyboard: ei::Keyboard,
}

/// A portal of before the version that hands out ei connections.
#[derive(Debug)]
struct Old(u32);

impl std::fmt::Display for Old {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "version {}, not {WITH_EI}", self.0)
    }
}

impl std::error::Error for Old {}

/// How a start ended without a keyboard.
enum No {
    Declined,
    Failed(Error),
}

impl From<Error> for No {
    fn from(e: Error) -> No {
        No::Failed(e)
    }
}

/// The user's directory for cbb's own files.
fn state_dir() -> Option<PathBuf> {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    Some(set("XDG_STATE_HOME").or_else(|| Some(set("HOME")?.join(".local/state")))?.join("cbb"))
}

/// A handle token, unique in this process.
fn token() -> String {
    static LAST: AtomicU32 = AtomicU32::new(0);
    format!("cbb{}_{}", std::process::id(), LAST.fetch_add(1, Ordering::Relaxed) + 1)
}

impl Portal {
    /// The portal's keyboard, which is there once the session has a
    /// RemoteDesktop portal that hands out ei connections.
    pub fn open(log: &Log) -> Portal {
        let inner = Arc::new(Inner {
            log: Arc::clone(log),
            state: state_dir(),
            bus: OnceLock::new(),
            found: Stop::new(),
            over: Stop::new(),
            now: Mutex::default(),
            told: Condvar::new(),
        });
        let me = Arc::clone(&inner);
        std::thread::spawn(move || me.look());
        let until = Instant::now() + AT_ONCE;
        let mut now = inner.lock();
        while !now.asked {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            now = inner.told.wait_timeout(now, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        drop(now);
        Portal(inner)
    }

    /// Presses the keys on the session's keyboard, which ready made.
    fn press(&self, keys: &[Key]) -> Result<(), Fail> {
        let Some(s) = self.0.lock().session.clone() else {
            return Err(Error::msg(cbb_core::en!("the RemoteDesktop session ended")).into());
        };
        s.keyboard.press(keys).inspect_err(|e| {
            // The next paste starts a new session.
            self.0.lock().session.take_if(|now| Arc::ptr_eq(now, &s));
            self.0.end(&s, &e.for_log());
        })?;
        Ok(())
    }
}

impl Drop for Portal {
    fn drop(&mut self) {
        self.close();
    }
}

impl Keyboard for Portal {
    fn there(&self) -> bool {
        self.0.found.stopped()
    }

    fn found(&self) -> Option<Stop> {
        Some(self.0.found.clone())
    }

    /// Starts the session if none runs: the desktop ends it when the screen
    /// locks, which must not cost the next paste. When the start needs the user's answer
    /// in the portal's dialog, it refuses meanwhile, so that the sender knows
    /// to paste again once they allowed it.
    fn ready(&self) -> Result<(), Fail> {
        const DECLINED: &str = "the user of this desktop declined remote paste in the dialog";
        let mut now = self.0.lock();
        if now.declined {
            return refuse_as(refusal::PASTE_DECLINED, format!("{DECLINED}; it asks again after they sign in again"));
        }
        let old = now.session.take_if(|s| s.keyboard.gone().is_some());
        if now.session.is_none() && !now.starting {
            now.starting = true;
            let me = Arc::clone(&self.0);
            std::thread::spawn(move || {
                if let Some(old) = old {
                    me.end(&old, &old.keyboard.gone().unwrap_or_default());
                }
                me.start();
            });
        }
        let allowed = self.0.restore_token().is_some();
        let until = Instant::now() + if allowed { ALLOWED } else { ANSWER };
        while now.starting {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return refuse_as(
                    refusal::PASTE_ASKED,
                    "this desktop asks its user once to allow remote paste, in a dialog on the device; paste again after they allow it",
                );
            }
            now = self.0.told.wait_timeout(now, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        if now.declined {
            return refuse_as(refusal::PASTE_DECLINED, DECLINED);
        }
        if now.session.is_none() {
            let why = now.failed.clone().unwrap_or_default();
            return Err(Error::msg(cbb_core::en!("starting the RemoteDesktop portal: {}", why)).into());
        }
        Ok(())
    }

    fn paste(&self, _: &str) -> Result<(), Fail> {
        self.press(PASTE)
    }

    fn enter(&self, _: &str) -> Result<(), Fail> {
        self.press(RETURN)
    }

    /// Ends the keyboard's connection and the bus's, which ends the session.
    fn close(&self) {
        if let Some(s) = self.0.lock().session.take() {
            s.keyboard.close();
        }
        self.0.over.stop();
        if let Some(bus) = self.0.bus.get() {
            bus.close();
        }
    }
}

impl Inner {
    fn lock(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The session's bus, once look has it.
    fn bus(&self) -> Result<&Arc<Bus>> {
        self.bus.get().ok_or_else(|| Error::msg("the RemoteDesktop portal is not there yet"))
    }

    /// Looks for the portal until it is there, and says in the log why it is
    /// not: without it the desktop takes no remote paste. It asks again when a
    /// program takes the portal's name, and now and then unless the answer was that
    /// there is none.
    fn look(&self) {
        let (mut said, mut again) = (String::new(), AGAIN);
        while !self.over.stopped() {
            // Listening first: the portal may come right after it is asked.
            let (comes, got) = match self.connect().and_then(|bus| Ok((bus.owners(BUS)?, bus))) {
                Ok((comes, bus)) => (Some(comes), Inner::version(bus)),
                Err(e) => (None, Err(e)),
            };
            let Err(why) = got else {
                if !said.is_empty() {
                    (self.log)(&cbb_core::said!("cbb: the RemoteDesktop portal is there; remote paste works now"));
                }
                self.found.stop();
                return self.was_asked();
            };
            if self.over.stopped() {
                return;
            }
            let (line, none) =
                (why.for_log(), why.find::<Refused>().is_some_and(Refused::none) || why.find::<Old>().is_some());
            if line != said {
                (self.log)(&cbb_core::said!("cbb: no remote paste here yet: the RemoteDesktop portal: {}", line));
                said = line;
            }
            self.was_asked();
            let wait = if none { Duration::MAX } else { again };
            match comes {
                Some(comes) => {
                    let until = Instant::now().checked_add(wait);
                    let left = || until.map_or(Duration::MAX, |u| u.saturating_duration_since(Instant::now()));
                    // One that only goes gives an answer no better.
                    while let Some(change) = comes.next(left()) {
                        if change.get(2).and_then(Value::as_str).is_some_and(|owner| !owner.is_empty()) {
                            break;
                        }
                    }
                }
                None => drop(self.over.wait(again)),
            }
            if self.bus.get().is_some_and(|b| b.ended()) {
                return;
            }
            if !none {
                again = (again * 2).min(AGAIN_MOST);
            }
        }
    }

    fn was_asked(&self) {
        self.lock().asked = true;
        self.told.notify_all();
    }

    fn connect(&self) -> Result<&Arc<Bus>> {
        if self.bus.get().is_none() {
            let _ = self.bus.set(Bus::session()?);
            if self.over.stopped() {
                self.bus()?.close();
            }
        }
        self.bus()
    }

    /// Asks the portal for its version, which also starts it, and takes only
    /// one that hands out ei connections.
    fn version(bus: &Bus) -> Result<()> {
        let of = [Value::from(PORTAL.interface), Value::from("version")];
        let got = bus.call(&PROPERTIES, "Get", &of, CALL)?;
        let version = got.first().and_then(Value::as_u32).unwrap_or_default();
        if version < WITH_EI {
            return Err(Error::with("it gives no keyboard", Old(version)));
        }
        Ok(())
    }

    /// Sets up a session and its keyboard, and tells those who wait.
    fn start(&self) {
        let got = self.session();
        let mut now = self.lock();
        now.starting = false;
        now.failed = None;
        match got {
            Ok(s) => now.session = Some(Arc::new(s)),
            Err(No::Declined) => {
                now.declined = true;
                (self.log)(&cbb_core::said!("cbb: the RemoteDesktop portal: the user declined"));
            }
            Err(No::Failed(e)) => {
                now.failed = Some(e.for_log());
                (self.log)(&cbb_core::said!("cbb: the RemoteDesktop portal: {}", e.for_log()));
            }
        }
        self.told.notify_all();
    }

    /// Ends a session whose keyboard is of no use any more, and says why in the
    /// log. One that the desktop ended itself needs no word to the portal.
    fn end(&self, s: &Session, why: &str) {
        (self.log)(&cbb_core::said!("cbb: the RemoteDesktop session ended: {}", why));
        if !s.keyboard.ended() {
            s.keyboard.close();
            let of = Object { bus: BUS, path: &s.path, interface: "org.freedesktop.portal.Session" };
            if let Err(e) = self.bus().and_then(|bus| bus.call(&of, "Close", &[], END)) {
                (self.log)(&cbb_core::said!("cbb: the RemoteDesktop portal: {}", e.for_log()));
            }
        }
    }

    /// Runs the portal's requests: a session, the keyboard, the start (the
    /// dialog, unless the restore token stands for the user's yes), and the ei
    /// connection.
    fn session(&self) -> std::result::Result<Session, No> {
        let option = |k: &str, v: Value| (k.to_string(), v);
        let made = self.request("CreateSession", &[], vec![option("session_handle_token", Value::from(token()))])?;
        let handle = made.get("session_handle").and_then(Value::as_str).unwrap_or_default();
        if handle.is_empty() {
            return Err(Error::msg("CreateSession returned no session").into());
        }
        let path = handle.to_string();
        let session = Value::Path(path.clone());
        let mut with = vec![option("types", Value::U32(KEYBOARD)), option("persist_mode", Value::U32(UNTIL_REVOKED))];
        if let Some(t) = self.restore_token() {
            with.push(option("restore_token", Value::from(t)));
        }
        self.request("SelectDevices", std::slice::from_ref(&session), with)?;
        let started = self.request("Start", &[session.clone(), Value::from("")], Vec::new())?;
        if let Some(t) = started.get("restore_token").and_then(Value::as_str).filter(|t| !t.is_empty()) {
            self.keep_token(t);
        }
        let got = self
            .bus()?
            .call(&PORTAL, "ConnectToEIS", &[session, Value::options([])], CALL)
            .map_err(|e| e.context("ConnectToEIS"))?;
        let Some(Value::Fd(fd)) = got.into_iter().next() else {
            return Err(Error::msg("ConnectToEIS returned no connection").into());
        };
        let fd: OwnedFd = fd.try_clone().context("ConnectToEIS returned no connection")?;
        Ok(Session { path, keyboard: ei::Keyboard::on(fd, "CBB", EI)? })
    }

    /// Calls a portal method that answers with a Request's Response signal, and
    /// waits for it; the options get its handle_token.
    fn request(
        &self,
        method: &str,
        args: &[Value],
        mut options: Vec<(String, Value)>,
    ) -> std::result::Result<Value, No> {
        let token = token();
        let bus = self.bus()?;
        let me = bus.name().trim_start_matches(':').replace('.', "_");
        let path = format!("/org/freedesktop/portal/desktop/request/{me}/{token}");
        let of = Object { bus: BUS, path: &path, interface: "org.freedesktop.portal.Request" };
        options.push(("handle_token".into(), Value::from(token)));
        let answers = bus.listen(&of, "Response")?;
        let mut args = args.to_vec();
        args.push(Value::options(options));
        bus.call(&PORTAL, method, &args, CALL).map_err(|e| e.context(method.to_string()))?;
        let Some(body) = answers.next(DIALOG) else {
            return Err(Error::msg(format!("{}: no answer", method)).into());
        };
        match (body.first().and_then(Value::as_u32), body.into_iter().nth(1)) {
            (Some(0), Some(results)) => Ok(results),
            (Some(1), _) => Err(No::Declined),
            (code, _) => Err(Error::msg(format!("{} ended with code {}", method, code.unwrap_or_default())).into()),
        }
    }

    fn restore_token(&self) -> Option<String> {
        let t = std::fs::read_to_string(self.state.as_ref()?.join(TOKEN_FILE)).ok()?;
        Some(t.trim().to_string()).filter(|t| !t.is_empty())
    }

    fn keep_token(&self, t: &str) {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        let Some(dir) = &self.state else { return };
        let keep = || {
            std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(dir.join(TOKEN_FILE))?;
            std::io::Write::write_all(&mut f, format!("{t}\n").as_bytes())
        };
        if let Err(e) = keep() {
            (self.log)(&cbb_core::said!("cbb: keeping the portal's restore token: {}", e));
        }
    }
}
