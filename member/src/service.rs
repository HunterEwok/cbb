// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb's service: the control socket, the clipboard's watchers and what
//! this computer does for its group, around the engine on the bus
//! (`engine`).

use crate::sys::{UnixListener, UnixStream};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::actions;
use crate::clip::{Kind, Via};
use crate::control::{self, Device, Header, Message, Status};
use crate::copies;
use crate::error::{Context, Error, Result};
use crate::files;
use crate::peer;
use crate::remotepaste;
use crate::uptime;
use cbb_core::refusal;

mod api;
#[cfg(unix)]
mod chip;
mod clipboard;
mod engine;
pub(crate) mod group;
mod media;
mod network;
#[cfg(all(test, unix))]
mod newcomer;
mod orders;
mod pairing;
mod processes;
mod progress;
mod releases;
#[cfg(all(test, unix))]
mod screens;
#[cfg(any(all(test, unix), feature = "testhooks"))]
mod testgroup;
#[cfg(all(test, unix))]
mod world;

/// What to put into this computer's own clipboard: a text, or images or
/// files with the text that goes with them.
#[derive(Clone, Debug)]
pub struct WriteReq {
    pub text: String,
    pub kind: Kind,
    /// What the images or files are; None for a text.
    media: Option<media::Forms>,
    pub via: Via,
    pub seq: u64,
    /// For a secret: how long it may stay in the clipboard.
    pub ttl: Option<Duration>,
}

/// The release's version, such as "0.3.0", which the release build passes in
/// `CBB_VERSION`; other builds say "dev", as the Go service does.
pub const VERSION: &str = match option_env!("CBB_VERSION") {
    Some(v) => v,
    None => "dev",
};
const WATCH_QUEUE: usize = 16;
/// The targets a watcher offers for remote paste, as its watch request
/// names them (docs/protocol.md, section 8). cbb has no desktop
/// connector of its own, but a full member's desktop connector may watch it.
pub(crate) const DESKTOP: &str = "desktop";
pub(crate) const TMUX: &str = "tmux";
pub(crate) const CONSOLE: &str = "console";
/// The ZX Spectrum Next's keyboard, through `cbb next link` and the Next's
/// driver on a Next's Pi.
pub(crate) const NEXT: &str = "next";

/// How long a watcher may take to put a paste in; typing takes TYPE_WAIT
/// more for each byte, as on a full member.
const INJECT_WAIT: Duration = Duration::from_secs(5);
const TYPE_WAIT: Duration = Duration::from_millis(5);
/// A paste may be typed out, up to PASTE_TYPED bytes, where the field with
/// the focus did not take it, after the watcher waited for it, and for what
/// reads the clipboard by itself, for up to FIELD_WAIT
/// (member/src/agent/put_in.rs). All of it is less than the sender waits
/// (OUTCOME_MS in core/src/bus/limits.rs).
const PASTE_TYPED: usize = 4 << 10;
const FIELD_WAIT: Duration = Duration::from_secs(4);

/// How long a watcher may take to put a text of len bytes in by mode:
/// typing it, or pasting it and typing it out where the paste did not go
/// in.
fn inject_wait(mode: &str, len: usize) -> Duration {
    let typed = if mode == "type" { len } else { len.min(PASTE_TYPED) };
    let extra = if mode == "type" { Duration::ZERO } else { FIELD_WAIT };
    INJECT_WAIT.saturating_add(extra).saturating_add(TYPE_WAIT.saturating_mul(u32::try_from(typed).unwrap_or(u32::MAX)))
}

/// What the service sends a watcher: a write for its clipboard, or a paste
/// to put where the focus is.
enum ToWatcher {
    Write(WriteReq),
    Inject(Inject),
    Act(Act),
    /// Files of another device wait here for the user's downloads.
    Files,
}

/// A quick action for an agent to run in the user's session: a preset by
/// its name, or with command the user's own; the answer goes to done.
struct Act {
    name: String,
    command: Vec<String>,
    done: SyncSender<Ended>,
}

/// The quick actions in peer::may_take, as Go's targetAct.
const ACT: &str = "act";

/// A remote paste for a watcher, with where its answer goes: the status,
/// done, refused or failed, and the reason.
struct Inject {
    text: String,
    method: String,
    enter: bool,
    /// The target may paste where nothing tells whether the session is
    /// locked (remotepaste::Settings).
    no_lock_check: bool,
    /// The grant for the uinput helper, for a desktop session.
    keys: String,
    kind: String,
    name: String,
    done: SyncSender<Ended>,
}

/// A grant lets the uinput helper press the keys of one remote paste for
/// the user of the desktop session the service handed it to, as Go's
/// keysGrant: the paste keys once, then Enter once if the command asked for
/// it. The helper presses keys anywhere, so it presses none the service did
/// not ask for, after the paste switches and the checks on the signer.
struct Grant {
    uid: peer::Who,
    enter: bool,
    pasted: bool,
    done: bool,
    until: Instant,
}

/// The pastes sent to a watcher that wait for its answer, by their seq.
type Waiting = HashMap<u64, SyncSender<Ended>>;

/// A watcher connected to the control socket.
struct Watcher {
    id: usize,
    /// The paste target it offers; empty for none.
    target: String,
    /// It holds a clipboard: tmux, the console and paste-only watchers do
    /// not, so they get no writes and report no copies.
    board: bool,
    /// Its user, read when it offers a target or the actions (peer.rs).
    uid: Option<peer::Who>,
    /// It runs the quick actions in its user's session (CBB's agent).
    act: bool,
    /// What its clipboard takes besides text.
    takes: media::Forms,
    tx: SyncSender<ToWatcher>,
}

/// How the service runs.
pub struct Config {
    pub state_dir: PathBuf,
    pub socket: PathBuf,
    /// The socket as messages name it (lib.rs, Global): its path, or for a
    /// rootless install's own socket its place in the runtime directory.
    pub socket_name: String,
    pub name: String,
    /// The port for the group's other devices; None opens none.
    pub port: Option<u16>,
    /// Where devices of the group are, besides those the network shows.
    pub peers: Vec<std::net::SocketAddr>,
    /// Whether to find the others, and be found, by mDNS.
    pub mdns: bool,
}

struct Service {
    /// The engine on the bus, which `run` opens before the sockets.
    engine: OnceLock<cbb_engine::cpb::Cpb>,
    /// The process that joins a device, which somebody follows (pairing.rs).
    followed: pairing::Followed,
    /// The processes that the programs here began (processes.rs).
    processes: processes::Processes,
    /// What the engine finds when it looks for a copy of a group.
    #[cfg(test)]
    copies: Mutex<Option<Box<dyn cbb_engine::cpb::moving::Copies>>>,
    /// What this computer's clipboard holds.
    clipboard: clipboard::Clipboard,
    /// The app API's subscribers and the app's state (api.rs).
    api: api::Api,
    /// The files that programs here send to other devices.
    sendings: Arc<progress::Sendings>,
    watchers: Mutex<Vec<Watcher>>,
    /// The pace of each user's confirmation prompts (confirm.rs).
    prompts: crate::confirm::Pace,
    /// What reaches the owner key in a Mac's chip (chip.rs).
    #[cfg(unix)]
    agents: chip::Agents,
    /// The grants of the remote pastes handed to desktop sessions, for the
    /// uinput helper's keys, by their tokens.
    grants: Mutex<HashMap<String, Grant>>,
    /// The Bluetooth keyboard and the TVs' remotes, through cbb-helper.
    peripherals: Arc<crate::peripheral::Peripherals>,
    next_watcher: AtomicUsize,
    /// The limits of remote paste per sender.
    pastes: Mutex<remotepaste::Limiter>,
    /// The limits of quick actions per sender, as remote paste's.
    acts: Mutex<remotepaste::Limiter>,
    pending: Mutex<Option<WriteReq>>, // a write decided while no watcher was connected
    /// The seq of the latest write. Who holds it decides what is written next
    /// (`put`), so one copy at a time.
    latest: Mutex<u64>,
    /// Why the images or files a program asked for last did not come.
    fetch_failed: Mutex<String>,
    /// This device's largest copy of images or files (cbb config).
    limits: Mutex<copies::Limits>,
    state_dir: PathBuf,
    log: Arc<dyn Fn(&str) + Send + Sync>,
    /// cbb-helper, where it is beside cbb (helper.rs): what needs Go.
    helper: Option<Arc<crate::helper::Helper>>,
    /// This device's name.
    name: String,
    /// Where the key of the group's records is: "tpm", "secure-enclave" or
    /// "file"; empty in no group.
    keys_in: Mutex<String>,
    /// The open port for the group's other devices, 0 without one.
    port: AtomicU32,
    /// The way over the local network; unset in no group.
    lan: Mutex<Option<cbb_engine::cpb::lan::Lan>>,
    /// The thread that has this computer on the networks of its group.
    network: Mutex<Option<std::thread::JoinHandle<()>>>,
    /// The system said that this computer is elsewhere; that thread did not
    /// look yet.
    moved: AtomicBool,
    /// The port for the others, whether to search for them, and addresses to
    /// connect to besides (Config).
    reach: network::Reach,
    /// The networks where this computer met its group.
    networks: Arc<crate::networks::Networks>,
    /// This start erased a group of 0.6 (`cbb_engine::erase`), which status
    /// says while the device is in no group.
    left_old: bool,
    /// The commands this computer refused for a switch of its user, which its
    /// app offers to turn on.
    refusals: crate::refusals::Refusals,
    /// The signed release this device holds.
    releases: crate::releases::Releases,
    /// Held while an archive of it comes from another device.
    archives: Mutex<()>,
    /// The bug report of a panic before the last restart (src/bugs.rs).
    bugs: crate::bugs::Bugs,
}

