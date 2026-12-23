// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The paste targets without a clipboard (docs/design.md, "Remote paste"),
//! as the full member's: cbb paste-helper tmux, which cbb's
//! tmux.conf starts in the background, and cbb paste-helper console, which
//! the cbb-console unit runs as root. Each watches the service's
//! control socket for the target it offers and answers every inject.

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use cbb_core::refusal;

use crate::control::{self, Header, Message};
use crate::error::{Context, Error, Result};

/// Why a target did not paste: a refusal, whose reason goes to the sender
/// as it is with the word of the catalogue it is (`cbb_core::refusal`,
/// empty when none fits), or a failure, whose cause goes to the log and the
/// detail.
#[derive(Debug)]
pub enum Fail {
    Refused { why: &'static str, reason: String },
    Failed(Error),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Fail {
        Fail::Failed(e)
    }
}

/// A refusal that no word of the catalogue names.
pub(crate) fn refuse<T>(reason: impl Into<String>) -> std::result::Result<T, Fail> {
    refuse_as("", reason)
}

/// A refusal the catalogue's word why names, so that the sender says in
/// its language what to do.
pub(crate) fn refuse_as<T>(why: &'static str, reason: impl Into<String>) -> std::result::Result<T, Fail> {
    Err(Fail::Refused { why, reason: reason.into() })
}

/// A paste target.
pub trait Target {
    /// Its name in the watch request: tmux, console or next.
    fn name(&self) -> &'static str;
    /// Puts text where the focus is: pasted or typed, with Enter after it;
    /// no_lock_check lets it paste where nothing tells whether the session
    /// is locked.
    fn inject(&self, text: &str, method: &str, enter: bool, no_lock_check: bool) -> std::result::Result<(), Fail>;
    /// Whether it wants to hear of the group's images (the Next does).
    fn images(&self) -> bool {
        false
    }
    /// A copy of images came to the group and the member fetched it.
    fn image(&self) {}
    /// What the user this helper runs as allows a remote paste, as that
    /// user (actions::PASTE_CONSENT_FILE).
    fn consent(&self) -> Result<crate::actions::PasteConsent> {
        let dir = crate::actions::own_settings_dir()
            .ok_or_else(|| Error::msg(cbb_core::en!("this helper cannot find its user's settings folder")))?;
        crate::actions::paste_consent(&dir)
    }
}

/// Checks an inject against what the helper's user allows as that user,
/// beyond the service's switches, as the session's agent does (Go's
/// connector.consented): Enter, and a line break typed (or put on a text
/// console, where it is Return), only when the user allowed Enter; pasting
/// where nothing tells whether the session is locked only when the user
/// allowed that too. It returns whether the lock check may be skipped.
fn consented(target: &dyn Target, h: &Header, payload: &[u8]) -> std::result::Result<bool, Fail> {
    let c = target.consent().map_err(|e| Fail::Refused {
        why: "",
        reason: format!("this helper cannot read its user's consent to remote paste: {}", e.message()),
    })?;
    let line_break =
        (h.method == "type" || target.name() == "console") && payload.iter().any(|b| matches!(b, b'\n' | b'\r'));
    if (h.enter || line_break) && !c.enter {
        return refuse_as(
            refusal::ENTER_OFF,
            "this session presses Enter only when its user allowed it as this user (cbb paste-receive on -enter)",
        );
    }
    Ok(h.no_lock_check && c.no_lock_check)
}

const MIN_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(30);

/// Runs cbb paste-helper: args is tmux, console or uinput.
pub fn run(socket: &Path, args: &[String]) -> Result<()> {
    match args {
        [a] if a == "tmux" => run_tmux(socket),
        [a] if a == "console" => run_console(socket),
        [a] if a == "uinput" => run_uinput(),
        _ => Err(Error::msg(cbb_core::en!("usage: cbb paste-helper tmux|console|uinput"))),
    }
}

/// The uinput helper, which the cbb-uinput unit runs as root: Go's uinput
/// keyboard in cbb-helper (cbb-helper uinput), which this process becomes.
fn run_uinput() -> Result<()> {
    use std::os::unix::process::CommandExt;
    let path = crate::helper::locate().ok_or_else(|| {
        Error::msg(cbb_core::en!("the uinput helper is in cbb-helper, which is not installed beside cbb"))
    })?;
    let err = Command::new(&path).arg("uinput").exec();
    Err(Error::msg(cbb_core::en!("starting {}: {}", path.display(), err)))
}

/// Keeps a watch on the service for target, connecting again whenever the
/// service goes away.
pub(crate) fn serve(socket: &Path, target: &dyn Target, log: &dyn Fn(&str)) -> ! {
    let mut backoff = MIN_BACKOFF;
    loop {
        let start = std::time::Instant::now();
        let err = match session(socket, target, log) {
            Ok(()) => Error::msg(cbb_core::en!("the service closed the connection")),
            Err(e) => e,
        };
        if start.elapsed() > MAX_BACKOFF {
            backoff = MIN_BACKOFF;
        }
        log(&cbb_core::said!("cbb: the service connection ended: {}; trying again in {:?}", err.for_log(), backoff));
        std::thread::sleep(backoff);
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

fn session(socket: &Path, target: &dyn Target, log: &dyn Fn(&str)) -> Result<()> {
    let conn =
        UnixStream::connect(socket).context(cbb_core::en!("cannot reach the service at {}", socket.display()))?;
    let mut w = conn.try_clone().context(cbb_core::en!("cannot reach the service"))?;
    let watch =
        Header { op: "watch".into(), inject: target.name().into(), images: target.images(), ..Default::default() };
    control::write(&mut w, &Message::new(watch, Vec::new()))?;
    let mut r = control::Reader::new(conn);
    let first = r.read()?.ok_or_else(|| Error::msg(cbb_core::en!("the service closed the connection")))?;
    if !first.header.error.is_empty() {
        return Err(Error::msg(first.header.error));
    }
    log(&cbb_core::said!("cbb: pasting as the {} target", target.name()));
    while let Some(m) = r.read()? {
        if m.header.op == "write" && m.header.kind == "media" {
            target.image();
        }
        if m.header.op != "inject" {
            continue;
        }
        let text = String::from_utf8_lossy(&m.payload);
        let res = consented(target, &m.header, &m.payload)
            .and_then(|no_lock| target.inject(&text, &m.header.method, m.header.enter, no_lock));
        control::write(&mut w, &Message::new(answer(target.name(), m.header.seq, res, log), Vec::new()))?;
    }
    Ok(())
}

/// The injected answer to the inject seq.
fn answer(target: &str, seq: u64, res: std::result::Result<(), Fail>, log: &dyn Fn(&str)) -> Header {
    let mut h = Header { op: "injected".into(), seq, ..Default::default() };
    match res {
        Ok(()) => {}
        Err(Fail::Refused { why, reason }) => {
            h.error = reason;
            h.why = why.into();
            h.refused = true;
        }
        Err(Fail::Failed(e)) => {
            log(&cbb_core::said!("cbb: a remote paste failed: {}", e.for_log()));
            h.error = format!("the {target} target could not paste");
            h.detail = e.for_log();
        }
    }
    h
}

/// The tmux helper. One runs for each tmux server, until the server ends;
/// it logs to the user's state directory, since tmux shows a background
/// command's output in a pane.
fn run_tmux(socket: &Path) -> Result<()> {
    let tmux_env = std::env::var("TMUX").unwrap_or_default();
    let sock = tmux_env.split(',').next().unwrap_or_default().to_string();
    if sock.is_empty() {
        return Err(Error::msg(cbb_core::en!("not inside tmux: start it from tmux, as cbb's tmux.conf does")));
    }
    let Some(_lock) = lock_helper(&sock) else {
        return Ok(()); // this server has its helper
    };
    let log_file = state_dir().and_then(|d| LogFile::open(d.join("paste-helper.log")));
    let log = move |s: &str| match &log_file {
        Some(f) => f.line(s),
        None => eprintln!("{s}"),
    };
    // SAFETY: geteuid has no preconditions.
    let tm = Tmux { args: vec!["-S".into(), sock.clone()], console: unsafe { libc::geteuid() } == 0 };
    {
        let tm = Tmux { args: tm.args.clone(), console: tm.console };
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(15));
                if !tm.alive() {
                    std::process::exit(0);
                }
            }
        });
    }
    log(&cbb_core::said!("cbb: pasting into tmux at {sock} as the {} target", tm.name()));
    serve(socket, &tm, &log)
}

