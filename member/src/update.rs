// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb update (docs/guide/install.md, "Updating"):
//! it checks keys.json, stable.json and release.json against the release
//! roots, downloads the archive for this device, checks it and
//! the program in it, runs the archive's own installer, and puts the
//! previous program back when the service does not report the new version
//! within a minute. The downloads go through curl or wget, whichever the
//! system has (on OpenWrt only curl), so cbb carries no HTTPS client of
//! its own; the signatures make the transport untrusted.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cbb_core::bytes::{hex, sha256};
use cbb_core::release::{self, File, Release, Seen};
use serde::{Deserialize, Serialize};

use crate::error::{Context, Error, Result};
use crate::files::write_atomic;

pub const CHANNEL: &str = "stable";
const GITHUB: &str = "https://github.com/HunterEwok/cbb/releases";
pub const MIRROR: &str = "https://dl.cbb.tools";
/// Where GitHub keeps the current keys.json and channel file: the branch
/// channel, since a published release takes no new files and these are
/// signed again while it is current (docs/protocol.md, section 16).
const CHANNEL_FILES: &str = "https://raw.githubusercontent.com/HunterEwok/cbb/channel";
const MAX_MANIFEST: u64 = cbb_core::release::MAX_FILE as u64;
const MAX_ARCHIVE: u64 = 256 << 20;
pub const HEALTH: Duration = Duration::from_secs(60);
/// A timer checks again only a day after the last check, less a margin for
/// its random time of day.
const CHECK_EVERY_MS: i64 = 20 * 3600 * 1000;
const STATE_FILE: &str = "update.json";
const NO_ROOTS: &str =
    "this build pins no release keys yet, so it cannot check a release; install a newer one with get.sh";

/// What the updater keeps in update.json, as the full member's does.
#[derive(Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct State {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub method: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mirror: String,
    #[serde(default)]
    pub seen: Seen,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub checked_ms: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub available: String,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

/// The updater's folder, which only root may change, and where it
/// downloads (update_os::paths).
pub fn paths() -> (PathBuf, PathBuf) {
    crate::update_os::paths()
}

pub fn load_state(dir: &Path) -> Result<State> {
    let path = dir.join(STATE_FILE);
    match fs::read(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(State::default()),
        Err(e) => Err(Error::with(cbb_core::en!("cannot read {}", path.display()), e)),
        Ok(data) => serde_json::from_slice(&data).context(cbb_core::en!("{} is damaged", path.display())),
    }
}

/// How this copy came, as the installer recorded it with cbb update
/// -installed-by: get when none did, docker in the project's image, which
/// runs no installer (packaging/docker/Dockerfile sets CBB_CONTAINER).
pub fn method(st: &State) -> String {
    method_in(st, std::env::var("CBB_CONTAINER").as_deref() == Ok("docker"))
}

fn method_in(st: &State, docker: bool) -> String {
    match st.method.as_str() {
        "" if docker => "docker".into(),
        "" => "get".into(),
        m => m.into(),
    }
}

/// The command that installs a newer release on a copy that came from
/// method, when cbb update does not install it itself: a package
/// manager's, which owns the files. None for get, which cbb update
/// replaces by itself.
pub fn method_command(method: &str) -> Option<&'static str> {
    Some(match method {
        "get" => return None,
        "brew" if cfg!(target_os = "macos") => {
            "brew upgrade cbb && sudo sh \"$(brew --prefix cbb)/share/cbb/packaging/macos/install.sh\" --in-place \"$(brew --prefix cbb)/bin/cbb\""
        }
        "brew" => {
            "brew upgrade cbb && sudo sh \"$(brew --prefix cbb)/share/cbb/packaging/linux/install.sh\" \"$(brew --prefix cbb)/bin/cbb\""
        }
        "winget" => "winget upgrade HunterEwok.cbb, then cbb install in a terminal opened as administrator",
        "docker" => "docker compose pull && docker compose up -d",
        "package" if Path::new("/etc/openwrt_release").exists() => "apk update && apk upgrade cbb",
        _ => "upgrade the cbb package with the system's package manager",
    })
}

/// The command that updates this copy when cbb update does not; empty when
/// it does.
pub(crate) fn install_command() -> String {
    let st = load_state(&paths().0).unwrap_or_default();
    method_command(&method(&st)).unwrap_or_default().to_string()
}

/// What updates a copy that came from method, as a person names it: "This
/// copy is updated by Homebrew: ...".
pub fn method_name(method: &str) -> &'static str {
    match method {
        "brew" => "Homebrew",
        "winget" => "winget",
        "docker" => "Docker",
        "package" if Path::new("/etc/openwrt_release").exists() => "apk",
        _ => "the system's package manager",
    }
}

pub fn save_state(dir: &Path, st: &State) -> Result<()> {
    mkdir_private(dir)?;
    let data = serde_json::to_vec_pretty(st).context(cbb_core::en!("cannot encode the update state"))?;
    write_atomic(&dir.join(STATE_FILE), &data, 0o600)
}

fn mkdir_private(dir: &Path) -> Result<()> {
    crate::sys::mkdir_private(dir)
}

/// Makes the updater's work folder dir (or one inside it) for this user
/// alone, and trusts a folder that is already there only when it is a
/// folder, not a link, this user's and closed to everyone else; any other
/// is removed and made again. The work folder can be in a folder others
/// may write to (/tmp on OpenWrt, the temporary folder of a check), and
/// what the updater unpacks there is run.
pub fn work_dir(dir: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt};
        if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty())
            && fs::symlink_metadata(parent).is_err()
        {
            fs::create_dir_all(parent).context(cbb_core::en!("cannot make {}", parent.display()))?;
        }
        let make = || fs::DirBuilder::new().mode(0o700).create(dir);
        match make() {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() != ErrorKind::AlreadyExists => {
                return Err(Error::with(cbb_core::en!("cannot make {}", dir.display()), e));
            }
            Err(_) => {}
        }
        let meta = fs::symlink_metadata(dir).context(cbb_core::en!("cannot read {}", dir.display()))?;
        // SAFETY: geteuid has no preconditions.
        let me = unsafe { libc::geteuid() };
        if meta.is_dir() && meta.uid() == me && meta.mode() & 0o077 == 0 {
            return Ok(());
        }
        // remove_dir_all does not follow links inside the folder.
        let gone = if meta.is_dir() { fs::remove_dir_all(dir) } else { fs::remove_file(dir) };
        gone.context(cbb_core::en!("cannot remove {}, which is not this program's own", dir.display()))?;
        make().context(cbb_core::en!("cannot make {}", dir.display()))
    }
    #[cfg(not(unix))]
    {
        mkdir_private(dir)
    }
}

/// Reports whether a timer should check now.
pub fn due(st: &State, now_ms: i64) -> bool {
    st.auto == Some(true) && now_ms - st.checked_ms >= CHECK_EVERY_MS
}

pub fn now_ms() -> i64 {
    crate::uptime::wall_ms()
}

/// Where the release files come from: a server, or a folder for tests.
pub enum Source {
    Http { base: String, github: bool },
    Dir(PathBuf),
}

impl Source {
    /// GitHub, then dl.cbb.tools; or only the mirror the user set.
    pub fn defaults(mirror: &str) -> Result<Vec<Source>> {
        if !mirror.is_empty() {
            return Ok(vec![Source::mirror(mirror)?]);
        }
        Ok(vec![
            Source::Http { base: GITHUB.into(), github: true },
            Source::Http { base: MIRROR.into(), github: false },
        ])
    }

    pub fn mirror(url: &str) -> Result<Source> {
        if !url.starts_with("https://") || url.len() <= "https://".len() || url.contains(['?', '#', ' ']) {
            return Err(Error::msg(cbb_core::en!(
                "a mirror is an https:// address without a query, not {}",
                format!("{:?}", url)
            )));
        }
        Ok(Source::Http { base: url.trim_end_matches('/').into(), github: false })
    }

    /// The address of name in the release version, or the latest one.
    fn url(&self, name: &str, version: &str) -> String {
        match self {
            Source::Http { github: true, .. }
                if version.is_empty() && (name == "keys.json" || name == format!("{CHANNEL}.json")) =>
            {
                format!("{CHANNEL_FILES}/{name}")
            }
            Source::Http { base, github: true } if version.is_empty() => format!("{base}/latest/download/{name}"),
            Source::Http { base, github: true } => format!("{base}/download/v{version}/{name}"),
            Source::Http { base, .. } if version.is_empty() => format!("{base}/{name}"),
            Source::Http { base, .. } => format!("{base}/v{version}/{name}"),
            Source::Dir(d) => d.join(name).display().to_string(),
        }
    }

    /// Writes name to path, refusing more than max bytes.
    fn fetch_to(&self, name: &str, version: &str, path: &Path, max: u64) -> Result<()> {
        let _ = fs::remove_file(path);
        match self {
            Source::Dir(d) => {
                fs::copy(d.join(name), path).context(cbb_core::en!("cannot copy {} from {}", name, d.display()))?;
            }
            Source::Http { .. } => fetch(&self.url(name, version), path, max)?,
        }
        let len = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        if len > max {
            let _ = fs::remove_file(path);
            return Err(Error::msg(cbb_core::en!("{} is larger than {} bytes", name, max)));
        }
        Ok(())
    }