static STOP: AtomicBool = AtomicBool::new(false);

/// An admin had the service restart: it stops with an error, after which
/// systemd starts it again.
static RESTART: AtomicBool = AtomicBool::new(false);
extern "C" fn on_signal(_: libc::c_int) {
    STOP.store(true, Ordering::SeqCst);
}

/// Has the service stop, as SIGTERM does; Windows' service manager asks
/// with it.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn request_stop() {
    STOP.store(true, Ordering::SeqCst);
}

/// Logs to the service's log file where it has one (crate::logfile), else
/// to standard error, which systemd or procd keeps.
pub fn log_line(s: &str) {
    if !crate::logfile::line(s) {
        eprintln!("{s}");
    }
}

/// Runs the service until SIGTERM or SIGINT.
pub fn run(cfg: Config) -> Result<()> {
    // SAFETY: the handler only stores to an atomic.
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
        #[cfg(unix)]
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
    std::fs::create_dir_all(&cfg.state_dir).context(cbb_core::en!("cannot create {}", cfg.state_dir.display()))?;
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(log_line);
    let note = crate::testbuild::version_note();
    if !note.is_empty() {
        log(&cbb_core::said!("cbb: a build for tests{note}: it reads the test hooks; never install it"));
    }
    // A panic ends the service (panic = "abort"); the hook keeps what broke
    // for the bug report after the restart (src/bugs.rs).
    crate::bugs::install(&cfg.state_dir);
    let left_old = cbb_engine::erase::group_of_0_6(&cfg.state_dir)
        .context(cbb_core::en!("cannot erase this device's group of 0.6"))?;
    if left_old {
        log(
            "cbb: this device was in a group of 0.6, which 0.7 does not run: it erased that group with its keys; make a new group and join it",
        );
    }
    let svc = Service::new(&cfg, log.clone(), left_old, None)?;
    {
        // The helper puts a keyboard that is on back on BlueZ.
        let p = svc.peripherals.clone();
        std::thread::spawn(move || p.status());
    }
    if let Some(h) = svc.helper.clone() {
        // Started at once, so that a helper that cannot run shows in the
        // log at the start rather than at the first request.
        let log = log.clone();
        std::thread::spawn(move || {
            if let Err(e) = h.hello() {
                log(&cbb_core::said!("cbb: {}", e.for_log()));
            }
        });
    }
    // Parts of copies on their way when the service last stopped.
    let _ = std::fs::remove_dir_all(cfg.state_dir.join("tmp"));
    // What a write cut short by a crash or a power cut left behind.
    crate::files::sweep(&cfg.state_dir);
    if svc.in_group() {
        svc.serve_network();
    } else {
        svc.forget_networks();
        log("cbb: this device is in no group yet; run cbb new or cbb pair");
    }
    {
        let elsewhere = svc.clone();
        let told = move || {
            elsewhere.is_elsewhere();
            true
        };
        crate::changes::follow(&*log, told);
    }
    let admin_socket = control::admin_socket(&cfg.socket);
    crate::confirm::install(&|l: &str| log(l), &cfg.state_dir);
    let mut sockets = Vec::new();
    let socket_name = PathBuf::from(&cfg.socket_name);
    let admin_socket_name = control::admin_socket(&socket_name);
    for (path, shown, admin) in [(&cfg.socket, &socket_name, false), (&admin_socket, &admin_socket_name, true)] {
        let (ln, sock) = listen(path, shown, admin)?;
        sockets.push(sock);
        let svc = svc.clone();
        std::thread::spawn(move || accept_control(ln, move |conn| svc.serve(conn, admin)));
    }

    {
        let svc = svc.clone();
        std::thread::spawn(move || svc.keep_offering());
    }
    {
        // A panic before this start: sent by itself when the user allowed
        // always, else asked about by the apps (status `bug`).
        let svc = svc.clone();
        std::thread::spawn(move || svc.bugs.start(&svc.device_names(), &*svc.log));
    }
    while !STOP.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_millis(100));
    }
    log("cbb: stopping");
    svc.leave_network();
    cbb_engine::Engine::close(svc.engine());
    // The answers on their way reach their callers.
    std::thread::sleep(Duration::from_millis(200));
    sockets.iter().for_each(Socket::remove);
    if RESTART.load(Ordering::SeqCst) {
        return Err(Error::msg(cbb_core::en!("restarting at the request of another device")));
    }
    Ok(())
}

/// How long a starting service waits for another one that still answers
/// on its control socket to go: a restart by procd (OpenWrt) or launchd
/// starts the new process before the old one has stopped.
const OLD_SERVICE_WAIT: Duration = Duration::from_secs(15);

