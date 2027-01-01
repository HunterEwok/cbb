// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Remote paste's opt-in keyboard on Linux (docs/design.md, "Remote
//! paste"): a kernel virtual keyboard that every compositor, the X server
//! and gamescope take as hardware, so it works where neither a virtual
//! keyboard protocol nor the RemoteDesktop portal does, and without the
//! portal's dialog.
//!
//! A uinput keyboard can type anywhere, a root shell and a lock screen
//! included, so it is not given to the user: cbb paste-helper uinput, the
//! cbb-uinput unit that install.sh --uinput adds, holds the device and
//! presses only Shift+Insert and Enter, the keys of a paste, for the user of
//! the active graphical session while it is not locked, and only for a paste
//! that the service handed to that user's session. The session's agent
//! writes the clipboard and asks the helper for the keys over a socket.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::agent::client::Client;
use crate::agent::stop::Stop;
use crate::control::{Header, Message};
use crate::error::{Context, Error, Result};
use crate::lockcheck;
use crate::pastehelper::{Fail, refuse};

/// Evdev key codes (linux/input-event-codes.h), the same on every layout.
pub const ENTER: u16 = 28;
pub const LEFT_SHIFT: u16 = 42;
pub const INSERT: u16 = 110;

/// A press (true) or a release of an evdev code.
pub type Key = (u16, bool);

/// The keys of a paste.
pub const PASTE: &[Key] = &[(LEFT_SHIFT, true), (INSERT, true), (INSERT, false), (LEFT_SHIFT, false)];
/// Enter after it.
pub const RETURN: &[Key] = &[(ENTER, true), (ENTER, false)];

/// The keys of a request, and their name in the log.
fn keys_of(request: &str) -> Option<(&'static [Key], &'static str)> {
    match request {
        "paste" => Some((PASTE, "Shift+Insert")),
        "enter" => Some((RETURN, "Enter")),
        _ => None,
    }
}

/// Where the helper listens. A connection is one line from the agent, "paste
/// GRANT" (Shift+Insert) or "enter GRANT", GRANT the grant of the service's
/// inject, and one line back: "ok", "refused REASON" or "error MESSAGE".
pub fn socket() -> PathBuf {
    crate::testbuild::env_os("CBB_TEST_KEYS_SOCKET").map_or_else(|| "/run/cbb-keys/keys".into(), PathBuf::from)
}

/// How long either side waits for the other.
const ANSWER: Duration = Duration::from_secs(5);
/// Bounds a request: a word and a grant, far shorter than this.
const MAX_LINE: u64 = 512;
/// Bounds the connections served at a time; one more is closed at once.
const MAX_CONNS: usize = 8;

/// Asks the helper at socket to press the keys of request, "paste" or
/// "enter", for the inject whose grant is grant.
pub fn ask(socket: &Path, request: &str, grant: &str) -> Result<(), Fail> {
    let line = asked(socket, request, grant).map_err(|e| e.context(cbb_core::en!("the keys helper did not answer")))?;
    let line = line.trim();
    match line.split_once(' ').unwrap_or((line, "")) {
        ("ok", _) => Ok(()),
        ("refused", why) => refuse(why),
        ("error", why) => Err(Error::msg(cbb_core::en!("the keys helper: {}", why)).into()),
        _ => Err(Error::msg(format!("the keys helper answered {line:?}")).into()),
    }
}

fn asked(socket: &Path, request: &str, grant: &str) -> Result<String> {
    let broke = || cbb_core::en!("the connection to the keys helper broke");
    let mut c = UnixStream::connect(socket).context(cbb_core::en!("cannot reach {}", socket.display()))?;
    c.set_read_timeout(Some(ANSWER)).context(broke())?;
    c.set_write_timeout(Some(ANSWER)).context(broke())?;
    c.write_all(format!("{request} {grant}\n").as_bytes()).context(broke())?;
    let mut line = String::new();
    BufReader::new(c).read_line(&mut line).context(broke())?;
    if line.ends_with('\n') { Ok(line) } else { Err(Error::msg(broke())) }
}