    fn fetch(&self, name: &str, version: &str, work: &Path, max: u64) -> Result<Vec<u8>> {
        let path = work.join(format!(".{name}.part"));
        self.fetch_to(name, version, &path, max)?;
        let data = fs::read(&path).context(cbb_core::en!("cannot read the downloaded {}", name));
        let _ = fs::remove_file(&path);
        data
    }

    fn file(&self, name: &str, version: &str, work: &Path) -> Result<File> {
        let data = self.fetch(name, version, work, MAX_MANIFEST)?;
        serde_json::from_slice(&data).context(cbb_core::en!("{} does not decode", name))
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Source::Http { base, .. } => f.write_str(base),
            Source::Dir(d) => write!(f, "{}", d.display()),
        }
    }
}

/// Downloads url to path with curl, or wget when there is no curl (not on
/// OpenWrt, whose wget is uclient-fetch): https only, also after a redirect where the tool
/// can be told, with the User-Agent cbb and nothing about this device. The
/// tool writes to a pipe, so that no more than max bytes reach the disk
/// (the RAM on OpenWrt), and it is stopped after FETCH_TIME.
fn fetch(url: &str, path: &Path, max: u64) -> Result<()> {
    fetch_within(url, path, max, FETCH_TIME)
}

/// As fetch, within time.
fn fetch_within(url: &str, path: &Path, max: u64, time: Duration) -> Result<()> {
    let max_s = max.to_string();
    let time_s = time.as_secs().to_string();
    let curl = vec![
        "-fsSL",
        "-g",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--max-filesize",
        &max_s,
        "--max-time",
        &time_s,
        "-A",
        "cbb",
        url,
    ];
    let mut tools: Vec<(&str, Vec<&str>)> = vec![("curl", curl)];
    if !crate::openwrt() {
        // GNU wget can be told https only, also after a redirect; BusyBox's
        // cannot. What it fetches is signed either way. OpenWrt's wget is
        // uclient-fetch, which gives up on a header line longer than about
        // 4 KB, and github.com sends one with every release download.
        let mut wget = vec!["-q", "-U", "cbb", "-O", "-", url];
        if wget_https_only() {
            wget.insert(0, "--https-only");
        }
        tools.push(("wget", wget));
    }
    for (tool, args) in tools {
        let child =
            Command::new(tool).args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
        match child {
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(Error::with(cbb_core::en!("cannot run {}", tool), e)),
            Ok(child) => return fetch_with(tool, url, child, path, max),
        }
    }
    if crate::openwrt() {
        return Err(Error::msg(cbb_core::en!("downloading needs curl, which this router has not: apk add curl")));
    }
    Err(Error::msg(cbb_core::en!("downloading needs curl or wget, and this system has neither")))
}

/// The longest a download may take.
const FETCH_TIME: Duration = Duration::from_secs(30 * 60);

/// Whether this system's wget knows --https-only (GNU wget 1.17 and later).
fn wget_https_only() -> bool {
    Command::new("wget")
        .arg("--help")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("--https-only"))
}

/// Copies what child writes to path, at most max bytes, and stops it when
/// it writes more or takes longer than FETCH_TIME.
fn fetch_with(tool: &str, url: &str, mut child: std::process::Child, path: &Path, max: u64) -> Result<()> {
    use std::io::Read;
    let mut out = child.stdout.take().expect("piped");
    let mut err = child.stderr.take().expect("piped");
    let errs = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = err.by_ref().take(64 << 10).read_to_end(&mut b);
        b
    });
    let pid = child.id();
    let (done, stop) = std::sync::mpsc::channel::<()>();
    let watch = std::thread::spawn(move || {
        // Only the time running out stops the tool: done is dropped once
        // its output has ended, and a tool may still be finishing then.
        if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = stop.recv_timeout(FETCH_TIME) {
            // The child is waited for only after this thread is joined,
            // so pid is still its.
            crate::sys::kill(pid);
        }
    });
    let copied = (|| -> std::io::Result<u64> {
        let mut f = fs::File::create(path)?;
        std::io::copy(&mut out.by_ref().take(max + 1), &mut f)
    })();
    if !matches!(copied, Ok(n) if n <= max) {
        let _ = child.kill();
    }
    drop(out);
    drop(done);
    let _ = watch.join();
    let status = child.wait();
    let stderr = errs.join().unwrap_or_default();
    let res = match (copied, status) {
        (Err(e), _) => Err(crate::files::unwritten(cbb_core::en!("cannot write the download of {}", url), e)),
        (Ok(n), _) if n > max => Err(Error::msg(cbb_core::en!("{} is larger than {} bytes", url, max))),
        (Ok(_), Ok(s)) if s.success() => Ok(()),
        (Ok(_), Ok(_)) => Err(Error::msg(cbb_core::en!(
            "{} could not download {}: {}",
            tool,
            url,
            String::from_utf8_lossy(&stderr).trim()
        ))),
        (Ok(_), Err(e)) => Err(Error::with(cbb_core::en!("cannot run {}", tool), e)),
    };
    if res.is_err() {
        let _ = fs::remove_file(path);
    }
    res
}

/// The service, which passes the signed release and its archives through
/// the group (docs/protocol.md, section 16, "In the group"), as Go's cbb
/// update asks it.
pub trait Group {
    /// Hands the service the release, `{keys, channel, release}`, that a
    /// server gave, for the group.
    fn share(&self, set: &serde_json::value::RawValue);
    /// The release the service holds, for when no server answers.
    fn held(&self) -> Result<Box<serde_json::value::RawValue>>;
    /// Writes the archive with the SHA-256 sha and size bytes to path, from
    /// the service, which holds it or fetches it from its peers.
    fn get(&self, sha: &str, size: i64, path: &Path) -> Result<()>;
    /// Hands the service the archive at path, now installed, to serve.
    fn keep(&self, sha: &str, size: i64, path: &Path);
    /// The archives the group's members update from that the service wants and
    /// does not hold.
    fn want(&self) -> Vec<String>;
}

/// Found::source of a release the service held.
pub const FROM_GROUP: usize = usize::MAX;

/// The release a check found.
pub struct Found {
    pub release: Release,
    /// Above the installed version.
    pub newer: bool,
    /// It did not become healthy here before.
    pub failed: bool,
    pub seen: Seen,
    /// The index of the source it came from, which the archive comes from;
    /// FROM_GROUP for the service's.
    pub source: usize,
}

pub type Installer<'a> = dyn Fn(&Path, &Path) -> Result<()> + 'a;
pub type Health<'a> = dyn Fn(&str, Duration) -> Result<()> + 'a;

pub struct Updater<'a> {
    pub work: PathBuf,
    pub roots: Vec<cbb_core::release::Key>,
    pub sources: Vec<Source>,
    pub installed: String,
    pub archive: String,
    /// The installed programs, which the archive's replace and which go
    /// back together when the new release fails: cbb first, then those
    /// beside it (update_os::programs).
    pub programs: Vec<PathBuf>,
    pub now_ms: i64,
    pub install: &'a Installer<'a>,
    pub healthy: &'a Health<'a>,
    pub log: &'a dyn Fn(&str),
    /// The service, when one runs.
    pub group: Option<&'a dyn Group>,
}