/// Waits while another service answers at path, for OLD_SERVICE_WAIT at
/// most; an error if it still answers then, or if this one is stopping.
/// It holds one connection and connects again only after that one ends:
/// a connection the old service never takes stays in its queue, and
/// once the queue is full (128 on macOS) a new one is refused although
/// the old service still runs.
fn wait_for_old_service(path: &Path, shown: &Path) -> Result<()> {
    use std::io::{self, Read};
    let until = Instant::now() + OLD_SERVICE_WAIT;
    let mut held: Option<UnixStream> = None;
    loop {
        if held.is_none() {
            match UnixStream::connect(path) {
                Ok(c) => {
                    let _ = c.set_read_timeout(Some(Duration::from_millis(100)));
                    held = Some(c);
                }
                Err(_) => return Ok(()),
            }
        }
        if STOP.load(Ordering::SeqCst) || Instant::now() >= until {
            return Err(Error::msg(cbb_core::en!("another cbb service runs at {}", shown.display())));
        }
        // The old service sends nothing first: a read ends only by the
        // timeout while it runs, and with an end or an error once it went.
        let mut b = [0u8; 1];
        match held.as_ref().map(|mut c| c.read(&mut b)) {
            Some(Err(e)) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {}
            _ => {
                held = None;
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
}

/// A control socket this service made. It is removed when the service
/// stops only while it is still the one this service made, so a service
/// that stops late never removes the socket of the one started after it.
pub(crate) struct Socket {
    path: PathBuf,
    #[cfg(unix)]
    made: Option<(u64, u64, i64, i64)>,
}

impl Socket {
    #[cfg(unix)]
    /// The socket file's device, inode and time of making: an inode
    /// freed by the old socket may come back for the new one.
    fn id(path: &Path) -> Option<(u64, u64, i64, i64)> {
        use std::os::unix::fs::MetadataExt;
        std::fs::symlink_metadata(path).ok().map(|m| (m.dev(), m.ino(), m.mtime(), m.mtime_nsec()))
    }

    pub(crate) fn remove(&self) {
        #[cfg(unix)]
        if self.made.is_none() || Self::id(&self.path) != self.made {
            return;
        }
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Listens on the control socket on Windows, its folder's access list set
/// first (sys/acl_windows.rs).
#[cfg(windows)]
fn listen(path: &Path, shown: &Path, admin: bool) -> Result<(UnixListener, Socket)> {
    wait_for_old_service(path, shown)?;
    let ln = crate::sys::listen_windows(path, admin)?;
    Ok((ln, Socket { path: path.to_path_buf() }))
}

/// Listens on the control socket: mode 0660, in its own directory; the
/// admin socket gets mode 0600, for root and the service's user only.
/// Its errors name the socket as shown, the name messages give it.
#[cfg(unix)]
fn listen(path: &Path, shown: &Path, admin: bool) -> Result<(UnixListener, Socket)> {
    let shown_dir = shown.parent().unwrap_or(Path::new("."));
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).context(cbb_core::en!("cannot create {}", shown_dir.display()))?;
    }
    wait_for_old_service(path, shown)?;
    let _ = std::fs::remove_file(path);
    // The socket is made in a new directory that only the service can enter,
    // narrowed there and then moved into place, so nobody can connect before
    // its mode is right, whatever the umask.
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    let dir = path.parent().unwrap_or(Path::new("."));
    let tmp = dir.join(format!(".c{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&tmp)
        .context(cbb_core::en!("cannot create {}", shown_dir.join(format!(".c{}", std::process::id())).display()))?;
    let made = (|| {
        let tmp_path = tmp.join("s");
        let ln = UnixListener::bind(&tmp_path).context(cbb_core::en!("cannot listen at {}", shown.display()))?;
        std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(if admin { 0o600 } else { 0o660 }))
            .context(cbb_core::en!("cannot set the socket's mode"))?;
        let made = Socket::id(&tmp_path);
        std::fs::rename(&tmp_path, path).context(cbb_core::en!("cannot move the socket to {}", shown.display()))?;
        Ok((ln, Socket { path: path.to_path_buf(), made }))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    made
}

fn kind_of(s: &str) -> Result<Kind> {
    match s {
        "" | "text" => Ok(Kind::Text),
        "secret" => Ok(Kind::Secret),
        _ => Err(Error::msg(cbb_core::en!("unknown kind {}", format!("{:?}", s)))),
    }
}

fn via_of(s: &str) -> Result<Via> {
    match s {
        "" | "copy" => Ok(Via::Copy),
        "phone" => Ok(Via::Phone),
        "universal-clipboard" => Ok(Via::Universal),
        _ => Err(Error::msg(cbb_core::en!("unknown via {}", format!("{:?}", s)))),
    }
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        // A write of images or files goes as kind media (watch); elsewhere
        // such a copy is its text.
        Kind::Text | Kind::Media => "text",
        Kind::Secret => "secret",
    }
}

fn via_name(v: Via) -> &'static str {
    match v {
        Via::Copy => "copy",
        Via::Phone => "phone",
        Via::Universal => "universal-clipboard",
    }
}

impl Service {
    /// A service on cfg's state directory, in the group `start` gives it or
    /// in none.
    fn new(
        cfg: &Config,
        log: Arc<dyn Fn(&str) + Send + Sync>,
        left_old: bool,
        start: Option<cbb_engine::cpb::Start>,
    ) -> Result<Arc<Service>> {
        let releases =
            crate::releases::Releases::open(&cfg.state_dir, crate::update::release_roots(), uptime::wall_ms(), &*log);
        let networks_log = log.clone();
        let svc = Arc::new_cyclic(|me: &std::sync::Weak<Service>| Service {
            engine: OnceLock::new(),
            followed: pairing::Followed::new(me.clone()),
            processes: processes::Processes::default(),
            #[cfg(test)]
            copies: Mutex::default(),
            clipboard: clipboard::Clipboard::default(),
            watchers: Mutex::new(Vec::new()),
            api: api::Api::default(),
            sendings: Arc::default(),
            prompts: crate::confirm::Pace::new(),
            #[cfg(unix)]
            agents: chip::Agents::new(log.clone()),
            grants: Mutex::new(HashMap::new()),
            peripherals: Arc::new(crate::peripheral::Peripherals::new(&cfg.state_dir, &cfg.name)),
            next_watcher: AtomicUsize::new(0),
            pastes: Mutex::new(remotepaste::Limiter::default()),
            acts: Mutex::new(remotepaste::Limiter::default()),
            pending: Mutex::new(None),
            latest: Mutex::new(1),
            fetch_failed: Mutex::default(),
            limits: Mutex::new(copies::Limits::load(&cfg.state_dir).unwrap_or_else(|e| {
                log(&cbb_core::said!("cbb: {}; the largest copy is the default", e.for_log()));
                copies::Limits::default()
            })),
            state_dir: cfg.state_dir.clone(),
            log: log.clone(),
            helper: crate::helper::shared(),
            keys_in: Mutex::default(),
            port: AtomicU32::new(0),
            lan: Mutex::default(),
            network: Mutex::default(),
            moved: AtomicBool::new(false),
            reach: network::Reach { port: cfg.port, mdns: cfg.mdns, peers: cfg.peers.clone() },
            networks: Arc::new(crate::networks::Networks::open(
                &cfg.state_dir,
                Box::new(crate::networks::System),
                Box::new(move |l: &str| networks_log(&cbb_core::said!("cbb: {}", l))),
            )),
            name: cfg.name.clone(),
            left_old,
            refusals: crate::refusals::Refusals::default(),
            releases,
            archives: Mutex::default(),
            bugs: crate::bugs::Bugs::new(&cfg.state_dir),
        });
        let start = start.map(Ok).or_else(|| {
            let vault = crate::vault::Hardware::here(svc.log.clone());
            #[cfg(feature = "testhooks")]
            testgroup::asked(&svc.state_dir, &vault, &*svc.log);
            svc.saved_group(&vault)
        });
        let engine = svc.open_engine(start);
        let _ = svc.engine.set(engine);
        Ok(svc)
    }

    /// cbb action enable and disable: only this device's own user sets its
    /// actions, on the admin socket.
    fn set_action(&self, h: &Header) -> Result<Message> {
        self.needs_group()?;
        let [a] = h.actions.as_slice() else {
            return Err(Error::msg(cbb_core::en!("set one quick action at a time")));
        };
        let by = actions::parse_kinds(&a.by.join(","))?;
        let mut set = actions::load(&self.state_dir)?;
        let command = if !a.command.is_empty() {
            if let Some(why) = actions::check_own(&a.name, &a.command) {
                return Err(Error::msg(why));
            }
            if !set.has(&a.name) && set.own().len() >= actions::MAX_OWN {
                return Err(Error::msg(cbb_core::en!(
                    "this device has {} actions of its user's own already, the most it keeps",
                    actions::MAX_OWN
                )));
            }
            a.command.clone()
        } else if actions::PRESETS.contains(&a.name.as_str()) {
            Vec::new()
        } else if set.has(&a.name) {
            set.get(&a.name).command // enable or disable keeps it
        } else {
            return Err(Error::msg(cbb_core::en!(
                "this device has no action {}; the presets are {}, and cbb action add adds your own",
                format!("{:?}", a.name),
                actions::PRESETS.join(", ")
            )));
        };
        set.set(actions::Action { name: a.name.clone(), on: a.on, by: by.clone(), any_key: a.any_key, command });
        self.save_actions(&set).map_err(|e| e.context(cbb_core::en!("saving the quick actions")))?;
        if a.on {
            self.refusals.lifted_for(refusal::ACTION_OFF, &a.name);
        }
        if a.on && a.any_key {
            self.refusals.lifted_for(refusal::ACTION_KEY_IN_FILE, &a.name);
        }
        self.notices_changed();
        (self.log)(&cbb_core::said!(
            "cbb: the action {} is {} here (by {by:?}, any key {})",
            a.name,
            if a.on { "on" } else { "off" },
            a.any_key
        ));
        Ok(self.action_reply(&set))
    }

    /// cbb action remove: the user's own action goes.
    fn remove_action(&self, h: &Header) -> Result<Message> {
        self.needs_group()?;
        let mut set = actions::load(&self.state_dir)?;
        if !set.remove(&h.name) {
            if actions::PRESETS.contains(&h.name.as_str()) {
                return Err(Error::msg(cbb_core::en!(
                    "{} is a preset, which stays; cbb action disable {} turns it off",
                    h.name,
                    h.name
                )));
            }
            return Err(Error::msg(cbb_core::en!(
                "this device has no action of its user's own named {}",
                format!("{:?}", h.name)
            )));
        }
        self.save_actions(&set).map_err(|e| e.context(cbb_core::en!("saving the quick actions")))?;
        (self.log)(&cbb_core::said!("cbb: the action {} is removed here", h.name));
        Ok(self.action_reply(&set))
    }

    fn action_reply(&self, set: &actions::Settings) -> Message {
        let status = Status { actions: action_status(set), ..Default::default() };
        control::reply(Header { status: Some(status), ..Default::default() }, Vec::new())
    }

    /// Remote paste here, for the status: the switches and the targets that
    /// run.
    fn paste_status(&self) -> Option<control::Paste> {
        let set = remotepaste::load(&self.state_dir).ok()?;
        let mut targets: Vec<String> =
            self.watchers.lock().unwrap().iter().filter(|w| !w.target.is_empty()).map(|w| w.target.clone()).collect();
        targets.extend(self.peripherals.status().map(|p| p.targets).unwrap_or_default());
        targets.sort();
        targets.dedup();
        Some(control::Paste {
            on: set.on,
            enter: set.enter,
            console: set.console,
            no_lock_check: set.no_lock_check,
            targets,
        })
    }

    fn set_receive(&self, h: &Header) -> Result<Message> {
        match h.name.as_str() {
            "on" | "off" => {}
            n => return Err(Error::msg(cbb_core::en!("remote paste is on or off, not {}", format!("{:?}", n)))),
        }
        if h.name == "on" && (!h.device.is_empty() || h.all) {
            return Err(Error::msg(cbb_core::en!("only a device's own user turns remote paste on there")));
        }
        if h.name == "off" && (h.enter || h.console || h.no_lock_check) {
            return Err(Error::msg(cbb_core::en!("-enter, -console and -no-lock-check go with on")));
        }
        self.needs_group()?;
        if h.name == "off" {
            self.paste_off(h)?;
            let status = Status { paste: self.paste_status(), ..Default::default() };
            return Ok(control::reply(Header { status: Some(status), ..Default::default() }, Vec::new()));
        }
        let set =
            remotepaste::Settings { on: true, enter: h.enter, console: h.console, no_lock_check: h.no_lock_check };
        self.save_paste(set).map_err(|e| e.context(cbb_core::en!("saving the remote paste settings")))?;
        let on = [(true, refusal::PASTE_OFF), (set.enter, refusal::ENTER_OFF), (set.console, refusal::CONSOLE_OFF)];
        on.iter().filter(|(on, _)| *on).for_each(|(_, word)| self.refusals.lifted(word));
        self.notices_changed();
        (self.log)(&cbb_core::said!(
            "cbb: remote paste is {} here (enter {}, console {}, no lock check {})",
            h.name,
            set.enter,
            set.console,
            set.no_lock_check
        ));
        let status = Status { paste: self.paste_status(), ..Default::default() };
        Ok(control::reply(Header { status: Some(status), ..Default::default() }, Vec::new()))
    }

    /// Passes a write the engine decided on to every watcher that holds a
    /// clipboard; with none, it waits for the next one.
    fn deliver(&self, w: WriteReq) {
        // The watchers stay locked until the write waits, so that one that
        // comes meanwhile (watch) finds it.
        let mut ws = self.watchers.lock().unwrap();
        if !Self::send_write(&mut ws, &w) {
            *self.pending.lock().unwrap() = Some(w);
        }
    }

    /// Sends the write to each watcher that holds a clipboard; reports
    /// whether there is such a watcher.
    fn send_write(ws: &mut Vec<Watcher>, w: &WriteReq) -> bool {
        let mut boards = false;
        ws.retain(|x| {
            if !x.board {
                return true;
            }
            boards = true;
            let Some(w) = w.to(x.takes) else { return true };
            !matches!(x.tx.try_send(ToWatcher::Write(w)), Err(mpsc::TrySendError::Disconnected(_)))
        });
        boards
    }

    /// Whether the request h, which came on conn (the admin socket when
    /// admin, accepted at `accepted`), may run: on the control socket an
    /// operation that changes the group needs the user at the screen to
    /// confirm it with the system's prompt (confirm.rs), where this system
    /// has one, one prompt of a user at a time. The JSON requests and the
    /// app API's go through the same gate.
    fn gate(&self, out: &UnixStream, h: &Header, payload: &[u8], admin: bool, accepted: u64) -> Result<()> {
        // The device's consent to send its bug reports is the user's at the
        // screen to give or take back, not any program's in the group.
        if !consent_taken(admin, &h.op, || peer::may_take(peer::uid(out), DESKTOP, peer::at_screen_surely)) {
            return Err(Error::msg(cbb_core::en!(
                "{} answers this device's bug report, which only the user at the screen does",
                format!("{:?}", h.op)
            )));
        }
        if !control::needs_admin(h) || admin {
            return Ok(());
        }
        #[cfg(unix)]
        if self.chip_confirms(h) {
            return crate::confirm::action_fits(h);
        }
        let user = peer::uid(out).map(|u| u.to_string()).unwrap_or_default();
        let res = if crate::confirm::supported() {
            self.prompts.begin(&user, Instant::now()).and_then(|()| {
                let res = crate::confirm::check(out, h, payload, accepted);
                self.prompts.end(&user, &res, Instant::now());
                res
            })
        } else {
            Err(Error::msg(cbb_core::en!(
                "{} changes the group, so the service takes it only on its admin socket, which only the administrator reaches",
                format!("{:?}", h.op)
            )))
        };
        res?;
        (self.log)(&cbb_core::said!("cbb: {} confirmed by the user {user} at the screen", crate::confirm::action(h)));
        Ok(())
    }

    fn serve(self: &Arc<Self>, mut conn: UnixStream, admin: bool) {
        // When the connection came, which a confirmation checks the calling
        // process against (confirm::check).
        let accepted = crate::confirm::clock();
        let mut out = match conn.try_clone() {
            Ok(c) => c,
            Err(_) => return,
        };
        // A connection waits for its first request this long at most.
        let _ = conn.set_read_timeout(Some(FIRST_REQUEST_TIME));
        let idle = conn.try_clone();
        // The app API's frames begin with a zero byte, the JSON headers
        // with "{" (docs/api.md, "The engine in the service").
        let mut first = [0u8; 1];
        if !matches!(std::io::Read::read(&mut conn, &mut first), Ok(1)) {
            return;
        }
        if first[0] == api::FRAME_MARK {
            api::serve(self, conn, out, admin, accepted);
            return;
        }
        let mut r = control::Reader::after(first[0], conn);
        let mut m = match r.read() {
            Ok(Some(m)) => m,
            _ => return,
        };
        if let Ok(c) = idle {
            let _ = c.set_read_timeout(None);
        }
        // Confirming itself (confirm.rs): the challenge to sign, and on the
        // admin socket a user's key.
        if m.header.op == crate::confirm::OP_CHALLENGE || m.header.op == crate::confirm::OP_REGISTER {
            // A user's key is registered only on the admin socket: no
            // confirmation stands in for it.
            let answer = if admin || m.header.op == crate::confirm::OP_CHALLENGE {
                crate::confirm::answer(&out, &m.header).unwrap_or_else(|e| control::failure(&e))
            } else {
                control::failure(&Error::msg(cbb_core::en!(
                    "{} is taken only on the admin socket, which only the administrator reaches",
                    format!("{:?}", m.header.op)
                )))
            };
            let _ = control::write(&mut out, &answer);
            return;
        }
        if let Err(e) = self.gate(&out, &m.header, &m.payload, admin, accepted) {
            let _ = control::write(&mut out, &control::failure(&e));
            return;
        }
        if m.header.op == "watch" {
            self.watch(m, r, out);
            return;
        }
        #[cfg(unix)]
        if m.header.op == control::op::OWNER_KEY {
            let answer = out.try_clone();
            if let (Err(e), Ok(mut answer)) = (self.agents.serve(r.rest(), out), answer) {
                let _ = control::write(&mut answer, &control::failure(&e));
            }
            return;
        }
        if matches!(m.header.op.as_str(), "copy_media" | "copied_media" | "send_media") {
            let mut sends = true;
            let by = progress::By { who: peer::uid(&out), hears: m.header.moved.and_then(|_| out.try_clone().ok()) };
            let answer = match self.take_media(&m, &mut r, by, &mut sends) {
                Ok(answer) => answer,
                Err(e) => {
                    (self.log)(&cbb_core::said!("cbb: {}: {}", m.header.op, e.for_log()));
                    // What the client still sends is read before the answer,
                    // so that closing the socket does not reset it.
                    if sends {
                        drain(&out, &mut r);
                    }
                    control::failure(&e)
                }
            };
            let _ = control::write(&mut out, &answer);
            return;
        }
        if m.header.op == "keys" {
            let answer = if peer::uid(&out).is_some_and(peer::privileged) {
                self.take_keys(&m.header.keys, &m.header.name, &m.header.value)
                    .map(|()| control::reply(Header::default(), Vec::new()))
                    .unwrap_or_else(|e| control::failure(&e))
            } else {
                control::failure(&Error::msg(cbb_core::en!("only the uinput helper, as root, asks for a paste's keys")))
            };
            let _ = control::write(&mut out, &answer);
            return;
        }
        if m.header.op == "release_file" {
            let answer = match self.receive_release_file(&m, &mut r) {
                Ok(()) => control::reply(Header::default(), Vec::new()),
                Err(e) => {
                    (self.log)(&cbb_core::said!("cbb: release-file: {}", e.for_log()));
                    drain(&out, &mut r);
                    control::failure(&e)
                }
            };
            let _ = control::write(&mut out, &answer);
            return;
        }
        if m.header.op == "release_get" {
            if let Err(e) = self.send_release_file(&m.header.value, &mut out) {
                (self.log)(&cbb_core::said!("cbb: release-get: {}", e.for_log()));
                let _ = control::write(&mut out, &control::failure(&e));
            }
            return;
        }
        if m.header.op == "paste_media" {
            if let Err(e) = self.paste_media(&mut out, &m.header.value) {
                (self.log)(&cbb_core::said!("cbb: paste-media: {}", e.for_log()));
                let _ = control::write(&mut out, &control::failure(&e));
            }
            return;
        }
        let answer = self.with_process(
            &mut m,
            || peer::uid(&out),
            |m| {
                #[cfg(unix)]
                return chip::during(&m.header, || self.request(m));
                #[cfg(not(unix))]
                self.request(m)
            },
        );
        let answer = match answer {
            Ok(a) => a,
            Err(e) => {
                (self.log)(&cbb_core::said!("cbb: {}: {}", m.header.op, e.for_log()));
                control::failure(&e)
            }
        };
        let _ = control::write(&mut out, &answer);
    }

    /// Takes an archive of the release held from cbb update, which
    /// installed it (Go's receiveReleaseFile): Value its SHA-256 and Part
    /// its size, its bytes in data messages; it must be listed, whole and
    /// match its hash.
    fn receive_release_file(&self, m: &Message, r: &mut control::Reader<UnixStream>) -> Result<()> {
        use std::io::Write;
        let releases = &self.releases;
        let sha = m.header.value.to_ascii_lowercase();
        let now = uptime::wall_ms();
        let a = releases
            .file(&sha, now)
            .ok_or_else(|| Error::msg(cbb_core::en!("the release this device holds lists no such file")))?;
        if m.header.part.as_ref().map(|p| p.size) != Some(a.size) {
            return Err(Error::msg(cbb_core::en!("{} is {} bytes, not as said", a.name, a.size)));
        }
        let tmp = releases.files_dir()?.join(format!(".part-{}", files::random_name()));
        let res = (|| {
            let mut f = std::fs::File::create(&tmp).context(cbb_core::en!("cannot keep the archive"))?;
            let mut got: i64 = 0;
            while got < a.size {
                let d = r.read()?.filter(|d| d.header.op == "data" && !d.payload.is_empty());
                let d = d.filter(|d| i64::try_from(d.payload.len()).is_ok_and(|n| n <= a.size - got));
                let d = d.ok_or_else(|| Error::msg(cbb_core::en!("the bytes of {} did not come as said", a.name)))?;
                f.write_all(&d.payload).context(cbb_core::en!("cannot keep the archive"))?;
                got += d.payload.len() as i64;
            }
            drop(f);
            releases.keep_file(&sha, &tmp, now)
        })();
        let _ = std::fs::remove_file(&tmp);
        res?;
        self.engine().release_changed();
        Ok(())
    }

    /// Answers release-get (Go's sendReleaseFile): the archive of the
    /// release held whose SHA-256 is sha, as a part and its bytes, then done.
    /// One that is not here comes from another device of the group first.
    fn send_release_file(&self, sha: &str, out: &mut UnixStream) -> Result<()> {
        use std::io::Read;
        let sha = sha.to_ascii_lowercase();
        self.archive_from_group(&sha)?;
        let releases = &self.releases;
        let path = releases.path_of(&sha);
        let mut f = std::fs::File::open(&path).context(cbb_core::en!("this device does not hold the file"))?;
        let size = releases
            .held(&sha, uptime::wall_ms())
            .ok_or_else(|| Error::msg(cbb_core::en!("the file left this device")))?;
        let reply = |h: Header, payload: Vec<u8>| Message::new(Header { op: "reply".into(), ..h }, payload);
        let part = control::Part { size: size as i64, ..Default::default() };
        control::write(out, &reply(Header { part: Some(part), ..Default::default() }, Vec::new()))?;
        let mut buf = vec![0; 1 << 20];
        let mut sent = 0u64;
        while sent < size {
            let n = f.read(&mut buf).context(cbb_core::en!("cannot read the archive"))?;
            if n == 0 {
                return Err(Error::msg(cbb_core::en!("the archive changed its size")));
            }
            sent += n as u64;
            control::write(out, &reply(Header::default(), buf[..n].to_vec()))?;
        }
        control::write(out, &reply(Header { done: true, ..Default::default() }, Vec::new()))
    }

    /// Images and files in cbb status and cbb config.
    fn media_status(&self) -> control::Media {
        let l = *self.limits.lock().unwrap();
        control::Media { max_copy: l.home, max_copy_away: l.away, failed: self.fetch_failed.lock().unwrap().clone() }
    }

    fn request(&self, m: &Message) -> Result<Message> {
        if let Some(answer) = self.group_request(m) {
            return answer;
        }
        let h = &m.header;
        match h.op.as_str() {
            // Shows this device's settings, or sets the setting name to
            // value: max-copy or max-copy-away.
            "config" => {
                if !h.name.is_empty() {
                    let l = copies::Limits::set(&self.state_dir, &h.name, &h.value)?;
                    *self.limits.lock().unwrap() = l;
                    self.carries_changed();
                    (self.log)(&cbb_core::said!(
                        "cbb: the largest copy is {} on the local network and {} over the internet now",
                        copies::size_text(l.home),
                        copies::size_text(l.away)
                    ));
                }
                let status = Status { media: Some(self.media_status()), ..Default::default() };
                Ok(control::reply(Header { status: Some(status), ..Default::default() }, Vec::new()))
            }
            // The version the service runs, in a group or not: cbb update's
            // check that the new one started.
            "version" => Ok(control::reply(
                Header {
                    status: Some(Status {
                        role: "member".into(),
                        os: crate::admin::os_name().into(),
                        version: VERSION.into(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                Vec::new(),
            )),
            "status" => Ok(control::reply(Header { status: Some(self.status()?), ..Default::default() }, Vec::new())),
            "paste_receive" => self.set_receive(h),
            "keyboard" | "remote" => {
                let p = self.peripherals.serve(&h.op, h, &m.payload)?;
                // With the paste targets, which a TV that pastes joins, as
                // Go's status.
                let status =
                    Status { keyboard: p.keyboard, tvs: p.tvs, paste: self.paste_status(), ..Default::default() };
                Ok(control::reply(Header { status: Some(status), done: true, ..Default::default() }, Vec::new()))
            }
            "action_set" => self.set_action(h),
            "action_remove" => self.remove_action(h),
            // The bug report of the panic before the last restart
            // (docs/core-api.md, "Bug reports"): what the core made of it,
            // the user's Allow (payload `{"always"}`) or Cancel.
            "bug" => {
                let names = self.device_names();
                let data = match self.bugs.offer(&names)? {
                    Some(o) => serde_json::to_vec(&o).context(cbb_core::en!("cannot encode the report"))?,
                    None => Vec::new(),
                };
                Ok(control::reply(Header { done: true, ..Default::default() }, data))
            }
            "bug_allow" => {
                let always = serde_json::from_slice::<serde_json::Value>(&m.payload)
                    .ok()
                    .and_then(|v| v.get("always").and_then(serde_json::Value::as_bool))
                    .unwrap_or(false);
                let names = self.device_names();
                self.bugs.allow(always, &names)?;
                Ok(control::reply(Header { done: true, ..Default::default() }, Vec::new()))
            }
            "bug_cancel" => {
                self.bugs.cancel();
                Ok(control::reply(Header { done: true, ..Default::default() }, Vec::new()))
            }
            // The signed release cbb update fetched, kept here.
            "release" => serde_json::from_slice::<Box<serde_json::value::RawValue>>(&m.payload)
                .map_err(|e| Error::with(cbb_core::en!("the request carries no release"), e))
                .and_then(|set| self.releases.take(&set, uptime::wall_ms()))
                .inspect(|new| {
                    if *new {
                        self.engine().release_changed();
                    }
                })
                .map(|_| control::reply(Header::default(), Vec::new())),
            "release_held" => self
                .releases
                .current(uptime::wall_ms())
                .ok_or_else(|| Error::msg(cbb_core::en!("this device holds no signed release")))
                .map(|set| control::reply(Header::default(), set.get().as_bytes().to_vec())),
            // The files the group's other devices want of this one: none. Each
            // takes an archive from a device that has it, or from a server.
            "release_want" => Ok(control::reply(Header::default(), b"null".to_vec())),
            op => Err(Error::msg(cbb_core::en!("unknown operation {}", format!("{:?}", op)))),
        }
    }

    /// Serves a watcher: what it reports goes to the engine, the writes the
    /// engine decides on go to it, and so do the remote pastes for the
    /// target it offers, each answered with injected.
    fn watch(&self, m: Message, mut r: control::Reader<UnixStream>, mut out: UnixStream) {
        if let Err(e) = self.needs_group() {
            let _ = control::write(&mut out, &control::failure(&e));
            return;
        }
        let mut target = match m.header.inject.as_str() {
            t @ ("" | DESKTOP | TMUX | CONSOLE | NEXT) => t.to_string(),
            t => {
                (self.log)(&cbb_core::said!("cbb: a watcher offers the paste target {t:?}, which is not known"));
                String::new()
            }
        };
        // Whether the user is at the screen is asked at each paste; a user
        // the system does not name, or a console helper that is not root,
        // never takes one.
        let mut act = m.header.act;
        let takes = media::Forms { images: m.header.images, files: m.header.files, html: m.header.html };
        let uid = if target.is_empty() && !act && !takes.files { None } else { peer::uid(&out) };
        let keyboard = target == CONSOLE || target == NEXT;
        if !target.is_empty() && (uid.is_none() || keyboard && !uid.is_some_and(peer::privileged)) {
            (self.log)(&cbb_core::said!(
                "cbb: a watcher offers the paste target {target} as a user that may not take it; it gets no remote pastes"
            ));
            target.clear();
        }
        // Remote pastes and quick actions go only to CBB's own programs
        // (crate::clients), as the app API does.
        if (!target.is_empty() || act)
            && let Err(why) = crate::clients::check(&out)
        {
            (self.log)(&cbb_core::said!(
                "cbb: a watcher offers remote pastes or quick actions from a program that is not CBB's own ({why}); it gets neither"
            ));
            target.clear();
            act = false;
        }
        if act && uid.is_none() {
            (self.log)(
                "cbb: a watcher offers to run the quick actions as a user the system does not name; it runs none",
            );
            act = false;
        }
        let board = !m.header.paste_only && target != TMUX && !keyboard;
        // A write decided while no watcher was connected, if the member's
        // own text is still that, goes to this watcher in place of the
        // stale text its clipboard holds, as Go's. The watcher is in the
        // list before its request is answered: from then on it misses none.
        let (tx, rx) = mpsc::sync_channel::<ToWatcher>(WATCH_QUEUE);
        let id = self.next_watcher.fetch_add(1, Ordering::SeqCst);
        let latest = self.latest.lock().unwrap();
        let mut ws = self.watchers.lock().unwrap();
        // What was written before it came is no write that it has not seen.
        let seq = *latest;
        let missed = if board {
            self.pending.lock().unwrap().take().filter(|w| self.clipboard.still(&w.text, w.kind))
        } else {
            None
        };
        if board
            && missed.is_none()
            && let (Ok(text), Ok(kind)) = (String::from_utf8(m.payload), kind_of(&m.header.kind))
        {
            self.clipboard.is(&text, kind);
        }
        if let Some(w) = missed.and_then(|w| w.to(takes)) {
            let _ = tx.try_send(ToWatcher::Write(w));
        }
        ws.push(Watcher { id, target: target.clone(), board, uid, act, takes, tx });
        drop(ws);
        drop(latest);
        if control::write(&mut out, &Message::new(Header { op: "reply".into(), seq, ..Default::default() }, Vec::new()))
            .is_err()
        {
            self.watchers.lock().unwrap().retain(|w| w.id != id);
            return;
        }
        let waiting: Arc<Mutex<Waiting>> = Arc::default();
        {
            let waiting = waiting.clone();
            std::thread::spawn(move || {
                let mut seq = 0;
                while let Ok(o) = rx.recv() {
                    let m = match o {
                        ToWatcher::Write(w) => Message::new(
                            Header {
                                op: "write".into(),
                                kind: if w.media.is_some() { "media" } else { kind_name(w.kind) }.into(),
                                via: if w.via == Via::Copy { String::new() } else { via_name(w.via).into() },
                                seq: w.seq,
                                ttl_ms: w.ttl.map(|d| d.as_millis() as i64).unwrap_or(0),
                                ..Default::default()
                            },
                            w.text.into_bytes(),
                        ),
                        ToWatcher::Inject(i) => {
                            seq += 1;
                            waiting.lock().unwrap().insert(seq, i.done);
                            Message::new(
                                Header {
                                    op: "inject".into(),
                                    seq,
                                    method: i.method,
                                    enter: i.enter,
                                    no_lock_check: i.no_lock_check,
                                    keys: i.keys,
                                    kind: i.kind,
                                    name: i.name,
                                    ..Default::default()
                                },
                                i.text.into_bytes(),
                            )
                        }
                        ToWatcher::Act(a) => {
                            seq += 1;
                            waiting.lock().unwrap().insert(seq, a.done);
                            Message::new(
                                Header {
                                    op: "act".into(),
                                    seq,
                                    name: a.name,
                                    command: a.command,
                                    ..Default::default()
                                },
                                Vec::new(),
                            )
                        }
                        ToWatcher::Files => {
                            Message::new(Header { op: "files".into(), ..Default::default() }, Vec::new())
                        }
                    };
                    if control::write(&mut out, &m).is_err() {
                        // The paste waiting, if any, hears that the
                        // connection closed.
                        waiting.lock().unwrap().clear();
                        return;
                    }
                }
            });
        }
        if board && takes.files && !self.engine().files().is_empty() {
            self.offer_files();
        }
        while let Ok(Some(m)) = r.read() {
            if m.header.op == "injected" || m.header.op == "acted" {
                if let Some(done) = waiting.lock().unwrap().remove(&m.header.seq) {
                    let _ = done.try_send(injected(&m.header));
                }
                continue;
            }
            if !board {
                (self.log)(&cbb_core::said!(
                    "cbb: the {target} paste target sent {:?}, which it does not send",
                    m.header.op
                ));
                continue;
            }
            let text = String::from_utf8(m.payload).unwrap_or_default();
            let (Ok(kind), Ok(via)) = (kind_of(&m.header.kind), via_of(&m.header.via)) else {
                (self.log)(&cbb_core::said!(
                    "cbb: a watcher reported an unknown kind {:?} or via {:?}",
                    m.header.kind,
                    m.header.via
                ));
                continue;
            };
            match m.header.op.as_str() {
                "copied" => {
                    if let Err(e) = self.copied(&text, kind, via, seen(&m.header)) {
                        (self.log)(&cbb_core::said!("cbb: a copy from a watcher: {}", e.for_log()));
                    }
                }
                "clipboard" => self.clipboard.is(&text, kind),
                op => (self.log)(&cbb_core::said!("cbb: a watcher sent {op:?}")),
            }
        }
        // Its sender goes, so the writer ends; the pastes waiting hear that
        // the connection closed.
        self.watchers.lock().unwrap().retain(|w| w.id != id);
        waiting.lock().unwrap().clear();
    }
}

/// The last write that the clipboard of a watcher had when it sent `h`. One that
/// does not say had them all.
fn seen(h: &Header) -> u64 {
    if h.seq == 0 { u64::MAX } else { h.seq }
}

/// The status and reason of an injected answer, as a full member reads it.
fn injected(h: &Header) -> Ended {
    if h.error.is_empty() {
        return Ended { status: "done".into(), ..Default::default() };
    }
    let status = if h.refused { "refused" } else { "failed" };
    let reason = if h.detail.is_empty() { h.error.clone() } else { format!("{}: {}", h.error, h.detail) };
    // Only a word of the catalogue goes on to the sender; a target's
    // other word is none.
    let why = if h.refused && cbb_core::refusal::ALL.contains(&h.why.as_str()) { h.why.clone() } else { String::new() };
    Ended { status: status.into(), reason, why }
}

/// How a paste target or a session's action ended: done, refused or
/// failed; the reason for the log and the sender's details; and the word
/// of the catalogue a refusal is (`cbb_core::refusal`), empty for none.
#[derive(Debug, Default, Clone, PartialEq)]
struct Ended {
    status: String,
    reason: String,
    why: String,
}

/// The presets as cbb action shows them.
fn action_status(set: &actions::Settings) -> Vec<control::Action> {
    set.all()
        .into_iter()
        .map(|a| control::Action { name: a.name, on: a.on, by: a.by, any_key: a.any_key, command: a.command })
        .collect()
}

/// One user's open connections to a control socket at most, so that one
/// user of the group cannot use up the service's threads; a user's watchers
/// and commands need a few.
const MAX_CONTROL_PER_USER: usize = 64;

/// Takes the connections to a control socket and serves each on a thread of
/// its own, closing one of a user who has MAX_CONTROL_PER_USER open.
fn accept_control(ln: UnixListener, serve: impl Fn(UnixStream) + Send + Sync + 'static) {
    let serve = Arc::new(serve);
    let users = Arc::new(ControlUsers::default());
    for conn in ln.incoming().flatten() {
        let user = crate::peer::uid(&conn);
        if !users.add(user) {
            continue; // drops conn
        }
        let (serve, users) = (serve.clone(), users.clone());
        std::thread::spawn(move || {
            serve(conn);
            users.done(user);
        });
    }
}

/// Reads what a client still sends, to its last part or for a while.
fn drain(out: &UnixStream, r: &mut control::Reader<UnixStream>) {
    if let Ok(c) = out.try_clone() {
        let _ = c.set_read_timeout(Some(Duration::from_secs(5)));
    }
    while let Ok(Some(m)) = r.read() {
        if m.header.op == "part" && m.header.done {
            break;
        }
    }
}

/// How long a control connection may wait before its first request.
const FIRST_REQUEST_TIME: Duration = Duration::from_secs(30);

/// The open connections of each user of a control socket.
#[derive(Default)]
struct ControlUsers(Mutex<HashMap<Option<crate::peer::Who>, usize>>);

impl ControlUsers {
    fn add(&self, user: Option<crate::peer::Who>) -> bool {
        let mut n = self.0.lock().unwrap();
        let c = n.entry(user).or_default();
        if *c >= MAX_CONTROL_PER_USER {
            return false;
        }
        *c += 1;
        true
    }

    fn done(&self, user: Option<crate::peer::Who>) {
        let mut n = self.0.lock().unwrap();
        if let Some(c) = n.get_mut(&user) {
            *c -= 1;
            if *c == 0 {
                n.remove(&user);
            }
        }
    }
}

/// Whether the service takes op from its caller: an answer to this
/// device's bug report only on the admin socket or from the user at the
/// screen (at_screen), anything else here.
fn consent_taken(admin: bool, op: &str, at_screen: impl FnOnce() -> peer::Verdict) -> bool {
    admin || !control::is_consent_op(op) || at_screen() == peer::Verdict::Allowed
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_paste_waits_for_the_typing_it_may_fall_back_to() {
        use super::{FIELD_WAIT, INJECT_WAIT, PASTE_TYPED, TYPE_WAIT, inject_wait};
        assert_eq!(inject_wait("type", 10), INJECT_WAIT + TYPE_WAIT * 10);
        assert_eq!(inject_wait("paste", 10), INJECT_WAIT + FIELD_WAIT + TYPE_WAIT * 10);
        assert_eq!(inject_wait("paste", 1 << 20), INJECT_WAIT + FIELD_WAIT + TYPE_WAIT * PASTE_TYPED as u32);
    }

    #[cfg(unix)]
    use super::orders::{act_takers, grant_keys, paste_takers, take_keys};
    #[cfg(unix)]
    use super::{CONSOLE, DESKTOP, TMUX, peer};

    /// Users that the tests' fake system names, far from real accounts', as
    /// Go's uidAtScreen and friends.
    #[cfg(unix)]
    const AT_SCREEN: peer::Who = 2_000_000_000;
    #[cfg(unix)]
    const AWAY: peer::Who = 2_000_000_001;
    #[cfg(unix)]
    const UNKNOWN: peer::Who = 2_000_000_002;

    #[cfg(unix)]
    fn fake_screen(uid: peer::Who, _: &str) -> peer::Verdict {
        match uid {
            AT_SCREEN => peer::Verdict::Allowed,
            UNKNOWN => peer::Verdict::Unchecked,
            _ => peer::Verdict::Refused,
        }
    }

    /// As Go's TestPasteTargetUser: pastes go only to the user at the
    /// screen, a console's only to root, a secret only where the system
    /// tells who is at the screen, and none to another user or to a
    /// connection whose user the system does not name.
    #[cfg(unix)]
    #[test]
    fn paste_goes_to_the_user_at_the_screen() {
        let t = |target: &str, uid: Option<peer::Who>, n: u8| (target.to_string(), uid, n);
        let others = vec![t(DESKTOP, Some(AWAY), 1), t(CONSOLE, Some(AWAY), 2), t(TMUX, None, 3)];
        let why = paste_takers(others.clone(), false, fake_screen).unwrap_err();
        assert!(why.contains("not at the screen"), "{why}");

        let mut unknown = others.clone();
        unknown.push(t(DESKTOP, Some(UNKNOWN), 4));
        let got: Vec<u8> =
            paste_takers(unknown.clone(), false, fake_screen).unwrap().into_iter().map(|x| x.2).collect();
        assert_eq!(got, [4]);
        let why = paste_takers(unknown.clone(), true, fake_screen).unwrap_err();
        assert!(why.contains("takes no hidden pastes"), "{why}");

        let mut screen = unknown;
        screen.push(t(DESKTOP, Some(AT_SCREEN), 5));
        let got: Vec<u8> = paste_takers(screen.clone(), true, fake_screen).unwrap().into_iter().map(|x| x.2).collect();
        assert_eq!(got, [5]);
        let got: Vec<u8> = paste_takers(screen, false, fake_screen).unwrap().into_iter().map(|x| x.2).collect();
        assert_eq!(got, [4, 5]);

        // Root takes the console.
        let got = paste_takers(vec![t(CONSOLE, Some(0), 6)], true, fake_screen).unwrap();
        assert_eq!(got.len(), 1);
    }

    /// As Go's TestKeysGrant: the helper presses keys only under a grant
    /// the service made, for its user, the paste keys once and Enter once
    /// when the paste asked for it, and none once the grant is gone.
    #[cfg(unix)]
    #[test]
    fn keys_only_under_a_grant() {
        for enter in [true, false] {
            let mut gs = std::collections::HashMap::new();
            let g = grant_keys(&mut gs, AT_SCREEN, enter, std::time::Duration::from_secs(60));
            assert!(!g.is_empty());
            let (me, away) = (AT_SCREEN.to_string(), AWAY.to_string());
            assert!(!take_keys(&mut gs, &g, "paste", &away), "another user's paste keys");
            assert!(!take_keys(&mut gs, &g, "enter", &me), "Enter before the paste");
            assert!(take_keys(&mut gs, &g, "paste", &me), "the paste keys");
            assert!(!take_keys(&mut gs, &g, "paste", &me), "the paste keys again");
            assert_eq!(take_keys(&mut gs, &g, "enter", &me), enter, "Enter");
            assert!(!take_keys(&mut gs, &g, "enter", &me), "Enter again");
            gs.remove(&g);
            assert!(!take_keys(&mut gs, &g, "paste", &me), "after the session answered");
            assert!(!take_keys(&mut gs, "00", "paste", &me), "a grant the service did not make");
        }
        let mut gs = std::collections::HashMap::new();
        let g = grant_keys(&mut gs, AT_SCREEN, false, std::time::Duration::ZERO);
        assert!(!take_keys(&mut gs, &g, "paste", &AT_SCREEN.to_string()), "an ended grant");
    }

    /// As Go's TestActionsAgentUser: the actions go only to an agent of the
    /// user at the screen, not where the system cannot tell.
    #[cfg(unix)]
    #[test]
    fn actions_go_to_the_agent_at_the_screen() {
        assert!(act_takers(vec![(Some(AWAY), 1), (Some(UNKNOWN), 2), (None, 3)], fake_screen).is_empty());
        assert_eq!(act_takers(vec![(Some(AWAY), 1), (Some(AT_SCREEN), 2)], fake_screen), [2]);
    }

    #[cfg(unix)]
    use super::ControlUsers;
    use super::{MAX_CONTROL_PER_USER, accept_control, consent_taken};

    /// Without the app a Mac says that it pastes through it; a console its
    /// user did not allow is named as such.
    #[test]
    fn why_nothing_pastes() {
        assert!(super::orders::no_target(false, false, true).1.contains("a Mac pastes through the CBB app"));
        assert!(super::orders::no_target(true, false, true).1.contains("did not allow consoles"));
        assert!(super::orders::no_target(false, false, false).1.contains("nothing on this device can paste"));
        assert!(super::orders::no_target(true, true, false).1.contains("nothing on this device can paste"));
    }

    use crate::sys::{UnixListener, UnixStream};
    use std::io::Read;
    use std::time::Duration;

    /// The device's consent to send bug reports: given or taken back only
    /// on the admin socket or by the user at the screen.
    #[test]
    fn only_the_user_at_the_screen_answers_a_bug_report() {
        use crate::peer::Verdict::{Allowed, Refused, Unchecked};
        for op in ["bug_allow", "bug_cancel"] {
            assert!(consent_taken(false, op, || Allowed));
            assert!(!consent_taken(false, op, || Refused), "{op}");
            assert!(!consent_taken(false, op, || Unchecked), "{op}");
            assert!(consent_taken(true, op, || Refused), "{op} on the admin socket");
        }
        assert!(consent_taken(false, "bug", || Refused), "reading the offer needs no one at the screen");
    }

    #[test]
    #[cfg(unix)]
    fn control_users_are_bounded() {
        let u = ControlUsers::default();
        for _ in 0..MAX_CONTROL_PER_USER {
            assert!(u.add(Some(1000)));
        }
        assert!(!u.add(Some(1000)));
        assert!(u.add(Some(1001)) && u.add(None));
        u.done(Some(1000));
        assert!(u.add(Some(1000)));
    }

    /// The control socket closes a user's connection past the limit at
    /// once, and keeps the ones before it open.
    #[test]
    fn control_socket_bounds_each_user() {
        let dir = std::env::temp_dir().join(format!("cbb-control-users-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("control.sock");
        let ln = UnixListener::bind(&path).unwrap();
        // Each connection the socket takes reaches its handler, in a thread
        // of its own, which marks it and then holds it open.
        let (taken, marks) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            accept_control(ln, move |mut c| {
                let _ = taken.send(());
                let _ = c.read(&mut [0u8; 1]);
            })
        });
        let open: Vec<UnixStream> = (0..MAX_CONTROL_PER_USER).map(|_| UnixStream::connect(&path).unwrap()).collect();
        let mut past = UnixStream::connect(&path).unwrap();
        past.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        assert_eq!(past.read(&mut [0u8; 1]).unwrap(), 0, "the connection past the limit stays open");
        // The ones within the limit were taken: each reached the handler.
        for i in 0..MAX_CONTROL_PER_USER {
            marks
                .recv_timeout(Duration::from_secs(5))
                .unwrap_or_else(|_| panic!("connection {i} within the limit was not taken"));
        }
        assert!(marks.try_recv().is_err(), "the connection past the limit reached the handler");
        drop(open);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A service started while the old one still answers on the control
    /// socket (a restart by procd) waits for it to go, then listens; the
    /// old one, stopping late, leaves the new one's socket in place.
    #[test]
    #[cfg(unix)]
    fn a_restart_waits_for_the_old_service_and_keeps_the_new_socket() {
        let dir = std::env::temp_dir().join(format!("cbb-restart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("control.sock");
        let (old_ln, old) = super::listen(&path, &path, false).unwrap();
        let gone = {
            let path = path.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(400));
                let _ = std::fs::remove_file(&path);
                drop(old_ln);
            })
        };
        let started = std::time::Instant::now();
        let (new_ln, new) = super::listen(&path, &path, false).unwrap();
        assert!(started.elapsed() >= Duration::from_millis(300), "it did not wait for the old service");
        gone.join().unwrap();
        old.remove();
        assert!(UnixStream::connect(&path).is_ok(), "the old service removed the new one's socket");
        new.remove();
        drop(new_ln);
        assert!(!path.exists(), "the service did not remove its own socket");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// One that answers past the wait is another service, and stays.
    #[test]
    #[cfg(unix)]
    fn another_service_that_stays_is_refused() {
        let dir = std::env::temp_dir().join(format!("cbb-other-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("control.sock");
        let (_ln, _sock) = super::listen(&path, &path, false).unwrap();
        // The wait is the constant's; the test checks the error, not its length.
        // The error names the socket as messages show it, not by its path.
        let shown = std::path::Path::new("$XDG_RUNTIME_DIR/cbb/control.sock");
        let err = super::wait_for_old_service(&path, shown).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(err.contains("another cbb service runs at $XDG_RUNTIME_DIR/cbb/control.sock"), "{err}");
        assert!(!err.contains(&dir.display().to_string()), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A helper's answer to a paste, as the full member reads it: done
    /// without an error, refused or failed with its reason and detail, and
    /// the catalogue's word of a refusal, never another word nor a failure's.
    #[test]
    fn an_injected_answer_says_how_the_paste_went() {
        use super::{Ended, Header, injected};
        let said = |status: &str, reason: &str, why: &str| Ended {
            status: status.into(),
            reason: reason.into(),
            why: why.into(),
        };
        assert_eq!(injected(&Header::default()), said("done", "", ""));
        let h = Header { error: "locked".into(), refused: true, why: "locked".into(), ..Default::default() };
        assert_eq!(injected(&h), said("refused", "locked", "locked"));
        let h = Header { error: "locked".into(), refused: true, why: "not a word".into(), ..Default::default() };
        assert_eq!(injected(&h), said("refused", "locked", ""));
        let h = Header { error: "tmux".into(), detail: "no server".into(), why: "busy".into(), ..Default::default() };
        assert_eq!(injected(&h), said("failed", "tmux: no server", ""));
    }
}