/// The user's directory for cbb's own files, made if missing.
fn state_dir() -> Option<PathBuf> {
    let base = match std::env::var_os("XDG_STATE_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".local").join("state"),
    };
    let dir = base.join("cbb");
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).ok()?;
    Some(dir)
}

/// Whether this is the only helper of the tmux server at sock, since tmux
/// runs the config again on every source-file: Some while it holds the
/// lock, which lasts as long as the file stays open. Without a lock file,
/// running twice beats not running.
fn lock_helper(sock: &str) -> Option<Option<std::fs::File>> {
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::AsRawFd;
    let Ok(f) = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(lock_path(sock))
    else {
        return Some(None);
    };
    // SAFETY: flock on a descriptor this function owns.
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        let busy = std::io::Error::last_os_error().raw_os_error() == Some(libc::EWOULDBLOCK);
        return if busy { None } else { Some(None) };
    }
    Some(Some(f))
}

/// The lock file of the helper of the tmux server at sock.
fn lock_path(sock: &str) -> PathBuf {
    let dir = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => Path::new(sock).parent().map(Path::to_path_buf).unwrap_or_default(),
    };
    // Named as the Go helper names it, so that the two see one lock.
    let sum = cbb_core::bytes::sha256(sock.as_bytes());
    dir.join(format!("cbb-tmux-{}.lock", hex8(&sum)))
}