impl Updater<'_> {
    /// Fetches and checks the channel's current release from the first
    /// source that answers; a file that does not verify stops it, so that
    /// another server gets no say.
    pub fn check(&self, st: &State) -> Result<Found> {
        if self.roots.is_empty() {
            return Err(Error::msg(NO_ROOTS));
        }
        let roots = &self.roots;
        work_dir(&self.work)?;
        let mut errs = Vec::new();
        for (i, src) in self.sources.iter().enumerate() {
            let files = (|| -> Result<(File, File, File)> {
                let keys = src.file("keys.json", "", &self.work)?;
                let ch = src.file(&format!("{CHANNEL}.json"), "", &self.work)?;
                #[derive(Deserialize)]
                struct Names {
                    #[serde(default)]
                    release: String,
                }
                let names: Names = serde_json::from_slice(&ch.body).unwrap_or(Names { release: String::new() });
                if names.release.is_empty() {
                    return Err(Error::msg(cbb_core::en!("{}.json names no release", CHANNEL)));
                }
                // The name goes into the release's address before the
                // channel file is checked, so it must be a version.
                if release::parse_version(&names.release).is_none() {
                    return Err(Error::msg(cbb_core::en!("{}.json names a release that is not a version", CHANNEL)));
                }
                let rel = src.file("release.json", &names.release, &self.work)?;
                Ok((keys, ch, rel))
            })();
            let (keys, ch, rel) = match files {
                Ok(f) => f,
                Err(e) => {
                    errs.push(format!("{src}: {}", e.message()));
                    continue;
                }
            };
            // A signature that fails or a rollback is an answer, not a
            // server that is out of date: another server must not get a
            // say. Any other refusal, such as a channel file that expired,
            // leaves the next server to answer, as in Go's Updater.Check.
            let (r, seen) = match release::check(&keys, &ch, &rel, roots, CHANNEL, self.now_ms, &st.seen) {
                Ok(v) => v,
                Err(e) if e.is_answer() => return Err(e),
                Err(e) => {
                    errs.push(format!("{src}: {}", e.for_log()));
                    continue;
                }
            };
            // Each file as it was read, in the canonical envelope that
            // every reader takes.
            if let Some(g) = self.group
                && let Ok(set) =
                    serde_json::value::to_raw_value(&serde_json::json!({"keys": keys, "channel": ch, "release": rel}))
            {
                g.share(&set);
            }
            return Ok(self.found(st, r, seen, i));
        }
        // The release the group passed around, when no server answers.
        if let Some(g) = self.group {
            let held = g.held().and_then(|v| {
                #[derive(Deserialize)]
                struct Set {
                    keys: File,
                    channel: File,
                    release: File,
                }
                // Each file read from the bytes the service sent.
                let set: Set =
                    serde_json::from_str(v.get()).context(cbb_core::en!("the service's release does not decode"))?;
                release::check(&set.keys, &set.channel, &set.release, roots, CHANNEL, self.now_ms, &st.seen)
            });
            match held {
                Ok((r, seen)) => {
                    (self.log)(&cbb_core::said!("No update server answered; the release comes from the group."));
                    return Ok(self.found(st, r, seen, FROM_GROUP));
                }
                Err(e) if e.is_answer() => return Err(e),
                Err(e) => errs.push(format!("the group: {}", e.message())),
            }
        }
        Err(Error::msg(cbb_core::en!("no update server answered: {}", errs.join("; "))))
    }

    fn found(&self, st: &State, r: Release, seen: Seen, source: usize) -> Found {
        Found {
            newer: release::compare(&r.version, &self.installed).is_gt(),
            failed: st.failed.contains(&r.version),
            release: r,
            seen,
            source,
        }
    }

    /// Downloads the archives of r that the service wants for the group's
    /// members and lacks, from the source the release came
    /// from, and hands them to the service, so that devices on networks
    /// that block the update servers get them through the group (Go's
    /// archivesForGroup).
    pub fn archives_for_group(&self, source: usize, r: &Release) {
        let (Some(g), Some(src)) = (self.group, self.sources.get(source)) else { return };
        for name in g.want() {
            let Some(a) = r.files.iter().find(|a| a.name == name) else { continue };
            let file = self.work.join(format!(".group-{name}"));
            let res = work_dir(&self.work)
                .and_then(|()| src.fetch_to(&a.name, &r.version, &file, MAX_ARCHIVE.min(a.size.max(0) as u64)))
                .and_then(|()| {
                    r.check_file(
                        &a.name,
                        &fs::read(&file).context(cbb_core::en!("cannot read the downloaded archive"))?,
                    )
                });
            match res {
                Ok(()) => g.keep(&a.sha256, a.size, &file),
                Err(e) => (self.log)(&cbb_core::said!("Not every archive for the group came: {}", e.message())),
            }
            let _ = fs::remove_file(&file);
        }
    }

    /// Gets the release's file asset, to path, and checks it against
    /// release.json: from a device of the group that has it, so that the group
    /// downloads it once, and else from the source the release came from.
    fn download(&self, source: usize, r: &Release, asset: &release::Asset, path: &Path) -> Result<()> {
        let max = MAX_ARCHIVE.min(asset.size.max(0) as u64);
        let given = self.group.map(|g| g.get(&asset.sha256, asset.size, path));
        match (source, given) {
            (_, Some(Ok(()))) => {
                (self.log)(&cbb_core::said!("{} came from the group.", asset.name));
            }
            (FROM_GROUP, Some(Err(e))) => return Err(e),
            (FROM_GROUP, None) => {
                return Err(Error::msg(cbb_core::en!("the release came from the group, which no longer answers")));
            }
            (_, given) => {
                self.sources[source].fetch_to(&asset.name, &r.version, path, max).map_err(|e| match given {
                    Some(Err(g)) => {
                        let m = cbb_core::en!("{}; the group: {}", e.message(), g.message());
                        e.context(m)
                    }
                    _ => e,
                })?;
            }
        }
        let data = fs::read(path).context(cbb_core::en!("cannot read the downloaded archive"))?;
        r.check_file(&asset.name, &data)
    }

    /// Installs the Mac app of the release from its installer package, once
    /// the service runs that release: install gets the package and puts the
    /// app alone in place (update_os::install_app). The service stays as it
    /// is when this fails, and the next cbb update tries again. The group
    /// passes only the service's archives around, so a release that came
    /// from it leaves the app for an update that reaches a server.
    pub fn apply_app(&self, source: usize, r: &Release, install: &dyn Fn(&Path) -> Result<()>) -> Result<()> {
        if source == FROM_GROUP {
            (self.log)(&cbb_core::said!(
                "The CBB app waits for a server of the releases; the service is {}.",
                r.version
            ));
            return Ok(());
        }
        let name = crate::update_os::package_name(&r.version);
        let res = (|| {
            let asset = r
                .files
                .iter()
                .find(|a| a.name == name)
                .ok_or_else(|| Error::msg(cbb_core::en!("{} is not in the release", name)))?;
            work_dir(&self.work)?;
            (self.log)(&cbb_core::said!("Downloading {} ({})...", asset.name, r.version));
            let file = self.work.join(&asset.name);
            let _gone = Remove(&file);
            self.download(source, r, asset, &file)?;
            install(&file)
        })();
        res.map_err(|e: Error| {
            let m = cbb_core::en!("CBB {} is installed, but the app is still the old one: {}", r.version, e.message());
            e.context(m)
        })?;
        (self.log)(&cbb_core::said!("The CBB app {} is installed.", r.version));
        Ok(())
    }

    /// Downloads the archive, checks it and the program in it, installs it
    /// with its own installer and waits for the service to report the new
    /// version; otherwise it installs the previous program again and adds
    /// the version to st.failed.
    pub fn apply(&self, source: usize, st: &mut State, r: &Release) -> Result<()> {
        if !r.direct(&self.installed) {
            return Err(Error::msg(cbb_core::en!(
                "{} updates only from {} or later; install {} first with get.sh",
                r.version,
                r.min_from,
                r.min_from
            )));
        }
        let asset = r
            .files
            .iter()
            .find(|a| a.name == self.archive)
            .ok_or_else(|| Error::msg(cbb_core::en!("{} has no {} for this device", r.version, self.archive)))?;
        let prog = asset
            .binaries
            .iter()
            .find(|b| matches!(b.name.rsplit('/').next(), Some("cbb" | "cbb.exe")))
            .ok_or_else(|| Error::msg(cbb_core::en!("release.json lists no cbb in {}", asset.name)))?;
        work_dir(&self.work)?;
        let new = self.work.join("new");
        let _ = fs::remove_dir_all(&new);
        work_dir(&new)?;
        (self.log)(&cbb_core::said!("Downloading {} ({})...", asset.name, r.version));
        let file = self.work.join(&asset.name);
        self.download(source, r, asset, &file)?;
        // The archive's hash is the signed one, so its names are the
        // project's; tar unpacks it into a folder of its own.
        let out = crate::update_os::unpack(&file, &new).inspect_err(|_| {
            let _ = fs::remove_file(&file);
        })?;
        // The archive stays until the install ends, for the service to
        // serve to the group then.
        let _gone = Remove(&file);
        if !out.status.success() {
            return Err(Error::msg(cbb_core::en!(
                "cannot unpack {}: {}",
                asset.name,
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        for b in &asset.binaries {
            let p = new.join(&b.name);
            let ok = fs::symlink_metadata(&p).map(|m| m.is_file()).unwrap_or(false)
                && fs::read(&p).map(|d| hex(&sha256(&d)) == b.sha256).unwrap_or(false);
            if !ok {
                return Err(Error::msg(cbb_core::en!("{} in {} does not match release.json", b.name, asset.name)));
            }
        }
        let bin = new.join(&prog.name);
        let root = bin.parent().unwrap_or(&new).to_path_buf();
        // Each installed program and the archive's that replaces it.
        let (olds, news): (Vec<PathBuf>, Vec<PathBuf>) = std::iter::once((self.programs[0].clone(), bin.clone()))
            .chain(self.programs.iter().skip(1).filter_map(|p| {
                let new = root.join(p.file_name()?);
                new.is_file().then(|| (p.clone(), new))
            }))
            .unzip();
        crate::update_os::verify_signer(&olds, &news)?;
        // The installed programs go to a folder of their own, where the
        // installer finds those beside cbb when it puts them back.
        let prev = self.work.join("previous");
        let _ = fs::remove_dir_all(&prev);
        work_dir(&prev)?;
        let mut saved = PathBuf::new();
        for (i, p) in self.programs.iter().enumerate() {
            let name = if i == 0 {
                format!("cbb{}", std::env::consts::EXE_SUFFIX).into()
            } else {
                p.file_name().unwrap_or_default().to_os_string()
            };
            let to = prev.join(name);
            fs::copy(p, &to).context(cbb_core::en!("cannot keep a copy of {}", p.display()))?;
            if i == 0 {
                saved = to;
            }
        }

        (self.log)(&cbb_core::said!("Installing {}...", r.version));
        let mut res = (self.install)(&root, &bin);
        if res.is_ok() {
            res = (self.healthy)(&r.version, HEALTH).map_err(|e| {
                prefixed(e, &format!("the service did not report {} within {}s", r.version, HEALTH.as_secs()))
            });
        }
        let err = match res {
            Ok(()) => {
                st.failed.retain(|v| v != &r.version);
                st.available.clear();
                (self.log)(&cbb_core::said!("CBB {} is installed.", r.version));
                if let Some(g) = self.group {
                    g.keep(&asset.sha256, asset.size, &file);
                }
                return Ok(());
            }
            Err(e) => e,
        };
        if !st.failed.contains(&r.version) {
            st.failed.push(r.version.clone());
        }
        st.available.clear();
        let why = err.message().to_string();
        (self.log)(&cbb_core::said!("Putting {} back: {why}", self.installed));
        if let Err(e) = (self.install)(&root, &saved) {
            return Err(err.context(cbb_core::en!(
                "{}; and putting {} back failed too: {}",
                why,
                self.installed,
                e.message()
            )));
        }
        if let Err(e) = (self.healthy)(&self.installed, HEALTH) {
            return Err(err.context(cbb_core::en!(
                "{}; {} is back, but its service does not answer either: {}",
                why,
                self.installed,
                e.message()
            )));
        }
        Err(err.context(cbb_core::en!("{}; {} is back, and automatic updates skip {}", why, self.installed, r.version)))
    }
}

/// Deletes its file when dropped.
struct Remove<'a>(&'a Path);

impl Drop for Remove<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0);
    }
}