/// Runs the helper for the service at control, as root.
pub fn run(control: &Path) -> Result<()> {
    if !crate::sys::is_root() {
        return Err(Error::msg(cbb_core::en!("the uinput helper runs as root, from the cbb-uinput unit")));
    }
    let stop = crate::agent::stop::at_signals()?;
    let keyboard = Keyboard::open(Path::new("/dev/uinput"), "CBB remote paste")
        .map_err(|e| e.context(cbb_core::en!("cannot make the keyboard (is the uinput module loaded?)")))?;
    // The agents reach the helper as they reach the service: through the
    // group of the service's control socket.
    let gid = std::fs::metadata(control)
        .context(cbb_core::en!("cannot find the service's control socket (is cbb running?)"))?
        .gid();
    let at = socket();
    let cannot = || cbb_core::en!("cannot listen at {}", at.display());
    if let Some(dir) = at.parent() {
        std::fs::create_dir_all(dir).context(cannot())?;
    }
    let _ = std::fs::remove_file(&at);
    let listener = UnixListener::bind(&at).context(cannot())?;
    std::os::unix::fs::chown(&at, Some(0), Some(gid)).context(cannot())?;
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o660)).context(cannot())?;
    log(&cbb_core::said!("cbb: pressing the keys of remote pastes for the active session, at {}", at.display()));
    let control = control.to_path_buf();
    let refuses = move |uid: u32, request: &str, grant: &str| {
        ungranted(&control, uid, request, grant).or_else(|| not_on_screen(uid))
    };
    let helper = Helper::new(Box::new(keyboard), Box::new(refuses));
    std::thread::spawn(move || helper.serve(&listener));
    while !stop.wait(Duration::from_secs(3600)) {}
    let _ = std::fs::remove_file(&at);
    Ok(())
}

fn log(line: &str) {
    crate::service::log_line(line);
}

/// Presses keys: the kernel's keyboard.
pub(crate) trait Presser: Send {
    fn press(&mut self, keys: &[Key]) -> Result<()>;
}

/// Why the keys of a request, "paste" or "enter", may not be pressed for a
/// user under a grant; None if they may.
pub(crate) type Refuses = Box<dyn Fn(u32, &str, &str) -> Option<String> + Send + Sync>;

/// Serves the agents' requests.
pub(crate) struct Helper {
    refuses: Refuses,
    /// Held through a request's checks and keys: one paste at a time.
    keyboard: Mutex<Box<dyn Presser>>,
}

impl Helper {
    pub(crate) fn new(keyboard: Box<dyn Presser>, refuses: Refuses) -> Arc<Helper> {
        Arc::new(Helper { refuses, keyboard: Mutex::new(keyboard) })
    }

    pub(crate) fn serve(self: &Arc<Helper>, listener: &UnixListener) {
        let served = Arc::new(AtomicUsize::new(0));
        for c in listener.incoming() {
            let c = match c {
                Ok(c) => c,
                Err(e) => {
                    log(&cbb_core::said!("cbb: the keys helper cannot take a connection: {}", e));
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }
            };
            if served.fetch_add(1, Ordering::SeqCst) >= MAX_CONNS {
                served.fetch_sub(1, Ordering::SeqCst);
                continue;
            }
            let (me, served) = (Arc::clone(self), Arc::clone(&served));
            std::thread::spawn(move || {
                let _ = me.answer(c);
                served.fetch_sub(1, Ordering::SeqCst);
            });
        }
    }

    fn answer(&self, mut c: UnixStream) -> std::io::Result<()> {
        c.set_read_timeout(Some(ANSWER))?;
        c.set_write_timeout(Some(ANSWER))?;
        let mut line = String::new();
        BufReader::new(c.try_clone()?.take(MAX_LINE)).read_line(&mut line)?;
        if !line.ends_with('\n') {
            return Ok(());
        }
        let said = match self.press(&c, line.trim()) {
            Ok(()) => "ok".to_string(),
            Err(Fail::Refused { reason, .. }) => format!("refused {reason}"),
            Err(Fail::Failed(e)) => format!("error {}", e.for_log()),
        };
        c.write_all(format!("{}\n", said.replace('\n', " ")).as_bytes())
    }