/// The first 8 bytes of sum in hex.
fn hex8(sum: &[u8; 32]) -> String {
    sum[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// The largest the helper's log grows before it starts again, keeping the
/// last one beside it, as the Go helper's.
const MAX_LOG: u64 = 1 << 20;

/// The helper's log: only the user's (0600), and bounded.
struct LogFile {
    path: PathBuf,
    f: std::sync::Mutex<(std::fs::File, u64)>,
}

impl LogFile {
    fn open(path: PathBuf) -> Option<LogFile> {
        let f = Self::file(&path)?;
        Some(LogFile { path, f: std::sync::Mutex::new(f) })
    }

    fn file(path: &Path) -> Option<(std::fs::File, u64)> {
        use std::os::unix::fs::OpenOptionsExt;
        let f = std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(path).ok()?;
        let size = f.metadata().ok()?.len();
        Some((f, size))
    }

    fn line(&self, s: &str) {
        let mut g = self.f.lock().unwrap();
        if g.1 >= MAX_LOG {
            let old = self.path.with_extension("log.1");
            let _ = std::fs::rename(&self.path, old);
            match Self::file(&self.path) {
                Some(f) => *g = f,
                None => return,
            }
        }
        let line = format!("{s}\n");
        if g.0.write_all(line.as_bytes()).is_ok() {
            g.1 += line.len() as u64;
        }
    }
}

/// Pastes into a tmux server: into the active pane of the client the user
/// used last, as tmux's own paste-buffer puts it there, bracketed when the
/// program asked for it; typing sends the keys literally. With no client
/// attached, or the client locked, it refuses.
pub struct Tmux {
    /// Go before each tmux command, such as -S and the socket.
    pub args: Vec<String>,
    /// Offer the target as console: the tmux of root, whose keys may run
    /// anything, is held to the console's rule.
    pub console: bool,
}

/// The paste buffer it loads, deleted by the paste.
const BUFFER: &str = "cbb-remote";

impl Target for Tmux {
    fn name(&self) -> &'static str {
        if self.console { "console" } else { "tmux" }
    }

    fn inject(&self, text: &str, method: &str, enter: bool, _no_lock_check: bool) -> std::result::Result<(), Fail> {
        let pane = pane(&self.output(&["list-clients", "-F", "#{client_activity} #{client_flags} #{pane_id}"])?)?;
        match method {
            "paste" => {
                self.run(text, &["load-buffer", "-b", BUFFER, "-"])?;
                if let Err(e) = self.run("", &["paste-buffer", "-p", "-d", "-b", BUFFER, "-t", &pane]) {
                    let _ = self.run("", &["delete-buffer", "-b", BUFFER]);
                    return Err(e.into());
                }
            }
            // The keys go on standard input, as tmux commands, never in the
            // arguments, which any user here can read.
            "type" => self.run(&type_script(&pane, text), &["source-file", "-"])?,
            m => return refuse(format!("tmux pastes or types, not {m:?}")),
        }
        if enter {
            self.run("", &["send-keys", "-t", &pane, "Enter"])?;
        }
        Ok(())
    }
}

impl Tmux {
    /// Whether the tmux server still runs.
    fn alive(&self) -> bool {
        self.output(&["list-sessions", "-F", "#{session_id}"]).is_ok()
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new("tmux");
        c.args(&self.args).args(args);
        c
    }

    fn output(&self, args: &[&str]) -> Result<String> {
        let out = self.command(args).stdin(Stdio::null()).output().context(cbb_core::en!("cannot run tmux"))?;
        if !out.status.success() {
            return Err(Error::msg(cbb_core::en!(
                "tmux {}: {}: {}",
                args[0],
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn run(&self, stdin: &str, args: &[&str]) -> Result<()> {
        let mut child = self
            .command(args)
            .stdin(if stdin.is_empty() { Stdio::null() } else { Stdio::piped() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context(cbb_core::en!("cannot run tmux"))?;
        if let Some(mut w) = child.stdin.take() {
            w.write_all(stdin.as_bytes()).context(cbb_core::en!("tmux {}", args[0]))?;
        }
        let out = child.wait_with_output().context(cbb_core::en!("tmux {}", args[0]))?;
        if !out.status.success() {
            let mut msg = String::from_utf8_lossy(&out.stderr).into_owned();
            msg.push_str(&String::from_utf8_lossy(&out.stdout));
            return Err(Error::msg(cbb_core::en!("tmux {}: {}: {}", args[0], out.status, msg.trim())));
        }
        Ok(())
    }
}

/// The active pane of the attached client with the latest activity, from
/// tmux list-clients.
fn pane(clients: &str) -> std::result::Result<String, Fail> {
    let mut best: i64 = -1;
    let (mut pane, mut locked) = (String::new(), false);
    for line in clients.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() != 3 {
            continue;
        }
        let at = f[0].parse().unwrap_or(0);
        if at > best {
            best = at;
            pane = f[2].to_string();
            locked = f[1].split(',').any(|x| x == "suspended");
        }
    }
    if pane.is_empty() {
        return refuse_as(refusal::NO_TARGET, "no one is attached to tmux here");
    }
    if locked {
        return refuse_as(refusal::LOCKED, "the tmux client is locked");
    }
    Ok(pane)
}

/// The tmux commands that type text into pane: each line sent literally,
/// and Enter for each line break.
fn type_script(pane: &str, text: &str) -> String {
    let mut b = String::new();
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            b.push_str(&format!("send-keys -t {pane} Enter\n"));
        }
        if !line.is_empty() {
            b.push_str(&format!("send-keys -l -t {pane} -- {}\n", quote(line)));
        }
    }
    b
}

/// Quotes s for tmux's command parser: in single quotes, which take
/// everything literally, with each single quote in double quotes.
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r#"'"'"'"#))
}

/// The console helper, as root.
fn run_console(socket: &Path) -> Result<()> {
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } != 0 {
        return Err(Error::msg(cbb_core::en!("the console helper runs as root, from the cbb-console unit")));
    }
    let log = |s: &str| eprintln!("{s}");
    log(&cbb_core::said!("cbb: pasting into the active text console"));
    serve(socket, &Console, &log)
}

/// Types into the active virtual console with TIOCSTI, as if typed there,
/// which works also where the kernel turns unprivileged TIOCSTI off. It
/// pastes only into a text console that a user logged in on, never into a
/// login prompt, a graphical session's console or a locked one.
pub struct Console;

/// Lockers that run only while they lock, for those that do not tell
/// logind, the same as internal/lockcheck's: KDE's greeter is the only sign
/// of its lock screen on FreeBSD.
const LOCKERS: &[&str] = &[
    "swaylock",
    "hyprlock",
    "waylock",
    "gtklock",
    "i3lock",
    "slock",
    "xsecurelock",
    "physlock",
    "vlock",
    "kscreenlocker_greet",
];

impl Target for Console {
    fn name(&self) -> &'static str {
        "console"
    }

    fn inject(&self, text: &str, method: &str, enter: bool, no_lock_check: bool) -> std::result::Result<(), Fail> {
        if method != "paste" && method != "type" {
            return refuse(format!("the console pastes or types, not {method:?}"));
        }
        let Ok(active) = std::fs::read_to_string("/sys/class/tty/tty0/active") else {
            return refuse("this computer has no virtual console");
        };
        let tty = active.trim();
        if let Some(name) = locker() {
            return refuse_as(refusal::LOCKED, format!("the console is locked ({name} runs)"));
        }
        match session_on(tty) {
            Err(e) => return refuse(format!("cannot tell who is logged in on the console: {}", e.message())),
            Ok(None) => return refuse_as(refusal::NO_TARGET, "no one is logged in on the active console"),
            Ok(Some(id)) => {
                let hint = loginctl(&["show-session", &id, "-p", "LockedHint", "--value"]);
                if let Some(reason) = lock_refusal(hint.as_deref().ok(), no_lock_check) {
                    return refuse_as(refusal::LOCKED, reason);
                }
            }
        }
        type_into(tty, &console_bytes(text, enter))
    }
}

/// The reason a target gives when nothing tells whether the session is
/// locked and its user did not allow pastes without the check, as Go's
/// lockcheck.Unknown.
const UNKNOWN_LOCK: &str = cbb_core::en!(
    "this device cannot tell whether its session is locked, as logind does not say, so it takes no remote paste; its user may allow pastes without that check with cbb paste-receive on -no-lock-check"
);

/// Why a session whose LockedHint logind gave as hint (None when loginctl
/// failed) takes no paste: it is locked, or logind did not say yes or no
/// and no_lock_check does not let the paste go on then.
fn lock_refusal(hint: Option<&str>, no_lock_check: bool) -> Option<&'static str> {
    match hint.map(str::trim) {
        Some("yes") => Some("the console's session is locked"),
        Some("no") => None,
        _ if no_lock_check => None,
        _ => Some(UNKNOWN_LOCK),
    }
}

/// What goes into the console: a carriage return for each line break and
/// for Enter, since a console has no clipboard to paste from.
fn console_bytes(text: &str, enter: bool) -> Vec<u8> {
    let mut b = text.replace('\n', "\r").into_bytes();
    if enter {
        b.push(b'\r');
    }
    b
}

#[cfg(target_os = "linux")]
fn type_into(tty: &str, input: &[u8]) -> std::result::Result<(), Fail> {
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::AsRawFd;
    const KDGETMODE: libc::c_ulong = 0x4b3b; // KD_TEXT is 0
    let f = std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(format!("/dev/{tty}"))
        .context(cbb_core::en!("cannot open /dev/{}", tty))?;
    let mut mode: libc::c_int = 0;
    // SAFETY: KDGETMODE writes one int.
    if unsafe { libc::ioctl(f.as_raw_fd(), KDGETMODE as _, &mut mode) } != 0 {
        return Err(Error::with(cbb_core::en!("reading the mode of {}", tty), std::io::Error::last_os_error()).into());
    }
    if mode != 0 {
        return refuse("the active console shows a graphical session");
    }
    for b in input {
        // SAFETY: TIOCSTI reads one byte.
        if unsafe { libc::ioctl(f.as_raw_fd(), libc::TIOCSTI as _, b as *const u8) } != 0 {
            return Err(Error::with(cbb_core::en!("typing into {}", tty), std::io::Error::last_os_error()).into());
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn type_into(_: &str, _: &[u8]) -> std::result::Result<(), Fail> {
    refuse("the console helper is for the Linux text console")
}

/// The name of a locker that runs, as any user.
fn locker() -> Option<String> {
    for e in std::fs::read_dir("/proc").ok()?.flatten() {
        if !e.file_name().to_string_lossy().bytes().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if let Ok(comm) = std::fs::read_to_string(e.path().join("comm"))
            && LOCKERS.contains(&comm.trim())
        {
            return Some(comm.trim().to_string());
        }
    }
    None
}

/// logind's active text session on tty.
fn session_on(tty: &str) -> Result<Option<String>> {
    let list = loginctl(&["list-sessions", "--no-legend"])?;
    for id in list.lines().filter_map(|l| l.split_whitespace().next()) {
        let props = loginctl(&["show-session", id, "-p", "TTY", "-p", "Type", "-p", "Active"]).unwrap_or_default();
        let has = |kv: &str| props.lines().any(|l| l.trim() == kv);
        if has(&format!("TTY={tty}")) && has("Type=tty") && has("Active=yes") {
            return Ok(Some(id.to_string()));
        }
    }
    Ok(None)
}

fn loginctl(args: &[&str]) -> Result<String> {
    let out = Command::new("loginctl")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .context(cbb_core::en!("cannot run loginctl"))?;
    if !out.status.success() {
        return Err(Error::msg(cbb_core::en!("loginctl {}: {}", args[0], String::from_utf8_lossy(&out.stderr).trim())));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A console pastes only where logind says its session is not locked,
    /// unless its user allowed pastes without the check.
    #[test]
    fn unknown_lock_state() {
        for (hint, want, without) in [
            (Some("yes\n"), Some("the console's session is locked"), Some("the console's session is locked")),
            (Some("no\n"), None, None),
            (Some(""), Some(UNKNOWN_LOCK), None),
            (Some("maybe"), Some(UNKNOWN_LOCK), None),
            (None, Some(UNKNOWN_LOCK), None),
        ] {
            assert_eq!(lock_refusal(hint, false), want, "{hint:?}");
            assert_eq!(lock_refusal(hint, true), without, "{hint:?}, without the check");
        }
    }

    #[test]
    fn helper_files_match_go() {
        // The lock is named as cmd/cbb's lockHelper names it.
        assert_eq!(hex8(&cbb_core::bytes::sha256(b"/tmp/tmux-1000/default")), "7cbd633a2afc14ea");
        // The log is the user's alone and starts again past MAX_LOG.
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("cbb-helper-log-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("paste-helper.log");
        let log = LogFile::open(path.clone()).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let line = "x".repeat(1000);
        for _ in 0..(MAX_LOG / 1000 + 2) {
            log.line(&line);
        }
        assert!(std::fs::metadata(&path).unwrap().len() < MAX_LOG);
        assert!(std::fs::metadata(dir.join("paste-helper.log.1")).unwrap().len() >= MAX_LOG);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn types_into_tmux_literally() {
        assert_eq!(
            type_script("%3", "echo 'hi'\n\nls"),
            "send-keys -l -t %3 -- 'echo '\"'\"'hi'\"'\"''\nsend-keys -t %3 Enter\nsend-keys -t %3 Enter\nsend-keys -l -t %3 -- 'ls'\n"
        );
    }

    #[test]
    fn picks_the_pane_used_last() {
        let out = "100 attached,focused %1\n300 attached,focused %7\n200 attached %2\n";
        assert_eq!(pane(out).unwrap(), "%7");
        assert!(matches!(pane(""), Err(Fail::Refused { reason: r, .. }) if r == "no one is attached to tmux here"));
        assert!(
            matches!(pane("5 attached,suspended %1\n"), Err(Fail::Refused { reason: r, .. }) if r == "the tmux client is locked")
        );
    }

    #[test]
    fn answers_as_a_full_member() {
        let quiet = |_: &str| {};
        let h = answer("tmux", 4, Ok(()), &quiet);
        assert_eq!((h.op.as_str(), h.seq, h.error.as_str(), h.refused), ("injected", 4, "", false));
        let h = answer(
            "tmux",
            5,
            Err(Fail::Refused { why: refusal::LOCKED, reason: "the tmux client is locked".into() }),
            &quiet,
        );
        assert_eq!((h.error.as_str(), h.refused, h.detail.as_str()), ("the tmux client is locked", true, ""));
        assert_eq!(h.why, refusal::LOCKED, "the sender says it by the catalogue's word");
        let h = answer("console", 6, Err(Fail::Failed(Error::msg("typing into tty2"))), &quiet);
        assert_eq!(
            (h.error.as_str(), h.refused, h.detail.as_str()),
            ("the console target could not paste", false, "typing into tty2")
        );
    }

    #[test]
    fn console_gets_carriage_returns() {
        assert_eq!(console_bytes("a\nb", true), b"a\rb\r");
        assert_eq!(console_bytes("ls", false), b"ls");
    }

    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbb-ph-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A target that takes every paste and remembers it.
    #[derive(Default)]
    struct Fake {
        got: std::sync::Mutex<Vec<(String, String, bool, bool)>>,
        images: std::sync::atomic::AtomicUsize,
        consent: std::sync::Mutex<crate::actions::PasteConsent>,
    }

    impl Target for Fake {
        fn name(&self) -> &'static str {
            "next"
        }
        fn inject(&self, text: &str, method: &str, enter: bool, no_lock: bool) -> std::result::Result<(), Fail> {
            self.got.lock().unwrap().push((text.into(), method.into(), enter, no_lock));
            match text {
                "refuse" => refuse("not here"),
                "fail" => Err(Fail::Failed(Error::msg("broke"))),
                _ => Ok(()),
            }
        }
        fn images(&self) -> bool {
            true
        }
        fn image(&self) {
            self.images.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        fn consent(&self) -> Result<crate::actions::PasteConsent> {
            Ok(*self.consent.lock().unwrap())
        }
    }

    /// A service that takes the watch, answers it with first, sends each
    /// of msgs and returns the answers it got before the target closed.
    fn service(sock: &Path, first: Header, msgs: Vec<Message>) -> std::thread::JoinHandle<(Header, Vec<Header>)> {
        let l = std::os::unix::net::UnixListener::bind(sock).unwrap();
        std::thread::spawn(move || {
            let (c, _) = l.accept().unwrap();
            let mut w = c.try_clone().unwrap();
            let mut r = control::Reader::new(c);
            let watch = r.read().unwrap().unwrap().header;
            control::write(&mut w, &Message::new(first, Vec::new())).unwrap();
            let mut answers = Vec::new();
            let n = msgs.iter().filter(|m| m.header.op == "inject").count();
            for m in msgs {
                control::write(&mut w, &m).unwrap();
            }
            for _ in 0..n {
                answers.push(r.read().unwrap().unwrap().header);
            }
            (watch, answers)
        })
    }

    #[test]
    fn a_session_answers_every_inject() {
        let dir = fresh("session");
        let sock = dir.join("s.sock");
        let inject = |seq: u64, text: &str, enter: bool| {
            Message::new(
                Header { op: "inject".into(), seq, method: "paste".into(), enter, ..Default::default() },
                text.as_bytes().to_vec(),
            )
        };
        let svc = service(
            &sock,
            Header { op: "reply".into(), ..Default::default() },
            vec![
                inject(1, "hello", true),
                Message::new(Header { op: "write".into(), kind: "media".into(), ..Default::default() }, Vec::new()),
                Message::new(Header { op: "status".into(), ..Default::default() }, Vec::new()),
                inject(2, "refuse", false),
                inject(3, "fail", false),
            ],
        );
        let t = Fake::default();
        t.consent.lock().unwrap().enter = true;
        let lines = std::sync::Mutex::new(Vec::<String>::new());
        let log = |l: &str| lines.lock().unwrap().push(l.into());
        let res = std::thread::scope(|s| {
            let h = s.spawn(|| session(&sock, &t, &log));
            let (watch, answers) = svc.join().unwrap();
            assert_eq!((watch.op.as_str(), watch.inject.as_str(), watch.images), ("watch", "next", true));
            assert_eq!(answers.iter().map(|a| a.seq).collect::<Vec<_>>(), [1, 2, 3]);
            assert!(answers[0].error.is_empty());
            assert!(answers[1].refused && answers[1].error == "not here");
            assert_eq!(answers[2].error, "the next target could not paste");
            h.join().unwrap()
        });
        assert!(res.is_ok(), "{res:?}");
        assert_eq!(t.images.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert_eq!(t.got.lock().unwrap()[0], ("hello".into(), "paste".into(), true, false));
        let lines = lines.lock().unwrap();
        assert!(lines.iter().any(|l| l == "cbb: pasting as the next target"), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("a remote paste failed")), "{lines:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Enter, a typed line break and the waived lock check need the
    /// consent of the helper's user, whatever the service says.
    #[test]
    fn a_session_needs_its_users_consent() {
        let dir = fresh("consent");
        let sock = dir.join("s.sock");
        let inject = |seq: u64, method: &str, text: &str, enter: bool, no_lock_check: bool| {
            Message::new(
                Header { op: "inject".into(), seq, method: method.into(), enter, no_lock_check, ..Default::default() },
                text.as_bytes().to_vec(),
            )
        };
        let svc = service(
            &sock,
            Header { op: "reply".into(), ..Default::default() },
            vec![
                inject(1, "paste", "a", true, false),
                inject(2, "type", "a\nb", false, false),
                inject(3, "paste", "a\nb", false, true),
            ],
        );
        let t = Fake::default();
        let answers = std::thread::scope(|s| {
            let h = s.spawn(|| session(&sock, &t, &|_| {}));
            let (_, answers) = svc.join().unwrap();
            let _ = h.join();
            answers
        });
        assert!(answers[0].refused && answers[0].error.contains("-enter"), "{:?}", answers[0].error);
        assert!(answers[1].refused && answers[1].error.contains("-enter"), "{:?}", answers[1].error);
        assert!(answers[2].error.is_empty(), "{:?}", answers[2].error);
        // Only the paste without Enter went in, and with the lock check.
        assert_eq!(*t.got.lock().unwrap(), [("a\nb".to_string(), "paste".to_string(), false, false)]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_refused_watch_ends_the_session() {
        let dir = fresh("refused");
        let sock = dir.join("s.sock");
        let svc = service(&sock, Header { error: "no such target".into(), ..Default::default() }, Vec::new());
        let t = Fake::default();
        let e = session(&sock, &t, &|_| {}).unwrap_err();
        assert_eq!(e.message(), "no such target");
        svc.join().unwrap();
        let e = session(&dir.join("none.sock"), &t, &|_| {}).unwrap_err();
        assert!(e.message().contains("cannot reach the service"), "{e:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_command_takes_one_target() {
        let sock = Path::new("/nonexistent/cbb.sock");
        for args in [vec![], vec!["x".to_string()], vec!["tmux".into(), "console".into()]] {
            let e = run(sock, &args).unwrap_err();
            assert!(e.message().starts_with("usage: cbb paste-helper"), "{args:?}: {e:?}");
        }
    }

    #[test]
    fn one_helper_for_each_tmux_server() {
        let dir = fresh("lock");
        let sock = dir.join("default").to_string_lossy().into_owned();
        let first = lock_helper(&sock).expect("the first helper takes the lock");
        assert!(first.is_some());
        assert!(lock_helper(&sock).is_none(), "a second helper of the same server");
        // Freed, the lock comes free when the last copy of its descriptor
        // closes: a process another test starts at this moment holds one
        // from its fork until its exec (close-on-exec). So the test waits
        // for that event, a blocking flock, rather than asking once.
        drop(first);
        use std::os::unix::io::AsRawFd;
        let held = std::fs::OpenOptions::new().read(true).write(true).open(lock_path(&sock)).unwrap();
        // SAFETY: flock on a descriptor this test owns.
        let got = unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX) };
        assert_eq!(got, 0, "the lock is free again: {}", std::io::Error::last_os_error());
        assert!(lock_helper(&sock).is_none(), "a helper while another holds the lock");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_console_pastes_or_types_only() {
        assert!(
            matches!(Console.inject("x", "click", false, false), Err(Fail::Refused { reason: r, .. }) if r.contains("\"click\""))
        );
        assert_eq!(Console.name(), "console");
        assert!(locker().is_none_or(|n| LOCKERS.contains(&n.as_str())));
    }

    /// A tmux server with a control-mode client attached, whose pane runs
    /// cat into a file: the target pastes and types into that pane.
    #[test]
    fn pastes_into_tmux() {
        if Command::new("tmux").arg("-V").output().is_err() {
            eprintln!("{}", tr!("no tmux here"));
            return;
        }
        let dir = fresh("tmux");
        let sock = dir.join("t.sock").to_string_lossy().into_owned();
        let out = dir.join("pane.txt");
        let tm = Tmux { args: vec!["-S".into(), sock.clone(), "-f".into(), "/dev/null".into()], console: false };
        assert_eq!(tm.name(), "tmux");
        assert!(!tm.alive());
        assert!(matches!(tm.inject("x", "paste", false, false), Err(Fail::Failed(_))), "no server yet");
        tm.run("", &["new-session", "-d", "-x", "80", "-y", "24", &format!("stty -echo; cat > {}", out.display())])
            .unwrap();
        assert!(tm.alive());
        assert!(
            matches!(tm.inject("x", "paste", false, false), Err(Fail::Refused { reason: r, .. }) if r == "no one is attached to tmux here")
        );
        let mut client = tm.command(&["-C", "attach"]).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
        let attached = (0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(50));
            tm.output(&["list-clients"]).is_ok_and(|c| !c.trim().is_empty())
        });
        assert!(attached, "the control client did not attach");
        tm.inject("pasted", "paste", true, false).unwrap();
        tm.inject("typed 'quoted'\nline", "type", true, false).unwrap();
        assert!(
            matches!(tm.inject("x", "drag", false, false), Err(Fail::Refused { reason: r, .. }) if r.contains("\"drag\""))
        );
        let want = "pasted\ntyped 'quoted'\nline\n";
        let got = (0..100)
            .map(|_| {
                std::thread::sleep(Duration::from_millis(50));
                std::fs::read_to_string(&out).unwrap_or_default()
            })
            .find(|g| g == want);
        let _ = tm.run("", &["kill-server"]);
        let _ = client.kill();
        let _ = client.wait();
        assert_eq!(got.as_deref(), Some(want));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