/// Puts p before an error's message, keeping the error as the cause, which
/// -debug shows.
pub fn prefixed(e: Error, p: &str) -> Error {
    let m = format!("{p}: {}", e.message());
    e.context(m)
}

/// Runs the installer of this system in an unpacked archive on bin
/// (update_os::install).
pub fn install(root: &Path, bin: &Path) -> Result<()> {
    crate::update_os::install(root, bin)
}

/// Polls status until it reports version, or the time is up.
pub fn wait_healthy(status: &dyn Fn() -> Result<String>, version: &str, within: Duration) -> Result<()> {
    let start = Instant::now();
    loop {
        let last = match status() {
            Ok(v) if v == version => return Ok(()),
            Ok(v) => Error::msg(cbb_core::en!("it runs {}", v)),
            // Not the hint to start the service: the previous version goes
            // back in and starts. The cause stays for -debug.
            Err(e) => e.context(cbb_core::en!(
                "it does not answer; {} -u cbb (logread on OpenWrt) tells why",
                crate::rootless::journalctl()
            )),
        };
        if start.elapsed() >= within {
            return Err(last);
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// The release roots: in a build for tests, those of the PEM file the hook
/// CBB_RELEASE_ROOTS names (crate::testbuild::env_os); else, and always in a
/// release, the pinned ones. A build for tests says once which roots it
/// took; a file it cannot read gives no roots, so that every release file
/// is refused rather than checked against the pinned roots as if the test
/// had not named any.
pub fn release_roots() -> Vec<release::Key> {
    #[cfg(test)]
    if let Some(roots) = TRUSTED.take() {
        return roots;
    }
    let (roots, said) = roots_of(crate::testbuild::env_os("CBB_RELEASE_ROOTS"));
    static SAID: std::sync::Once = std::sync::Once::new();
    if let Some(line) = said {
        SAID.call_once(|| eprintln!("cbb: {line}"));
    }
    roots
}

#[cfg(test)]
thread_local! {
    /// The roots that the next service of a test on this thread has.
    pub(crate) static TRUSTED: std::cell::Cell<Option<Vec<release::Key>>> = const { std::cell::Cell::new(None) };
}

/// The roots for the hook's value, and what a build for tests says of
/// them: nothing for the pinned roots.
fn roots_of(hook: Option<std::ffi::OsString>) -> (Vec<release::Key>, Option<String>) {
    let Some(f) = hook else { return (release::pinned_roots(), None) };
    let path = Path::new(&f);
    match read_roots(path) {
        Ok(r) if !r.is_empty() => {
            let line = format!(
                "release files are checked against the roots in {}, not the built-in ones (CBB_RELEASE_ROOTS, for tests only)",
                path.display()
            );
            (r, Some(line))
        }
        Ok(_) => (
            Vec::new(),
            Some(format!("CBB_RELEASE_ROOTS: {} holds no root key; every release file is refused", path.display())),
        ),
        Err(e) => {
            (Vec::new(), Some(format!("CBB_RELEASE_ROOTS is not used: {}; every release file is refused", e.for_log())))
        }
    }
}

/// Reads the root keys of a PEM file, for tests (CBB_RELEASE_ROOTS). The
/// file must be this user's or root's and closed to others' writing, as it
/// replaces the keys every release is checked against.
pub fn read_roots(path: &Path) -> Result<Vec<release::Key>> {
    closed_to_others(path)?;
    let text = fs::read_to_string(path).context(cbb_core::en!("cannot read {}", path.display()))?;
    release::parse_roots(&text).map_err(|e| Error::msg(format!("{}: {}", path.display(), e.message())))
}

/// Refuses a file that another user than this one or root may change.
fn closed_to_others(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let m = fs::metadata(path).context(cbb_core::en!("cannot read {}", path.display()))?;
        // SAFETY: geteuid has no preconditions.
        let me = unsafe { libc::geteuid() };
        if (m.uid() != me && m.uid() != 0) || m.mode() & 0o022 != 0 {
            return Err(Error::msg(cbb_core::en!(
                "{} may be changed by another user than this one or root; it is not used",
                path.display()
            )));
        }
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

const SYSTEMD_SERVICE: &str = "/etc/systemd/system/cbb-update.service";
const SYSTEMD_TIMER: &str = "/etc/systemd/system/cbb-update.timer";
const CRON_OPENWRT: &str = "/etc/crontabs/root";
const CRON_MARK: &str = "# cbb-update";

/// Adds the daily timer that runs exe update -timer, or removes it: a
/// systemd timer, or cron on OpenWrt, as the full member's; on the other
/// systems update_os's.
pub fn set_timer(on: bool, exe: &Path) -> Result<()> {
    if let Some(r) = crate::update_os::set_timer(on, exe) {
        return r;
    }
    if crate::openwrt() {
        return cron_timer(on, exe);
    }
    // A rootless install's timer is one of the user's own units.
    let user = crate::rootless::is();
    let (service_file, timer_file) = if user {
        let d = crate::rootless::unit_dir();
        (d.join("cbb-update.service"), d.join("cbb-update.timer"))
    } else {
        (PathBuf::from(SYSTEMD_SERVICE), PathBuf::from(SYSTEMD_TIMER))
    };
    let systemctl = |args: &[&str]| {
        let mut c = Command::new("systemctl");
        if user {
            c.arg("--user");
        }
        c.args(args);
        c
    };
    let run = |args: &[&str]| -> Result<()> {
        let o = systemctl(args).output().context(cbb_core::en!("cannot run systemctl"))?;
        if o.status.success() {
            Ok(())
        } else {
            Err(Error::msg(cbb_core::en!(
                "systemctl {}: {}",
                args.join(" "),
                String::from_utf8_lossy(&o.stderr).trim()
            )))
        }
    };
    if !on {
        let _ = systemctl(&["disable", "--now", "cbb-update.timer"]).output();
        for p in [&timer_file, &service_file] {
            match fs::remove_file(p) {
                Err(e) if e.kind() != ErrorKind::NotFound => {
                    return Err(Error::with(cbb_core::en!("cannot remove {}", p.display()), e));
                }
                _ => {}
            }
        }
        return run(&["daemon-reload"]);
    }
    let service = format!(
        "# Written by cbb update -auto on; cbb update -auto off removes it.\n[Unit]\nDescription=CBB automatic update\n\
         Wants=network-online.target\nAfter=network-online.target\n\n[Service]\nType=oneshot\n\
         # No sandbox: it runs the new release's install.sh, which changes the\n# system as installing does.\n\
         ExecStart={} update -timer\n",
        exe.display()
    );
    let timer = "# Written by cbb update -auto on; cbb update -auto off removes it.\n[Unit]\nDescription=Check for a CBB update once a day\n\n\
                 [Timer]\nOnCalendar=daily\nRandomizedDelaySec=6h\nPersistent=true\n\n[Install]\nWantedBy=timers.target\n";
    if user {
        fs::create_dir_all(timer_file.parent().unwrap())
            .context(cbb_core::en!("cannot make the user's unit folder"))?;
    }
    write_atomic(&service_file, service.as_bytes(), 0o644)?;
    write_atomic(&timer_file, timer.as_bytes(), 0o644)?;
    run(&["daemon-reload"])?;
    run(&["enable", "--now", "cbb-update.timer"])
}

fn cron_timer(on: bool, exe: &Path) -> Result<()> {
    let old = fs::read_to_string(CRON_OPENWRT).unwrap_or_default();
    // cron has no random delay: a time of day of this device's own.
    let r = cbb_core::bytes::random_bytes::<2>();
    let out = crontab(&old, on.then_some((1 + r[0] % 6, r[1] % 60)), exe);
    fs::create_dir_all("/etc/crontabs").context(cbb_core::en!("cannot make /etc/crontabs"))?;
    write_atomic(Path::new(CRON_OPENWRT), out.as_bytes(), 0o600)?;
    if on {
        let _ = Command::new("/etc/init.d/cron").arg("enable").output();
    }
    let o = Command::new("/etc/init.d/cron").arg("restart").output().context(cbb_core::en!("cannot restart cron"))?;
    if !o.status.success() {
        return Err(Error::msg(cbb_core::en!(
            "/etc/init.d/cron restart: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )));
    }
    Ok(())
}

/// root's crontab old with cbb's line taken out, and with at (hour,
/// minute) put back for exe: every other line stays.
fn crontab(old: &str, at: Option<(u8, u8)>, exe: &Path) -> String {
    let mut lines: Vec<String> =
        old.lines().filter(|l| !l.is_empty() && !l.ends_with(CRON_MARK)).map(String::from).collect();
    if let Some((hour, minute)) = at {
        lines.push(format!("{minute} {hour} * * * {} update -timer {CRON_MARK}", exe.display()));
    }
    let mut out = lines.join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    /// CBB_RELEASE_ROOTS in a hooks build: the roots it names, said; a file
    /// that cannot be read or holds no key gives no roots, said, and never
    /// the pinned ones; unset, the pinned ones, unsaid.
    /// OpenWrt's daily check is a line of root's crontab, marked as cbb's:
    /// on puts it in once at its time, off takes it out, and every other
    /// line stays.
    #[test]
    fn the_crontab_line_of_openwrt() {
        let exe = Path::new("/usr/bin/cbb");
        let mine = "7 3 * * * /usr/bin/cbb update -timer # cbb-update\n";
        assert_eq!(crontab("", Some((3, 7)), exe), mine);
        let theirs = "0 5 * * * /sbin/backup\n";
        let both = crontab(&format!("{theirs}\n0 1 * * * /old/cbb update -timer # cbb-update\n"), Some((3, 7)), exe);
        assert_eq!(both, format!("{theirs}{mine}"));
        assert_eq!(crontab(&both, None, exe), theirs);
        assert_eq!(crontab(mine, None, exe), "");
    }

    #[test]
    fn named_roots_are_said_and_never_fall_back() {
        let (r, said) = super::roots_of(None);
        assert_eq!(r.len(), cbb_core::release::pinned_roots().len());
        assert!(said.is_none());
        let dir = std::env::temp_dir().join(format!("cbb-roots-of-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let missing = dir.join("no-such.pem");
        let (r, said) = super::roots_of(Some(missing.clone().into_os_string()));
        assert!(r.is_empty(), "a missing file gave {} roots", r.len());
        assert!(said.unwrap().contains("every release file is refused"));
        let empty = dir.join("empty.pem");
        std::fs::write(&empty, "").unwrap();
        let (r, said) = super::roots_of(Some(empty.clone().into_os_string()));
        assert!(r.is_empty());
        assert!(said.unwrap().contains("every release file is refused"));
        let good = dir.join("roots.pem");
        std::fs::write(&good, cbb_core::release::ROOTS_PEM).unwrap();
        let (r, said) = super::roots_of(Some(good.clone().into_os_string()));
        assert!(!r.is_empty());
        assert!(said.unwrap().contains(&format!("checked against the roots in {}", good.display())));
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::*;
    use cbb_core::bytes::b64;
    use cbb_core::release::testing::TestKey;
    use std::cell::RefCell;

    const NOW: i64 = 1_800_000_000_000;
    const ARCHIVE: &str = "cbb-linux-test.tar.gz";

    fn key(n: u8) -> TestKey {
        TestKey::new(n)
    }

    fn sign(body: serde_json::Value, k: &TestKey) -> File {
        k.sign(&serde_json::to_vec(&body).unwrap())
    }

    fn write(dir: &Path, name: &str, f: &File) {
        fs::write(dir.join(name), serde_json::to_vec(f).unwrap()).unwrap();
    }

    /// A release of version with an archive, whose cbb is
    /// "cbb VERSION", signed under root 1; prog overrides the hash
    /// release.json lists for it.
    fn publish(dir: &Path, version: &str, seq: u64, prog: Option<&str>) {
        publish_with(dir, version, seq, prog, |_| {}, |_| {});
    }

    /// publish, with the archive's tree and release.json's body changed
    /// first, as the release workflow might get them wrong.
    fn publish_with(
        dir: &Path,
        version: &str,
        seq: u64,
        prog: Option<&str>,
        tree_as: impl FnOnce(&Path),
        release_as: impl FnOnce(&mut serde_json::Value),
    ) {
        let tree = dir.join("tree");
        let _ = fs::remove_dir_all(&tree);
        fs::create_dir_all(tree.join("cbb/packaging/linux")).unwrap();
        let body = format!("cbb {version}");
        fs::write(tree.join("cbb/cbb"), &body).unwrap();
        fs::write(tree.join("cbb/packaging/linux/install.sh"), "#!/bin/sh\n").unwrap();
        tree_as(&tree);
        let st =
            Command::new("tar").arg("-czf").arg(dir.join(ARCHIVE)).arg("-C").arg(&tree).arg("cbb").status().unwrap();
        assert!(st.success());
        let data = fs::read(dir.join(ARCHIVE)).unwrap();
        let (root, rel) = (key(1), key(2));
        let at = NOW - 1000;
        let keys = sign(
            serde_json::json!({"v": 1, "type": "keys", "seq": 1, "time_ms": at, "expires_ms": at + 86_400_000,
                "keys": rel.keys("test", "")}),
            &root,
        );
        let mut body_json = serde_json::json!({"v": 1, "type": "release", "version": version, "channel": CHANNEL,
            "time_ms": at, "files": [{"name": ARCHIVE, "size": data.len(), "sha256": hex(&sha256(&data)),
                "binaries": [{"name": "cbb/cbb",
                    "sha256": prog.map(String::from).unwrap_or_else(|| hex(&sha256(body.as_bytes())))}]}]});
        release_as(&mut body_json);
        let r = sign(body_json, &rel);
        let ch = sign(
            serde_json::json!({"v": 1, "type": "channel", "channel": CHANNEL, "seq": seq, "time_ms": at,
                "expires_ms": at + 86_400_000, "release": version, "release_sha256": hex(&r.hash())}),
            &rel,
        );
        write(dir, "keys.json", &keys);
        write(dir, "release.json", &r);
        write(dir, "stable.json", &ch);
    }

    /// The Mac app comes from the release's package, checked before it is
    /// installed; a failure names itself and says that the service is up to
    /// date, and a release from the group leaves the app alone.
    #[test]
    fn the_app_from_the_package() {
        let dir = tmp("app");
        let name = crate::update_os::package_name("0.3.0");
        let pkg = b"the package";
        let publish_pkg = |listed: &[u8]| {
            publish_with(
                &dir,
                "0.3.0",
                7,
                None,
                |_| {},
                |r| {
                    r["files"]
                        .as_array_mut()
                        .unwrap()
                        .push(serde_json::json!({"name": name, "size": listed.len(), "sha256": hex(&sha256(listed))}));
                },
            );
            fs::write(dir.join(&name), pkg).unwrap();
        };
        let lines = RefCell::new(Vec::new());
        let u = Updater {
            work: dir.join("work"),
            roots: key(1).root("root-1"),
            sources: vec![Source::Dir(dir.clone())],
            installed: "0.3.0".into(),
            archive: ARCHIVE.into(),
            programs: Vec::new(),
            now_ms: NOW,
            install: &|_, _| panic!("the service is installed again"),
            healthy: &|_, _| Ok(()),
            log: &|l| lines.borrow_mut().push(l.to_string()),
            group: None,
        };
        let got = RefCell::new(Vec::new());
        let install = |p: &Path| -> Result<()> {
            got.borrow_mut().push(fs::read(p).unwrap());
            Ok(())
        };
        publish_pkg(pkg);
        let f = u.check(&State::default()).unwrap();
        assert!(!f.newer);
        u.apply_app(f.source, &f.release, &install).unwrap();
        assert_eq!(*got.borrow(), [pkg.to_vec()]);
        assert!(lines.borrow().last().unwrap().contains("app 0.3.0 is installed"));
        assert!(!u.work.join(&name).exists(), "the package was left");

        // What macOS's installer said reaches the person.
        let err = u.apply_app(f.source, &f.release, &|_| Err(Error::msg("no room"))).unwrap_err();
        assert!(err.message().contains("the app is still the old one") && err.message().contains("no room"), "{err}");

        // From the group: nothing to fetch, nothing installed.
        u.apply_app(FROM_GROUP, &f.release, &install).unwrap();
        assert_eq!(got.borrow().len(), 1);

        // Another file under the package's name, then no package at all.
        publish_pkg(b"the pack4ge");
        let f = u.check(&State::default()).unwrap();
        assert!(u.apply_app(f.source, &f.release, &install).is_err());
        publish_with(&dir, "0.3.0", 7, None, |_| {}, |_| {});
        let f = u.check(&State::default()).unwrap();
        let err = u.apply_app(f.source, &f.release, &install).unwrap_err();
        assert!(err.message().contains("is not in the release"), "{err}");
        assert_eq!(got.borrow().len(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }

    fn base64(b: &[u8]) -> String {
        #[derive(Serialize)]
        struct B<'a>(#[serde(with = "b64")] &'a [u8]);
        serde_json::to_value(B(b)).unwrap().as_str().unwrap().to_string()
    }

    struct Fake {
        running: RefCell<String>,
        installs: RefCell<Vec<String>>,
        /// A version whose service never starts.
        broken: String,
    }

    fn run(dir: &Path, installed: &str, broken: &str, st: &mut State) -> (Result<()>, Vec<String>, String) {
        let work = dir.join("work");
        let program = dir.join("bin/cbb");
        fs::create_dir_all(program.parent().unwrap()).unwrap();
        fs::write(&program, format!("cbb {installed}")).unwrap();
        let fake =
            Fake { running: RefCell::new(installed.into()), installs: RefCell::new(Vec::new()), broken: broken.into() };
        let install = |root: &Path, bin: &Path| -> Result<()> {
            assert!(root.join("packaging/linux/install.sh").exists());
            let v = fs::read_to_string(bin).unwrap().trim_start_matches("cbb ").to_string();
            fake.installs.borrow_mut().push(v.clone());
            *fake.running.borrow_mut() = v;
            Ok(())
        };
        let healthy = |v: &str, _: Duration| -> Result<()> {
            let r = fake.running.borrow().clone();
            if r == v && r != fake.broken { Ok(()) } else { Err(Error::msg("it does not answer")) }
        };
        let u = Updater {
            work,
            roots: key(1).root("root-1"),
            sources: vec![Source::Dir(dir.to_path_buf())],
            installed: installed.into(),
            archive: ARCHIVE.into(),
            programs: vec![program],
            now_ms: NOW,
            install: &install,
            healthy: &healthy,
            log: &|_| {},
            group: None,
        };
        let res = u.check(st).and_then(|f| {
            assert!(f.newer);
            st.seen = f.seen;
            u.apply(f.source, st, &f.release)
        });
        let installs = fake.installs.borrow().clone();
        let running = fake.running.borrow().clone();
        (res, installs, running)
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("cbb-update-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// The service in the tests: it holds the release in dir and its
    /// archive, and notes what cbb update hands it.
    struct FakeGroup {
        dir: PathBuf,
        shared: RefCell<Vec<Box<serde_json::value::RawValue>>>,
        kept: RefCell<Vec<(String, i64)>>,
        want: Vec<String>,
        /// Whether a device of the group has the archive.
        has: bool,
    }

    impl Group for FakeGroup {
        fn share(&self, set: &serde_json::value::RawValue) {
            self.shared.borrow_mut().push(set.to_owned());
        }
        fn held(&self) -> Result<Box<serde_json::value::RawValue>> {
            let read = |n: &str| fs::read(self.dir.join(n)).unwrap();
            crate::releases::set_of(&[
                ("keys", &read("keys.json")),
                ("channel", &read("stable.json")),
                ("release", &read("release.json")),
            ])
        }
        fn get(&self, _: &str, _: i64, path: &Path) -> Result<()> {
            if !self.has {
                return Err(Error::msg("no device has it"));
            }
            fs::copy(self.dir.join(ARCHIVE), path).map(|_| ()).context("no archive")
        }
        fn keep(&self, sha: &str, size: i64, path: &Path) {
            assert_eq!(hex(&sha256(&fs::read(path).unwrap())), sha);
            self.kept.borrow_mut().push((sha.into(), size));
        }
        fn want(&self) -> Vec<String> {
            self.want.clone()
        }
    }

    /// cbb update hands the service the release a server gave and the
    /// archive it installed, downloads the archives the group
    /// wants, takes the archive from the group when a device there has it, and
    /// installs from the group alone when no server answers.
    #[test]
    fn the_group_passes_it() {
        for (case, servers, has) in
            [("group-servers", true, true), ("group-has-none", true, false), ("group-only", false, true)]
        {
            let dir = tmp(case);
            publish(&dir, "0.6.1", 1, None);
            let empty = dir.join("empty");
            fs::create_dir_all(&empty).unwrap();
            let program = dir.join("bin/cbb");
            fs::create_dir_all(program.parent().unwrap()).unwrap();
            fs::write(&program, "cbb 0.6.0").unwrap();
            let g = FakeGroup {
                dir: dir.clone(),
                shared: RefCell::new(Vec::new()),
                kept: RefCell::new(Vec::new()),
                want: vec![ARCHIVE.into(), "cbb-plan9-amd64.tar.gz".into()],
                has,
            };
            let (installed, said) = (RefCell::new(String::new()), RefCell::new(Vec::new()));
            let log = |line: &str| said.borrow_mut().push(line.to_string());
            let install = |_: &Path, bin: &Path| -> Result<()> {
                *installed.borrow_mut() = fs::read_to_string(bin).unwrap();
                Ok(())
            };
            let u = Updater {
                work: dir.join("work"),
                roots: key(1).root("root-1"),
                sources: vec![Source::Dir(if servers { dir.clone() } else { empty.clone() })],
                installed: "0.6.0".into(),
                archive: ARCHIVE.into(),
                programs: vec![program],
                now_ms: NOW,
                install: &install,
                healthy: &|_, _| Ok(()),
                log: &log,
                group: Some(&g),
            };
            let mut st = State::default();
            let f = u.check(&st).unwrap();
            assert_eq!(f.source == FROM_GROUP, !servers);
            assert_eq!(g.shared.borrow().len(), usize::from(servers));
            if servers {
                u.archives_for_group(f.source, &f.release);
                assert_eq!(g.kept.borrow().len(), 1, "the archive for the group");
            }
            u.apply(f.source, &mut st, &f.release).unwrap();
            assert_eq!(installed.borrow().as_str(), "cbb 0.6.1");
            assert_eq!(said.borrow().contains(&format!("{ARCHIVE} came from the group.")), has, "{:?}", said.borrow());
            let sha = &f.release.files.iter().find(|a| a.name == ARCHIVE).unwrap().sha256;
            assert_eq!(g.kept.borrow().last().map(|k| &k.0), Some(sha), "the archive installed");
            assert!(!dir.join("work").join(ARCHIVE).exists(), "the archive stays after the install");
        }
    }

    #[test]
    fn updates_and_rolls_back() {
        let dir = tmp("ok");
        publish(&dir, "0.6.1", 1, None);
        let mut st = State::default();
        let (res, installs, running) = run(&dir, "0.6.0", "", &mut st);
        assert!(res.is_ok(), "{:?}", res.err().map(|e| e.for_user()));
        assert_eq!((installs, running.as_str()), (vec!["0.6.1".to_string()], "0.6.1"));
        assert_eq!(st.seen.channel_seq, 1);

        let dir = tmp("broken");
        publish(&dir, "0.6.1", 1, None);
        let mut st = State { available: "0.6.1".into(), ..State::default() };
        let (res, installs, running) = run(&dir, "0.6.0", "0.6.1", &mut st);
        let msg = res.unwrap_err().for_user();
        assert!(msg.contains("0.6.0 is back"), "{msg}");
        assert_eq!((installs, running.as_str()), (vec!["0.6.1".to_string(), "0.6.0".to_string()], "0.6.0"));
        assert_eq!((st.failed.clone(), st.available.as_str()), (vec!["0.6.1".to_string()], ""));
    }

    /// A release that does not start is put back; when putting the old one
    /// back fails, or the old one's service does not answer either, the
    /// error says so, and automatic updates skip the release.
    #[test]
    fn a_rollback_that_fails_says_so() {
        for (case, fail_back, old_answers, want) in [
            ("back-fails", true, true, "putting 0.6.0 back failed too: no disk"),
            ("old-silent", false, false, "0.6.0 is back, but its service does not answer either"),
        ] {
            let dir = tmp(case);
            publish(&dir, "0.6.1", 1, None);
            let program = dir.join("bin/cbb");
            fs::create_dir_all(program.parent().unwrap()).unwrap();
            fs::write(&program, "cbb 0.6.0").unwrap();
            let installs = RefCell::new(Vec::<String>::new());
            let install = |_: &Path, bin: &Path| -> Result<()> {
                let v = fs::read_to_string(bin).unwrap().trim_start_matches("cbb ").to_string();
                installs.borrow_mut().push(v.clone());
                if v == "0.6.0" && fail_back { Err(Error::msg("no disk")) } else { Ok(()) }
            };
            let healthy = |v: &str, _: Duration| -> Result<()> {
                if v == "0.6.0" && old_answers { Ok(()) } else { Err(Error::msg("silent")) }
            };
            let u = Updater {
                work: dir.join("work"),
                roots: key(1).root("root-1"),
                sources: vec![Source::Dir(dir.clone())],
                installed: "0.6.0".into(),
                archive: ARCHIVE.into(),
                programs: vec![program],
                now_ms: NOW,
                install: &install,
                healthy: &healthy,
                log: &|_| {},
                group: None,
            };
            let mut st = State { available: "0.6.1".into(), ..State::default() };
            let f = u.check(&st).unwrap();
            let msg = u.apply(f.source, &mut st, &f.release).unwrap_err().for_user();
            assert!(msg.contains("the service did not report 0.6.1"), "{case}: {msg}");
            assert!(msg.contains(want), "{case}: {msg}");
            assert_eq!(*installs.borrow(), ["0.6.1", "0.6.0"], "{case}");
            assert_eq!((st.failed.clone(), st.available.as_str()), (vec!["0.6.1".to_string()], ""), "{case}");
        }
    }

    #[test]
    fn refuses() {
        // A program that is not the one release.json lists.
        let dir = tmp("prog");
        publish(&dir, "0.6.1", 1, Some(&"0".repeat(64)));
        let (res, installs, _) = run(&dir, "0.6.0", "", &mut State::default());
        assert!(res.unwrap_err().for_user().contains("does not match release.json"));
        assert!(installs.is_empty());
        // An archive changed after signing.
        let dir = tmp("archive");
        publish(&dir, "0.6.1", 1, None);
        fs::write(dir.join(ARCHIVE), b"not the archive").unwrap();
        let (res, installs, _) = run(&dir, "0.6.0", "", &mut State::default());
        assert!(res.is_err() && installs.is_empty());
        // An older channel file than one seen.
        let dir = tmp("older");
        publish(&dir, "0.6.1", 1, None);
        let mut st = State { seen: Seen { keys_seq: 1, channel_seq: 2, ..Seen::default() }, ..State::default() };
        let (res, installs, _) = run(&dir, "0.6.0", "", &mut st);
        assert!(res.is_err() && installs.is_empty());
        // A signature that fails.
        let dir = tmp("sig");
        publish(&dir, "0.6.1", 1, None);
        let mut data: serde_json::Value = serde_json::from_slice(&fs::read(dir.join("release.json")).unwrap()).unwrap();
        data["sigs"][0]["sig"] = serde_json::Value::String(base64(&[0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x01]));
        fs::write(dir.join("release.json"), serde_json::to_vec(&data).unwrap()).unwrap();
        let (res, installs, _) = run(&dir, "0.6.0", "", &mut State::default());
        assert!(res.is_err() && installs.is_empty());
        // A channel that names something else than a version, refused
        // before the name makes an address.
        let dir = tmp("name");
        publish(&dir, "0.6.1", 1, None);
        let body = serde_json::to_vec(&serde_json::json!({"release": "0.6.1/../x"})).unwrap();
        write(
            &dir,
            &format!("{CHANNEL}.json"),
            &File { body, sigs: vec![cbb_core::release::Sig { alg: 1, key: vec![1], sig: vec![1] }] },
        );
        let (res, installs, _) = run(&dir, "0.6.0", "", &mut State::default());
        assert!(res.unwrap_err().for_user().contains("not a version"));
        assert!(installs.is_empty());
    }

    /// Writes dir's channel file again, naming its release.json, with seq
    /// and expiring at expires_ms.
    fn rechannel(dir: &Path, seq: u64, expires_ms: i64) {
        #[derive(Deserialize)]
        struct In {
            #[serde(with = "b64")]
            body: Vec<u8>,
        }
        let rel: In = serde_json::from_slice(&fs::read(dir.join("release.json")).unwrap()).unwrap();
        let at = NOW - 1000;
        let ch = sign(
            serde_json::json!({"v": 1, "type": "channel", "channel": CHANNEL, "seq": seq, "time_ms": at,
                "expires_ms": expires_ms, "release": "0.6.1", "release_sha256": hex(&sha256(&rel.body))}),
            &key(2),
        );
        write(dir, "stable.json", &ch);
    }

    /// Checks for an update from the sources dirs, in order.
    fn check_from(dirs: &[&Path], st: &State) -> Result<Found> {
        let healthy = |_: &str, _: Duration| Ok(());
        let install = |_: &Path, _: &Path| Ok(());
        let u = Updater {
            work: dirs[0].join("work"),
            roots: key(1).root("root-1"),
            sources: dirs.iter().map(|d| Source::Dir(d.to_path_buf())).collect(),
            installed: "0.6.0".into(),
            archive: ARCHIVE.into(),
            programs: vec![PathBuf::from("/nonexistent")],
            now_ms: NOW,
            install: &install,
            healthy: &healthy,
            log: &|_| {},
            group: None,
        };
        u.check(st)
    }

    /// As in Go, a source whose files are refused for any other reason than
    /// a signature or a rollback leaves the next source to answer; a
    /// signature that fails or a rollback ends the check.
    #[test]
    fn next_source_unless_an_answer() {
        let (first, second) = (tmp("first"), tmp("second"));
        publish(&first, "0.6.1", 1, None);
        publish(&second, "0.6.1", 2, None);
        // An expired channel file on the first: the second answers.
        rechannel(&first, 1, NOW - 1);
        let f = check_from(&[&first, &second], &State::default());
        let f = f.unwrap_or_else(|e| panic!("{}", e.for_user()));
        assert_eq!((f.source, f.seen.channel_seq), (1, 2));
        // A channel file older than one seen on the first: the check ends.
        publish(&first, "0.6.1", 1, None);
        let st = State { seen: Seen { keys_seq: 1, channel_seq: 2, ..Seen::default() }, ..State::default() };
        publish(&second, "0.6.1", 3, None);
        let err = check_from(&[&first, &second], &st).err().expect("a rollback was passed over");
        assert!(err.is_answer() && err.for_log().contains("older"), "{}", err.for_log());
        // A signature that fails on the first: the check ends.
        let mut data: serde_json::Value =
            serde_json::from_slice(&fs::read(first.join("release.json")).unwrap()).unwrap();
        data["sigs"][0]["sig"] = serde_json::Value::String(base64(&[0x30, 0x06, 0x02, 0x01, 0x01, 0x02, 0x01, 0x01]));
        fs::write(first.join("release.json"), serde_json::to_vec(&data).unwrap()).unwrap();
        let err = check_from(&[&first, &second], &State::default()).err().expect("a bad signature was passed over");
        assert!(err.is_answer() && err.for_log().contains("signature"), "{}", err.for_log());
    }

    /// A release that is not for this device is refused before anything is
    /// downloaded or installed: one that updates only from a later version,
    /// one with no archive for this device, one whose archive lists no cbb;
    /// an archive that does not unpack is refused, and so is a program in it
    /// that is not the one release.json signs.
    #[test]
    fn a_release_not_for_this_device_is_refused() {
        let refused = |name: &str, tree_as: fn(&Path), release_as: fn(&mut serde_json::Value)| {
            let dir = tmp(name);
            publish_with(&dir, "0.6.1", 1, None, tree_as, release_as);
            let (res, installs, running) = run(&dir, "0.6.0", "", &mut State::default());
            assert!(installs.is_empty() && running == "0.6.0", "{name}: {installs:?}");
            res.unwrap_err().for_user()
        };
        let e = refused("min-from", |_| {}, |r| r["min_from"] = "0.6.1".into());
        assert!(e.contains("updates only from 0.6.1 or later"), "{e}");
        let e = refused("no-archive", |_| {}, |r| r["files"][0]["name"] = "cbb_0.6.1_plan9_mips.tar.gz".into());
        assert!(e.contains("has no"), "{e}");
        let e = refused("no-cbb", |_| {}, |r| r["files"][0]["binaries"][0]["name"] = "cbb/cbb-helper".into());
        assert!(e.contains("lists no cbb"), "{e}");
        let e = refused(
            "two-programs",
            |t| fs::write(t.join("cbb/cbb-helper"), "helper").unwrap(),
            |r| {
                let b = r["files"][0]["binaries"].as_array_mut().unwrap();
                b.push(serde_json::json!({"name": "cbb/cbb-helper", "sha256": "00".repeat(32)}));
            },
        );
        assert!(e.contains("cbb/cbb-helper in") && e.contains("does not match release.json"), "{e}");
    }

    /// A download stops at its limit and leaves no more on the disk.
    #[test]
    fn fetch_is_bounded() {
        let dir = tmp("fetch");
        let path = dir.join("out");
        let child = Command::new("sh")
            .args(["-c", "head -c 100000 /dev/zero"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let err = fetch_with("sh", "test", child, &path, 1000).unwrap_err();
        assert!(err.for_user().contains("larger than 1000"), "{}", err.for_user());
        assert!(!path.exists(), "the part of a refused download stays");
        let child = Command::new("sh")
            .args(["-c", "printf abc"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        fetch_with("sh", "test", child, &path, 1000).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"abc");
        // A tool that writes on past the limit is stopped there, and
        // waited for before fetch_with returns: it never gets to the
        // command after its output (here one that would note the part's
        // size), and the part is gone. The tool writes without end, so
        // only the stop ends it: a tool that wrote a fixed amount could
        // finish into the pipe's buffer, whose size the kernel chooses,
        // before it is stopped.
        let size = dir.join("size");
        let script = format!("cat /dev/zero; wc -c < {} > {}", path.display(), size.display());
        let child =
            Command::new("sh").args(["-c", &script]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        assert!(fetch_with("sh", "test", child, &path, 1000).is_err());
        assert!(!size.exists(), "the tool went on past the limit");
        assert!(!path.exists(), "the part of a refused download stays");
    }

    /// A tool that closes its output and then finishes is not stopped: its
    /// download stands.
    #[test]
    fn fetch_lets_the_tool_finish() {
        let dir = tmp("fetch-finish");
        let path = dir.join("out");
        let child = Command::new("sh")
            .args(["-c", "printf abc; exec 1>&-; sleep 0.5; exit 0"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        fetch_with("sh", "test", child, &path, 1000).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"abc");
    }

    #[test]
    fn no_roots_and_names() {
        let healthy = |_: &str, _: Duration| Ok(());
        let install = |_: &Path, _: &Path| Ok(());
        let u = Updater {
            work: tmp("roots"),
            roots: Vec::new(),
            sources: Vec::new(),
            installed: "0.6.0".into(),
            archive: ARCHIVE.into(),
            programs: vec![PathBuf::from("/nonexistent")],
            now_ms: NOW,
            install: &install,
            healthy: &healthy,
            log: &|_| {},
            group: None,
        };
        assert_eq!(u.check(&State::default()).err().unwrap().for_user(), NO_ROOTS);
        let gh = Source::Http { base: GITHUB.into(), github: true };
        assert_eq!(gh.url("stable.json", ""), format!("{CHANNEL_FILES}/stable.json"));
        assert_eq!(gh.url("keys.json", ""), format!("{CHANNEL_FILES}/keys.json"));
        assert_eq!(gh.url("release.json", ""), format!("{GITHUB}/latest/download/release.json"));
        assert_eq!(gh.url("release.json", "0.6.1"), format!("{GITHUB}/download/v0.6.1/release.json"));
        let m = Source::mirror("https://example.org/cbb/").unwrap();
        assert_eq!(m.url("release.json", "0.6.1"), "https://example.org/cbb/v0.6.1/release.json");
        assert!(Source::mirror("http://example.org").is_err() && Source::mirror("https://x/?a").is_err());
        assert!(crate::update_os::archive_name().is_some());
    }

    #[test]
    fn methods_and_their_commands() {
        let st = |m: &str| State { method: m.into(), ..State::default() };
        assert_eq!(method_in(&st(""), false), "get");
        assert_eq!(method_in(&st(""), true), "docker", "the image runs no installer");
        assert_eq!(method_in(&st("brew"), true), "brew");
        assert_eq!(method_command("get"), None, "cbb update installs it itself");
        // Every method an installer records but get names its own command,
        // never a placeholder.
        for m in ["brew", "winget", "docker", "package"] {
            let how = method_command(m).unwrap_or_default();
            assert!(!how.is_empty() && !how.contains("its own"), "{m}: {how:?}");
        }
        assert!(method_command("brew").unwrap_or_default().starts_with("brew upgrade cbb && sudo sh "));
        assert!(method_command("winget").unwrap_or_default().starts_with("winget upgrade HunterEwok.cbb"));
        // A person's name for each, never the recorded word.
        assert_eq!(method_name("brew"), "Homebrew");
        assert_eq!(method_name("docker"), "Docker");
        assert_ne!(method_name("package"), "package");
    }

    #[test]
    fn state_and_due() {
        let dir = tmp("state");
        let st = State { auto: Some(true), checked_ms: NOW, failed: vec!["0.6.2".into()], ..State::default() };
        save_state(&dir, &st).unwrap();
        assert_eq!(load_state(&dir).unwrap(), st);
        assert!(!due(&st, NOW + 3_600_000) && due(&st, NOW + CHECK_EVERY_MS));
        assert!(!due(&State::default(), NOW));
        // The full member's file reads the same.
        fs::write(
            dir.join(STATE_FILE),
            br#"{"method":"get","auto":false,"seen":{"keys_seq":3,"channel_seq":7,"version":"0.6.0"}}"#,
        )
        .unwrap();
        let st = load_state(&dir).unwrap();
        assert_eq!((st.method.as_str(), st.auto, st.seen.channel_seq), ("get", Some(false), 7));
    }

    #[test]
    fn roots_from_pem() {
        let dir = tmp("pem");
        fs::write(dir.join("r.pem"), key(1).pem("root-1")).unwrap();
        assert_eq!(read_roots(&dir.join("r.pem")).unwrap(), key(1).root("root-1"));
        fs::write(dir.join("e.pem"), "nothing").unwrap();
        assert!(read_roots(&dir.join("e.pem")).is_err());
        let one = key(1).pem("root-1").replace("Name: root-1\n", "");
        fs::write(dir.join("n.pem"), one).unwrap();
        assert!(read_roots(&dir.join("n.pem")).is_err(), "a root without a name");
        // Two roots, by name, whether roots.pem holds their P-256 halves only
        // or both halves of each.
        let names: std::collections::BTreeSet<_> = release::pinned_roots().into_iter().map(|r| r.name).collect();
        assert_eq!(names.len(), 2, "the pinned roots read");
        // Not a file others may write to.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir.join("r.pem"), fs::Permissions::from_mode(0o666)).unwrap();
            assert!(read_roots(&dir.join("r.pem")).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn work_dir_trusts_only_its_own_closed_folder() {
        use std::os::unix::fs::PermissionsExt;
        let base = tmp("workdir");
        let work = base.join("w");
        // A new folder is closed to others.
        work_dir(&work).unwrap();
        assert_eq!(fs::metadata(&work).unwrap().permissions().mode() & 0o777, 0o700);
        // Its own closed folder stays as it is.
        fs::write(work.join("kept"), "x").unwrap();
        work_dir(&work).unwrap();
        assert!(work.join("kept").exists());
        // A folder others may write to is made again, empty.
        fs::set_permissions(&work, fs::Permissions::from_mode(0o777)).unwrap();
        work_dir(&work).unwrap();
        assert!(!work.join("kept").exists());
        assert_eq!(fs::metadata(&work).unwrap().permissions().mode() & 0o777, 0o700);
        // A link is replaced by a folder, and what it led to is left alone.
        let elsewhere = base.join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::write(elsewhere.join("theirs"), "x").unwrap();
        fs::remove_dir_all(&work).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &work).unwrap();
        work_dir(&work).unwrap();
        assert!(fs::symlink_metadata(&work).unwrap().is_dir());
        assert!(elsewhere.join("theirs").exists());
        // A file in its place is replaced too.
        fs::remove_dir_all(&work).unwrap();
        fs::write(&work, "x").unwrap();
        work_dir(&work).unwrap();
        assert!(work.is_dir());
        let _ = fs::remove_dir_all(&base);
    }

    /// A download from an address that refuses fails with the tool's
    /// words and leaves nothing behind; the lists from the relay's server
    /// likewise.
    #[test]
    fn a_refused_download_fails() {
        let dir = tmp("refused");
        let path = dir.join("out");
        let e = fetch_within("https://127.0.0.1:1/release.json", &path, 1000, Duration::from_secs(5)).unwrap_err();
        assert!(!e.for_log().is_empty());
    }

    #[test]
    fn waits_for_the_new_version() {
        let calls = std::sync::atomic::AtomicUsize::new(0);
        let status = || -> Result<String> {
            match calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                0 => Err(Error::msg("not yet")),
                1 => Ok("0.6.0".into()),
                _ => Ok("0.6.1".into()),
            }
        };
        wait_healthy(&status, "0.6.1", Duration::from_secs(10)).unwrap();
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 3);
        let e = wait_healthy(&|| Ok("0.6.0".into()), "0.6.1", Duration::ZERO).unwrap_err();
        assert_eq!(e.message(), "it runs 0.6.0");
        let e = wait_healthy(&|| Err(Error::msg("refused")), "0.6.1", Duration::ZERO).unwrap_err();
        assert!(e.message().starts_with("it does not answer;"), "{}", e.message());
    }

    /// The updater's file reads with fields that are not read here, and the
    /// device still knows the keys.json and the release it has seen.
    #[test]
    fn a_state_with_fields_not_read_here() {
        let dir = tmp("other-fields");
        let kept = r#"{"method":"get","seen":{"keys_seq":7,"channel_seq":9,"version":"0.6.3","channel_keys_seq":7,"entries_seq":5,"entries_keys_seq":7}}"#;
        fs::write(dir.join(STATE_FILE), kept).unwrap();
        let st = load_state(&dir).unwrap();
        let seen =
            Seen { keys_seq: 7, channel_seq: 9, version: "0.6.3".into(), channel_keys_seq: 7, ..Seen::default() };
        assert_eq!(st, State { method: "get".into(), seen, ..State::default() });
        save_state(&dir, &st).unwrap();
        assert_eq!(load_state(&dir).unwrap(), st);
    }

    #[test]
    fn sources_and_damaged_state() {
        let d = Source::defaults("").unwrap();
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].to_string(), GITHUB);
        assert_eq!(d[1].to_string(), MIRROR);
        let m = Source::defaults("https://example.org/cbb").unwrap();
        assert_eq!(m.len(), 1);
        assert!(Source::defaults("ftp://example.org").is_err());
        assert_eq!(Source::Dir(PathBuf::from("/r")).to_string(), "/r");
        let dir = tmp("damaged");
        fs::write(dir.join(STATE_FILE), b"{").unwrap();
        assert!(load_state(&dir).unwrap_err().message().contains("is damaged"));
        let e = prefixed(Error::msg("inner"), "outer");
        assert_eq!(e.message(), "outer: inner");
        assert!(paths().0.is_absolute());
    }
}