    /// Presses the keys that line asks for, if the service handed the paste
    /// of its grant to the caller's session and that session is the one on
    /// the screen.
    fn press(&self, c: &UnixStream, line: &str) -> Result<(), Fail> {
        let (request, grant) = line.split_once(' ').unwrap_or((line, ""));
        let Some((keys, name)) = keys_of(request) else {
            let request = format!("{request:?}");
            return Err(Error::msg(format!("the keys helper presses paste or enter, not {}", request)).into());
        };
        if grant.is_empty() {
            return refuse(
                "the keys helper presses keys only for a remote paste; the desktop connector is older than the helper, so log out and in again after an update",
            );
        }
        let uid = peer_uid(c)?;
        let mut keyboard = self.keyboard.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(why) = (self.refuses)(uid, request, grant) {
            log(&cbb_core::said!("cbb: refused {} for user {}: {}", name, uid, why));
            return refuse(why);
        }
        if let Err(e) = keyboard.press(keys) {
            log(&cbb_core::said!("cbb: pressing {}: {}", name, e.for_log()));
            return Err(e.into());
        }
        log(&cbb_core::said!("cbb: pressed {} for user {}", name, uid));
        Ok(())
    }
}

/// Asks the service whether it handed a remote paste to a desktop session
/// of the user uid under grant whose keys request may be pressed now; why
/// not, or None.
fn ungranted(service: &Path, uid: u32, request: &str, grant: &str) -> Option<String> {
    let h = Header {
        op: "keys".into(),
        name: request.into(),
        value: uid.to_string(),
        keys: grant.into(),
        ..Default::default()
    };
    let (mut c, _closes) = match Client::dial(service, &Stop::new()) {
        Ok(c) => c,
        Err(e) => return Some(format!("the keys helper cannot reach the service: {}", e.message())),
    };
    c.wait_at_most(ANSWER);
    c.request(&Message::new(h, Vec::new())).err().map(|e| Error::from(e).message().to_string())
}

/// The user at the other end of c, as the kernel says.
fn peer_uid(c: &UnixStream) -> Result<u32> {
    let mut cred = libc::ucred { pid: 0, uid: 0, gid: 0 };
    let mut len = size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: SO_PEERCRED writes at most len bytes, a ucred, into cred.
    let r = unsafe {
        libc::getsockopt(c.as_raw_fd(), libc::SOL_SOCKET, libc::SO_PEERCRED, (&raw mut cred).cast(), &raw mut len)
    };
    if r != 0 {
        return Err(Error::with("cannot tell who asks", std::io::Error::last_os_error()));
    }
    Ok(cred.uid)
}

/// Why the keys may not go to the user uid now, or None: they go only to the
/// user of the graphical session active on the computer's own screen
/// (seat0), never to a login screen, and not while it is locked.
fn not_on_screen(uid: u32) -> Option<String> {
    let Some(id) = lockcheck::active_session("seat0") else {
        return Some("no session is active on this computer's screen".into());
    };
    let p = lockcheck::show(&id, &["User", "Type", "Class", "LockedHint"]);
    let of = |k: &str| p.get(k).map(String::as_str).unwrap_or_default();
    let why = if !of("Class").starts_with("user") {
        // user, or systemd's user-early and user-light; not greeter or lock-screen
        "the login screen is showing"
    } else if of("User") != uid.to_string() {
        "the keys go only to the user of the session on the screen"
    } else if !matches!(of("Type"), "x11" | "wayland") {
        "the session on the screen is not graphical"
    } else if of("LockedHint") == "yes" {
        "the session is locked"
    } else {
        return lockcheck::locker(None).map(|name| format!("the screen is locked ({name} runs)"));
    };
    Some(why.into())
}

/// From linux/uinput.h and linux/input.h.
const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const BUS_VIRTUAL: u16 = 0x06;

/// struct uinput_setup.
#[repr(C)]
struct Setup {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
    name: [u8; 80],
    ff_effects_max: u32,
}

/// struct input_event, whose time the kernel sets.
#[repr(C)]
struct Event {
    time: [libc::c_ulong; 2],
    kind: u16,
    code: u16,
    value: i32,
}

/// How long compositors take to notice a new keyboard.
const SETTLE: Duration = Duration::from_millis(500);

/// A uinput keyboard with Shift, Insert and Enter. The kernel removes it
/// when its file closes.
struct Keyboard(File);

impl Keyboard {
    /// Makes a keyboard named name on the uinput device at path, and waits
    /// until the compositors took it.
    fn open(path: &Path, name: &str) -> Result<Keyboard> {
        let f = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(path)
            .context(cbb_core::en!("cannot open {}", path.display()))?;
        let set = |what: &str, r: libc::c_int| {
            if r < 0 {
                return Err(Error::with(format!("uinput: {}", what), std::io::Error::last_os_error()));
            }
            Ok(())
        };
        let base = u32::from(b'U');
        let mut s = Setup {
            bustype: BUS_VIRTUAL,
            vendor: 0x1d6b,
            product: 0xcbb0,
            version: 1,
            name: [0; 80],
            ff_effects_max: 0,
        };
        for (to, b) in s.name.iter_mut().take(79).zip(name.bytes()) {
            *to = b;
        }
        let fd = f.as_raw_fd();
        // SAFETY: these take their argument by value (UI_SET_EVBIT,
        // UI_SET_KEYBIT), read a uinput_setup that lives for the call
        // (UI_DEV_SETUP), or take none (UI_DEV_CREATE).
        unsafe {
            set(
                "UI_SET_EVBIT",
                libc::ioctl(fd, libc::_IOW::<libc::c_int>(base, 100), libc::c_int::from(EV_KEY as u8)),
            )?;
            for code in [ENTER, LEFT_SHIFT, INSERT] {
                let code = libc::c_int::from(code);
                set("UI_SET_KEYBIT", libc::ioctl(fd, libc::_IOW::<libc::c_int>(base, 101), code))?;
            }
            set("UI_DEV_SETUP", libc::ioctl(fd, libc::_IOW::<Setup>(base, 3), &raw const s))?;
            set("UI_DEV_CREATE", libc::ioctl(fd, libc::_IO(base, 1)))?;
        }
        std::thread::sleep(SETTLE);
        Ok(Keyboard(f))
    }
}

impl Presser for Keyboard {
    /// Sends the keys in order, each in a report of its own.
    fn press(&mut self, keys: &[Key]) -> Result<()> {
        for &(code, press) in keys {
            let report = [
                Event { time: [0; 2], kind: EV_KEY, code, value: i32::from(press) },
                Event { time: [0; 2], kind: EV_SYN, code: 0, value: 0 },
            ];
            // SAFETY: two input_event structs without padding, read as bytes
            // for the call.
            let bytes = unsafe { std::slice::from_raw_parts((&raw const report).cast::<u8>(), size_of_val(&report)) };
            self.0.write_all(bytes).context("uinput: cannot press a key")?;
            std::thread::sleep(Duration::from_millis(3));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Counts(Arc<AtomicUsize>);

    impl Presser for Counts {
        fn press(&mut self, _: &[Key]) -> Result<()> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }

    /// The helper, which runs as root, reads no more than a short line and
    /// serves a bounded number of connections at a time.
    #[test]
    fn the_helper_bounds_its_input() {
        let dir = std::env::temp_dir().join(format!("cbb-uinput-bounds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let at = dir.join("keys");
        let listener = UnixListener::bind(&at).unwrap();
        let pressed = Arc::new(AtomicUsize::new(0));
        let helper = Helper::new(Box::new(Counts(pressed.clone())), Box::new(|_, _, _| None));
        std::thread::spawn(move || helper.serve(&listener));
        let said = |line: &[u8]| {
            let mut c = UnixStream::connect(&at).unwrap();
            c.set_read_timeout(Some(ANSWER)).unwrap();
            // It may close before it read the line.
            let _ = c.write_all(line);
            let mut said = Vec::new();
            let _ = c.read_to_end(&mut said);
            String::from_utf8(said).unwrap()
        };
        assert_eq!(said(b"paste grant\n"), "ok\n");
        assert_eq!(said(format!("paste {}\n", "g".repeat(1 << 20)).as_bytes()), "");

        // The held connections take every place once the helper accepted
        // them; one more is closed without a word.
        let held: Vec<_> = (0..MAX_CONNS).map(|_| UnixStream::connect(&at).unwrap()).collect();
        let mut want = 1;
        while !said(b"paste grant\n").is_empty() {
            want += 1;
        }
        drop(held);
        assert_eq!(pressed.load(Ordering::SeqCst), want);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
