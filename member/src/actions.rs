// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The quick actions (docs/design.md, "Quick actions"): the presets and the
//! user's own actions. Each is on once the device joins a group and its
//! own user turns it off there;
//! the checks of the signer, the polkit rule that lets the service ask
//! logind, and the log of the last ones.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{Context, Error, Result};
use crate::files;

/// The presets, in the order the apps show them: lock the screen, sleep,
/// reboot, shut down, cancel a reboot or shutdown that is pending, restart
/// the service, and switch the layout the computer's Bluetooth keyboard
/// types in to the next one.
pub const LOCK: &str = "lock";
pub const SLEEP: &str = "sleep";
pub const REBOOT: &str = "reboot";
pub const SHUTDOWN: &str = "shutdown";
pub const CANCEL: &str = "cancel-shutdown";
pub const RESTART: &str = "restart";
pub const LAYOUT: &str = "keyboard-layout";
pub const PRESETS: &[&str] = &[LOCK, SLEEP, REBOOT, SHUTDOWN, CANCEL, RESTART, LAYOUT];

/// How many actions of their own a device's user may add.
pub const MAX_OWN: usize = 32;

/// The kinds of signers an action may allow: the main device (root), an admin
/// phone, an admin computer, a watch with an admin key of its own.
pub const KINDS: &[&str] = &["root", "phone", "computer", "watch"];

/// One action as this device's user set it: on or off, the kinds of admins
/// that may run it (every kind when none), and whether a signer whose key
/// is in a file may reboot.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
pub struct Action {
    pub name: String,
    #[serde(default)]
    pub on: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_key: bool,
    /// The program and its arguments of the user's own action, which the
    /// agent runs as the user signed in; empty for a preset.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
}

/// This device's actions.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
}

const SETTINGS_FILE: &str = "actions.json";
pub const LOG_FILE: &str = "actions-log.json";
/// How many actions the log keeps.
pub const LOG_SIZE: usize = 100;
/// How long a reboot or shutdown waits, which cancel-shutdown stops, in
/// minutes.
const DELAY_MINUTES: &str = "+1";
/// The same for the agent of a Mac and of Windows.
#[cfg(any(windows, target_os = "macos"))]
pub const SCHEDULE_DELAY: std::time::Duration = std::time::Duration::from_secs(60);

impl Settings {
    /// The action name as its user set it: off when they never did.
    pub fn get(&self, name: &str) -> Action {
        self.actions
            .iter()
            .find(|a| a.name == name)
            .cloned()
            .unwrap_or_else(|| Action { name: name.into(), ..Default::default() })
    }

    /// Whether this device has the action name: a preset, or one of its
    /// user's own.
    pub fn has(&self, name: &str) -> bool {
        PRESETS.contains(&name) || self.actions.iter().any(|a| a.name == name)
    }

    /// The user's own actions.
    pub fn own(&self) -> Vec<Action> {
        self.actions.iter().filter(|a| !a.command.is_empty()).cloned().collect()
    }

    /// Takes the user's own action name away.
    pub fn remove(&mut self, name: &str) -> bool {
        let n = self.actions.len();
        self.actions.retain(|a| a.name != name || a.command.is_empty());
        self.actions.len() != n
    }

    /// Sets an action, keeping the presets in their order.
    pub fn set(&mut self, a: Action) {
        self.actions.retain(|x| x.name != a.name);
        self.actions.push(a);
        self.actions.sort_by_key(|a| PRESETS.iter().position(|p| *p == a.name).unwrap_or(PRESETS.len()));
    }

    /// Turns every action off; who may run them stays for the next time.
    pub fn all_off(&mut self) {
        for a in &mut self.actions {
            a.on = false;
        }
    }

    /// Every preset as it stands, then the user's own, for cbb action.
    pub fn all(&self) -> Vec<Action> {
        PRESETS.iter().map(|p| self.get(p)).chain(self.own()).collect()
    }
}

/// Reads the settings from dir: all off when there are none.
pub fn load(dir: &Path) -> Result<Settings> {
    match std::fs::read(dir.join(SETTINGS_FILE)) {
        Ok(b) => serde_json::from_slice(&b).context(SETTINGS_FILE),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(Error::with(cbb_core::en!("cannot read {}", dir.join(SETTINGS_FILE).display()), e)),
    }
}

/// Writes the settings to dir.
pub fn save(dir: &Path, s: &Settings) -> Result<()> {
    let mut b = serde_json::to_vec_pretty(s).context(cbb_core::en!("cannot encode the quick actions"))?;
    b.push(b'\n');
    files::write_atomic(&dir.join(SETTINGS_FILE), &b, 0o600)
}

/// Reads a list of signer kinds, such as "phone,computer".
pub fn parse_kinds(s: &str) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for k in s.split(',').map(str::trim).filter(|k| !k.is_empty()) {
        if !KINDS.contains(&k) {
            return Err(Error::msg(cbb_core::en!(
                "{} is not a kind of device: root, phone, computer or watch",
                format!("{:?}", k)
            )));
        }
        if !out.iter().any(|x| x == k) {
            out.push(k.to_string());
        }
    }
    Ok(out)
}

/// Whether only admins with keys in hardware run the action name until
/// its user says otherwise: reboot and shut down, which a stolen key in a
/// file must not do.
pub fn hardware_by_default(name: &str) -> bool {
    name == REBOOT || name == SHUTDOWN
}

/// The longest name of an action.
const MAX_NAME: usize = 32;

/// Whether name is an action's: 1 to 32 of a-z, 0-9 and -, starting with a
/// letter.
pub fn valid_name(name: &str) -> bool {
    (1..=MAX_NAME).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Why name and command cannot be an action of the user's own, or None: a
/// name that is not a preset, and a program by its full path, so that
/// nothing in PATH or a shell decides what runs (Go's CheckOwn).
pub fn check_own(name: &str, command: &[String]) -> Option<String> {
    if !valid_name(name) {
        return Some(format!(
            "{name:?} is not an action's name: 1 to {} of a-z, 0-9 and -, starting with a letter",
            MAX_NAME
        ));
    }
    if PRESETS.contains(&name) {
        return Some(format!("{name} is a preset; give your own action another name"));
    }
    let Some(prog) = command.first() else {
        return Some("an action of your own needs a command: cbb action add NAME -- PROGRAM ARGS".into());
    };
    if !Path::new(prog).is_absolute() {
        return Some(format!("give the program by its full path, not {prog:?}"));
    }
    None
}

/// The admin that signed an action command, as the group's records show it
/// (Records::command_signer).
#[derive(Default, Debug, Clone)]
pub struct Signer {
    /// The main device signed it.
    pub root: bool,
    /// The device's role, phone, member or watch; empty when no record names it.
    pub role: String,
    /// Where its keys live; empty when unknown.
    pub store: String,
}

impl Signer {
    /// The kinds of signers it is: the main device, and the kind of its device.
    pub fn kinds(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.root {
            out.push("root");
        }
        match self.role.as_str() {
            "phone" => out.push("phone"),
            "member" => out.push("computer"),
            "watch" => out.push("watch"),
            _ => {}
        }
        out
    }

    pub fn in_hardware(&self) -> bool {
        self.store == "hardware" || self.store == "proven"
    }
}

/// Why the action a, as this device's user set it, may not run for the
/// signer s, or None, with the full member's words and the refusal's word
/// (`cbb_core::refusal`).
pub fn check(a: &Action, s: &Signer) -> Option<(&'static str, String)> {
    use cbb_core::refusal;
    let n = &a.name;
    if !a.on {
        return Some((
            refusal::ACTION_OFF,
            format!(
                "the action {n} is off on this device; its user turns it on there with {}cbb action enable {n}",
                crate::rootless::sudo()
            ),
        ));
    }
    if !a.by.is_empty() && !s.kinds().iter().any(|k| a.by.iter().any(|b| b == k)) {
        return Some((refusal::ACTION_NOT_FOR_YOU, format!("this device runs {n} only for {}", a.by.join(", "))));
    }
    if hardware_by_default(n) && !a.any_key && !s.in_hardware() {
        return Some((
            refusal::ACTION_KEY_IN_FILE,
            format!(
                "this device runs {n} only for devices whose keys are in hardware, and it does not know that of the sender's key; its user allows that with {}cbb action enable {n} -any-key",
                crate::rootless::sudo()
            ),
        ));
    }
    None
}

/// How an action that passed the checks did not happen.
#[derive(Debug)]
pub enum Failure {
    /// The device will not: its user fixes it there. The reason goes to
    /// the sender as it is.
    Refused(String),
    /// Nobody whose session it would run in is signed in; the reason.
    NoUser(String),
    Failed(Error),
}

/// Runs a preset of the system through logind's tools, which ask logind
/// over the system bus: loginctl locks the sessions, systemctl suspends,
/// shutdown(8) schedules a reboot or shutdown or cancels it; the polkit rule
/// of grant lets the service's user do exactly the presets that are on.
/// Restart and the keyboard's layout are the service's own.
pub fn run(name: &str) -> std::result::Result<(), Failure> {
    if let Some(dir) = crate::testbuild::env_os("CBB_TEST_ACTIONS") {
        return run_in_test(Path::new(&dir), name);
    }
    run_from(name, &["/usr/bin", "/bin", "/usr/sbin", "/sbin"])
}

/// As run, with logind's tools looked for in dirs, in order: the system's
/// folders, never PATH, and a test's own.
fn run_from(name: &str, dirs: &[&str]) -> std::result::Result<(), Failure> {
    let (tool, args): (&str, &[&str]) = match name {
        LOCK => ("loginctl", &["lock-sessions"]),
        SLEEP => ("systemctl", &["suspend"]),
        REBOOT => ("shutdown", &["-r", DELAY_MINUTES]),
        SHUTDOWN => ("shutdown", &["-P", DELAY_MINUTES]),
        CANCEL => ("shutdown", &["-c"]),
        n => return Err(Failure::Refused(format!("this device has no action {n:?}"))),
    };
    let bin = dirs.iter().map(|d| format!("{d}/{tool}")).find(|p| Path::new(p).exists());
    let Some(bin) = bin else {
        return Err(Failure::Failed(Error::msg(cbb_core::en!(
            "this system has no {}, so CBB cannot {} it; the action needs systemd's logind",
            tool,
            name
        ))));
    };
    let out = Command::new(&bin)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| Failure::Failed(Error::with(cbb_core::en!("cannot run {}", bin), e)))?;
    if out.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if denied(&said) {
        return Err(Failure::Refused(format!(
            "this device's user has not given CBB the right to {name}; they run sudo cbb action enable {name} there"
        )));
    }
    Err(Failure::Failed(Error::msg(format!("{bin} {}: {} {said}", args.join(" "), out.status))))
}

/// The Go service's tests' runner, as their fakeRunner: a preset with a
/// file refuse-NAME in dir is refused with its text, any other is noted as
/// a line of the file ran and not run.
fn run_in_test(dir: &Path, name: &str) -> std::result::Result<(), Failure> {
    if let Ok(reason) = std::fs::read_to_string(dir.join(format!("refuse-{name}"))) {
        return Err(Failure::Refused(reason));
    }
    let noted = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("ran"))
        .and_then(|mut f| std::io::Write::write_all(&mut f, format!("{name}\n").as_bytes()));
    noted.map_err(|e| Failure::Failed(Error::with(cbb_core::en!("cannot note the action"), e)))
}

/// Whether systemctl's words say that polkit said no.
fn denied(said: &str) -> bool {
    ["Access denied", "Interactive authentication required", "not authorized"].iter().any(|w| said.contains(w))
}

/// The service's user, which the polkit rule lets act.
const SERVICE_USER: &str = "cbb";

/// The polkit actions of each preset that needs one: a reboot or shutdown
/// while someone is logged in needs the multiple-sessions right too, and
/// cancelling one needs the right that scheduled it.
fn rights_of(name: &str) -> &'static [&'static str] {
    match name {
        LOCK => &["org.freedesktop.login1.lock-sessions"],
        SLEEP => &["org.freedesktop.login1.suspend", "org.freedesktop.login1.suspend-multiple-sessions"],
        REBOOT => &["org.freedesktop.login1.reboot", "org.freedesktop.login1.reboot-multiple-sessions"],
        SHUTDOWN => &["org.freedesktop.login1.power-off", "org.freedesktop.login1.power-off-multiple-sessions"],
        _ => &[],
    }
}

/// The polkit actions that the presets in on need.
pub fn rights(on: &[String]) -> Vec<&'static str> {
    PRESETS.iter().filter(|p| on.iter().any(|o| o == *p)).flat_map(|p| rights_of(p).iter().copied()).collect()
}

/// Writes the polkit rule that lets the service do the presets in on, and
/// only those, or removes it when none needs a right, under root ("/" but
/// in tests). It returns the file it wrote; it runs as root, from cbb
/// action enable. The files are the full member's: one device runs one of
/// the two.
pub fn grant(root: &Path, on: &[String]) -> Result<PathBuf> {
    let ids = rights(on);
    let rules = root.join("etc/polkit-1/rules.d");
    let pkla = root.join("etc/polkit-1/localauthority/50-local.d");
    if !root.join("etc/polkit-1").exists() && !root.join("usr/share/polkit-1").exists() {
        if ids.is_empty() {
            return Ok(PathBuf::new());
        }
        return Err(Error::msg(cbb_core::en!(
            "polkit is not installed here, so logind lets no service reboot this device; install polkit (polkitd, or policykit-1 on older systems) and turn the action on again"
        )));
    }
    // The old polkit has the local authority and no rules directory.
    let js = rules.exists() || !pkla.parent().is_some_and(Path::exists);
    let (path, data) =
        if js { (rules.join("60-cbb.rules"), js_rule(&ids)) } else { (pkla.join("cbb.pkla"), pkla_rule(&ids)) };
    if ids.is_empty() {
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(Error::with(cbb_core::en!("cannot remove {}", path.display()), e));
            }
            _ => return Ok(path),
        }
    }
    let dir = path.parent().unwrap();
    std::fs::create_dir_all(dir).map_err(|e| Error::with(cbb_core::en!("cannot create {}", dir.display()), e))?;
    files::write_atomic(&path, data.as_bytes(), 0o644)?;
    Ok(path)
}

fn js_rule(ids: &[&str]) -> String {
    let q: Vec<String> = ids.iter().map(|id| format!("\"{id}\"")).collect();
    format!(
        "// Written by cbb action enable: lets the CBB service ask logind
// for the quick actions this computer's user turned on, and nothing else.
polkit.addRule(function (action, subject) {{
\tif (subject.user != \"{SERVICE_USER}\") return polkit.Result.NOT_HANDLED;
\tvar allowed = [{}];
\treturn allowed.indexOf(action.id) >= 0 ? polkit.Result.YES : polkit.Result.NOT_HANDLED;
}});
",
        q.join(", ")
    )
}

fn pkla_rule(ids: &[&str]) -> String {
    format!(
        "# Written by cbb action enable: lets the CBB service ask logind
# for the quick actions this computer's user turned on, and nothing else.
[CBB quick actions]
Identity=unix-user:{SERVICE_USER}
Action={}
ResultAny=yes
ResultInactive=yes
ResultActive=yes
",
        ids.join(";")
    )
}

/// One action in the log: who asked, when, and how it ended.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub time_ms: i64,
    /// The sender's device ID.
    pub by: String,
    /// The sender's name, when known.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// The records do not show that the device `by` names signed; `by` is
    /// then only the signer's word.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unverified: bool,
    pub action: String,
    /// done, refused or failed.
    pub result: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

/// Adds an entry to the log in dir, keeping the last LOG_SIZE. The actions
/// of several senders run at once, so the read and the write go under one
/// lock, or one entry would overwrite another.
pub fn append(dir: &Path, e: Entry) -> Result<()> {
    static LOG: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = LOG.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut es = read_log(dir).unwrap_or_default();
    es.push(e);
    if es.len() > LOG_SIZE {
        es.drain(..es.len() - LOG_SIZE);
    }
    let b = serde_json::to_vec(&es).context(cbb_core::en!("cannot encode the action log"))?;
    files::write_atomic(&dir.join(LOG_FILE), &b, 0o600)
}

/// The log in dir, oldest first.
pub fn read_log(dir: &Path) -> Result<Vec<Entry>> {
    match std::fs::read(dir.join(LOG_FILE)) {
        Ok(b) => serde_json::from_slice(&b).context(LOG_FILE),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(Error::with(cbb_core::en!("cannot read {}", dir.join(LOG_FILE).display()), e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbb-actions-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn checks_the_signer_as_the_full_member() {
        let on = |name: &str| Action { name: name.into(), on: true, ..Default::default() };
        let phone = Signer { role: "phone".into(), store: "hardware".into(), ..Default::default() };
        let file_pc = Signer { role: "member".into(), store: "file".into(), ..Default::default() };
        let root = Signer { root: true, role: "phone".into(), store: "hardware".into() };
        let off = check(&Action { name: REBOOT.into(), ..Default::default() }, &phone).unwrap();
        assert_eq!(off.0, cbb_core::refusal::ACTION_OFF);
        assert!(off.1.contains("is off"));
        assert_eq!(check(&on(REBOOT), &phone), None);
        let file = check(&on(REBOOT), &file_pc).unwrap();
        assert_eq!(file.0, cbb_core::refusal::ACTION_KEY_IN_FILE);
        assert!(file.1.contains("keys are in hardware"));
        assert_eq!(check(&Action { any_key: true, ..on(REBOOT) }, &file_pc), None);
        assert_eq!(check(&on(RESTART), &file_pc), None, "restart takes keys in files");
        let by_root = Action { by: vec!["root".into()], ..on(RESTART) };
        let not_for = check(&by_root, &phone).unwrap();
        assert_eq!(not_for.0, cbb_core::refusal::ACTION_NOT_FOR_YOU);
        assert!(not_for.1.contains("only for root"));
        assert_eq!(check(&by_root, &root), None);
        assert!(check(&on(SHUTDOWN), &file_pc).unwrap().1.contains("keys are in hardware"));
        assert_eq!(check(&on(LOCK), &file_pc), None);
        assert_eq!(check_own("backup", &["/usr/local/bin/backup".into()]), None);
        assert!(check_own(LOCK, &["/bin/true".into()]).unwrap().contains("is a preset"));
        assert!(check_own("backup", &["backup.sh".into()]).unwrap().contains("full path"));
        assert!(check_own("Backup", &["/bin/true".into()]).unwrap().contains("not an action's name"));
        assert!(check_own("backup", &[]).unwrap().contains("needs a command"));
        assert_eq!(parse_kinds(" phone,root,phone").unwrap(), ["phone", "root"]);
        assert!(parse_kinds("admin").is_err());
    }

    /// The names of the actions that are on.
    fn on(s: &Settings) -> Vec<String> {
        s.all().into_iter().filter(|a| a.on).map(|a| a.name).collect()
    }

    #[test]
    fn keeps_settings_and_log() {
        let dir = temp("settings");
        let mut s = load(&dir).unwrap();
        assert_eq!(s, Settings::default());
        s.set(Action { name: RESTART.into(), on: true, ..Default::default() });
        s.set(Action { name: REBOOT.into(), on: true, by: vec!["phone".into()], ..Default::default() });
        save(&dir, &s).unwrap();
        let s = load(&dir).unwrap();
        assert_eq!(on(&s), [REBOOT, RESTART], "the presets keep their order");
        assert!(!s.get(CANCEL).on);
        let mut off = s.clone();
        off.all_off();
        assert!(on(&off).is_empty() && off.get(REBOOT).by == ["phone"]);
        // The user's own actions come after the presets, and saving keeps
        // them as they were.
        std::fs::write(
            dir.join(SETTINGS_FILE),
            r#"{"actions":[{"name":"reboot","on":true,"any_key":true},{"name":"backup","on":true,"command":["/bin/true"]}]}"#,
        )
        .unwrap();
        let mut s = load(&dir).unwrap();
        assert!(s.get(REBOOT).any_key);
        assert_eq!(on(&s), [REBOOT, "backup"]);
        assert!(s.has("backup") && s.has(LOCK) && !s.has("backups"));
        assert_eq!(s.all().last().unwrap().name, "backup");
        s.set(Action { name: RESTART.into(), on: true, ..Default::default() });
        save(&dir, &s).unwrap();
        let mut s = load(&dir).unwrap();
        assert_eq!(s.get("backup").command, ["/bin/true"]);
        assert!(s.get("backup").on);
        assert!(!s.remove(REBOOT), "a preset stays");
        assert!(s.remove("backup") && !s.has("backup"));
        for i in 0..LOG_SIZE + 3 {
            let e = Entry { time_ms: i as i64, action: REBOOT.into(), result: "done".into(), ..Default::default() };
            append(&dir, e).unwrap();
        }
        let es = read_log(&dir).unwrap();
        assert_eq!((es.len(), es[0].time_ms), (LOG_SIZE, 3));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn grants_only_the_rights_that_are_on() {
        let dir = temp("polkit");
        assert!(grant(&dir, &[REBOOT.into()]).is_err(), "no polkit");
        assert_eq!(grant(&dir, &[RESTART.into()]).unwrap(), PathBuf::new(), "restart needs no right");
        std::fs::create_dir_all(dir.join("etc/polkit-1/rules.d")).unwrap();
        let path = grant(&dir, &[REBOOT.into(), RESTART.into()]).unwrap();
        let rule = std::fs::read_to_string(&path).unwrap();
        assert!(path.ends_with("60-cbb.rules"));
        assert!(rule.contains(
            r#"var allowed = ["org.freedesktop.login1.reboot", "org.freedesktop.login1.reboot-multiple-sessions"];"#
        ));
        assert!(rule.contains(r#"subject.user != "cbb""#));
        grant(&dir, &[RESTART.into()]).unwrap();
        assert!(!path.exists(), "the rule goes with the last right");
        let old = temp("pkla");
        std::fs::create_dir_all(old.join("etc/polkit-1/localauthority")).unwrap();
        let path = grant(&old, &[REBOOT.into()]).unwrap();
        assert!(path.ends_with("cbb.pkla"));
        assert!(std::fs::read_to_string(&path).unwrap().contains(
            "Identity=unix-user:cbb\nAction=org.freedesktop.login1.reboot;org.freedesktop.login1.reboot-multiple-sessions\n"
        ));
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&old).unwrap();
    }

    #[test]
    fn reads_polkit_no() {
        assert!(denied("Failed to schedule shutdown: Access denied"));
        assert!(denied("Call to ScheduleShutdown failed: Interactive authentication required."));
        assert!(!denied("Failed to connect to bus: No such file or directory"));
    }
}

/// The user's own commands, which the agent of the user's session runs
/// only when they are here, in a file the user owns: the service names the
/// command, but an account
/// of the service cannot make the user's session run one the user did not
/// set (docs/design.md, "Quick actions").
pub const OWN_FILE: &str = "own-actions.json";

/// The folder of the user's settings, as Go's os.UserConfigDir: on Linux
/// $XDG_CONFIG_HOME or ~/.config, on a Mac ~/Library/Application Support,
/// on Windows %AppData%; under sudo the folder of the user who ran it.
pub fn user_config_dir() -> Option<PathBuf> {
    #[cfg(unix)]
    if let Some(home) = sudo_home() {
        return Some(if cfg!(target_os = "macos") {
            home.join("Library/Application Support")
        } else {
            home.join(".config")
        });
    }
    #[cfg(windows)]
    return std::env::var_os("APPDATA").filter(|v| !v.is_empty()).map(PathBuf::from);
    #[cfg(target_os = "macos")]
    return std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(|h| Path::new(&h).join("Library/Application Support"));
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(x));
        }
        std::env::var_os("HOME").filter(|v| !v.is_empty()).map(|h| Path::new(&h).join(".config"))
    }
}

/// The home of the user who ran cbb with sudo, when cbb runs as root.
#[cfg(unix)]
fn sudo_home() -> Option<PathBuf> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    if unsafe { libc::geteuid() } != 0 {
        return None;
    }
    let user = std::env::var("SUDO_USER").ok().filter(|u| !u.is_empty() && u != "root")?;
    let c = std::ffi::CString::new(user).ok()?;
    // SAFETY: getpwnam_r writes into pw and buf, which live for the call;
    // the home it points at lies in buf.
    unsafe {
        let mut pw: libc::passwd = std::mem::zeroed();
        let mut buf = vec![0 as libc::c_char; 4096];
        let mut out: *mut libc::passwd = std::ptr::null_mut();
        if libc::getpwnam_r(c.as_ptr(), &mut pw, buf.as_mut_ptr(), buf.len(), &mut out) != 0 || out.is_null() {
            return None;
        }
        let home = std::ffi::CStr::from_ptr(pw.pw_dir).to_string_lossy().into_owned();
        (!home.is_empty()).then(|| PathBuf::from(home))
    }
}

/// The user's own commands in dir (the user's settings' cbb folder), by
/// the action's name.
pub fn own_commands(dir: &Path) -> Result<std::collections::BTreeMap<String, Vec<String>>> {
    match std::fs::read(dir.join(OWN_FILE)) {
        Ok(d) => serde_json::from_slice(&d).context(OWN_FILE),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e).context(format!("cannot read {}", dir.join(OWN_FILE).display())),
    }
}

/// Sets the user's own command of the action name in dir, or with none
/// removes it. It runs as the user whose folder it is: under sudo cbb
/// hands the write to itself as that user (own_command in lib.rs), so
/// nothing here acts with root's rights. A link in place of the folder or
/// the file is refused rather than followed.
pub fn set_own_command(dir: &Path, name: &str, command: &[String]) -> Result<()> {
    for p in [dir.to_path_buf(), dir.join(OWN_FILE)] {
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(Error::msg(format!("{} is a link, not changed", p.display())));
        }
    }
    let mut all = own_commands(dir)?;
    if command.is_empty() {
        if all.remove(name).is_none() {
            return Ok(());
        }
    } else {
        all.insert(name.to_string(), command.to_vec());
    }
    std::fs::create_dir_all(dir).context(format!("cannot create {}", dir.display()))?;
    let data = serde_json::to_vec_pretty(&all).map_err(|e| Error::with("encoding the commands", e))?;
    files::write_atomic(&dir.join(OWN_FILE), &data, 0o600)
}

/// Where a user says, as that user, what a remote paste may do in the
/// user's session beyond putting text in (Go's actions.ConsentFile): press
/// Enter, or type a line break as Return, and paste where nothing tells
/// whether the session is locked. The session's agents and paste helpers
/// do either only when it is here as well as in the service's switches, so
/// that an account of the service cannot do it on its own word.
pub const PASTE_CONSENT_FILE: &str = "paste-consent.json";

/// What the user allows a remote paste in the session.
#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct PasteConsent {
    pub enter: bool,
    pub no_lock_check: bool,
}

/// The user's consent in dir (the user's settings' cbb folder): none when
/// there is no file.
pub fn paste_consent(dir: &Path) -> Result<PasteConsent> {
    match std::fs::read(dir.join(PASTE_CONSENT_FILE)) {
        Ok(d) => serde_json::from_slice(&d).context(PASTE_CONSENT_FILE),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(PasteConsent::default()),
        Err(e) => Err(e).context(format!("cannot read {}", dir.join(PASTE_CONSENT_FILE).display())),
    }
}

/// Writes the user's consent in dir, as the user whose folder it is (as
/// set_own_command). A link in place of the folder or the file is refused.
pub fn set_paste_consent(dir: &Path, c: PasteConsent) -> Result<()> {
    for p in [dir.to_path_buf(), dir.join(PASTE_CONSENT_FILE)] {
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(Error::msg(format!("{} is a link, not changed", p.display())));
        }
    }
    std::fs::create_dir_all(dir).context(format!("cannot create {}", dir.display()))?;
    let data = serde_json::to_vec_pretty(&c).map_err(|e| Error::with("encoding the consent", e))?;
    files::write_atomic(&dir.join(PASTE_CONSENT_FILE), &data, 0o600)
}

/// The cbb folder of the settings of the user this process runs as: under
/// sudo root's own, not the sudo user's, and root's from its account when
/// a unit gives it no HOME, for the paste helpers that run as root (the
/// text console's).
pub fn own_settings_dir() -> Option<PathBuf> {
    #[cfg(unix)]
    // SAFETY: geteuid has no preconditions and cannot fail.
    if unsafe { libc::geteuid() } == 0
        && (sudo_home().is_some() || std::env::var_os("HOME").is_none_or(|h| h.is_empty()))
    {
        // SAFETY: getpwuid_r writes into pw and buf, which live for the
        // call; the home it points at lies in buf.
        let home = unsafe {
            let mut pw: libc::passwd = std::mem::zeroed();
            let mut buf = vec![0 as libc::c_char; 4096];
            let mut out: *mut libc::passwd = std::ptr::null_mut();
            if libc::getpwuid_r(0, &mut pw, buf.as_mut_ptr(), buf.len(), &mut out) != 0 || out.is_null() {
                return None;
            }
            std::ffi::CStr::from_ptr(pw.pw_dir).to_string_lossy().into_owned()
        };
        if home.is_empty() {
            return None;
        }
        let base = if cfg!(target_os = "macos") { "Library/Application Support" } else { ".config" };
        return Some(Path::new(&home).join(base).join("cbb"));
    }
    user_config_dir().map(|d| d.join("cbb"))
}

/// The user who ran cbb with sudo or pkexec, when cbb runs as root: the user's id,
/// group and home.
#[cfg(unix)]
pub fn sudo_user() -> Option<(u32, u32, PathBuf)> {
    let id = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u32>().ok());
    if let (Some(uid), Some(gid)) = (id("SUDO_UID"), id("SUDO_GID")) {
        (uid != 0).then_some(())?;
        return Some((uid, gid, sudo_home()?));
    }
    // pkexec, through which the tray runs cbb, names the user by its ID
    // alone.
    pkexec_user(id("PKEXEC_UID")?)
}

/// The group and home of the user uid who ran cbb through pkexec, while
/// cbb runs as root.
#[cfg(unix)]
fn pkexec_user(uid: u32) -> Option<(u32, u32, PathBuf)> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    if uid == 0 || unsafe { libc::geteuid() } != 0 {
        return None;
    }
    account(uid).map(|(gid, home)| (uid, gid, home))
}

/// The home of the user uid, as the system's list of users has it.
#[cfg(all(unix, feature = "ui"))]
pub(crate) fn home_of(uid: u32) -> Option<PathBuf> {
    account(uid).map(|(_, home)| home)
}

/// The group and home of the user uid.
#[cfg(unix)]
fn account(uid: u32) -> Option<(u32, PathBuf)> {
    // SAFETY: getpwuid_r writes into pw and buf, which live for the call;
    // the home it points at lies in buf.
    unsafe {
        let mut pw: libc::passwd = std::mem::zeroed();
        let mut buf = vec![0 as libc::c_char; 4096];
        let mut out: *mut libc::passwd = std::ptr::null_mut();
        if libc::getpwuid_r(uid, &mut pw, buf.as_mut_ptr(), buf.len(), &mut out) != 0 || out.is_null() {
            return None;
        }
        let home = std::ffi::CStr::from_ptr(pw.pw_dir).to_string_lossy().into_owned();
        (!home.is_empty()).then(|| (pw.pw_gid, PathBuf::from(home)))
    }
}

#[cfg(test)]
mod own_tests {
    use super::*;

    /// cbb paste-receive writes the user's consent where the session's
    /// agent reads it (Go's actions.ConsentFile), only the user may read
    /// it, and none is no consent.
    #[test]
    fn paste_consent_for_the_agent() {
        let dir = std::env::temp_dir().join(format!("cbb-consent-{}", std::process::id())).join("cbb");
        assert_eq!(paste_consent(&dir).unwrap(), PasteConsent::default());
        let c = PasteConsent { enter: true, no_lock_check: false };
        set_paste_consent(&dir, c).unwrap();
        assert_eq!(paste_consent(&dir).unwrap(), c);
        let text = std::fs::read_to_string(dir.join(PASTE_CONSENT_FILE)).unwrap();
        assert!(text.contains("\"enter\": true") && text.contains("\"no_lock_check\": false"), "{text}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.join(PASTE_CONSENT_FILE)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    /// cbb action add writes the user's own command where the session's
    /// agent reads it (Go's actions.OwnFile), only the user may read it,
    /// and removing the action takes it away.
    #[test]
    fn own_commands_for_the_agent() {
        let dir = std::env::temp_dir().join(format!("cbb-own-{}", std::process::id())).join("cbb");
        let cmd = vec!["/usr/local/bin/backup".to_string(), "--quick".to_string()];
        set_own_command(&dir, "backup", &cmd).unwrap();
        set_own_command(&dir, "notes", &["/usr/bin/true".to_string()]).unwrap();
        let all = own_commands(&dir).unwrap();
        assert_eq!(all.get("backup"), Some(&cmd));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.join(OWN_FILE)).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let raw: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join(OWN_FILE)).unwrap()).unwrap();
        assert_eq!(raw["backup"], serde_json::json!(["/usr/local/bin/backup", "--quick"]));
        set_own_command(&dir, "backup", &[]).unwrap();
        assert!(!own_commands(&dir).unwrap().contains_key("backup"));
        assert!(own_commands(&dir).unwrap().contains_key("notes"));
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    /// A link in place of the folder or the file is left alone: the target
    /// is neither written nor changed.
    #[cfg(unix)]
    #[test]
    fn own_commands_leave_links_alone() {
        let top = std::env::temp_dir().join(format!("cbb-own-link-{}", std::process::id()));
        let elsewhere = top.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("keep"), b"keep").unwrap();
        let cmd = vec!["/usr/bin/true".to_string()];

        let dir = top.join("linked-dir");
        std::os::unix::fs::symlink(&elsewhere, &dir).unwrap();
        assert!(set_own_command(&dir, "a", &cmd).is_err());
        assert!(!elsewhere.join(OWN_FILE).exists());

        let dir = top.join("cbb");
        std::fs::create_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(elsewhere.join("keep"), dir.join(OWN_FILE)).unwrap();
        assert!(set_own_command(&dir, "a", &cmd).is_err());
        assert_eq!(std::fs::read(elsewhere.join("keep")).unwrap(), b"keep");
        std::fs::remove_dir_all(&top).unwrap();
    }

    /// Each preset runs its logind tool with the arguments of
    /// docs/reference/actions.md, polkit's no is a refusal the user fixes
    /// there, any other failure says what the tool said, and a system
    /// without the tool or a preset this device does not have runs nothing.
    #[cfg(unix)]
    #[test]
    fn presets_run_their_logind_tools() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("cbb-actions-tools-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.to_str().unwrap();
        let tool = |name: &str, body: &str| {
            let p = dir.join(name);
            std::fs::write(&p, format!("#!/bin/sh\necho \"$0 $*\" >> {d}/ran\n{body}\n")).unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        tool("loginctl", "exit 0");
        tool("systemctl", "echo 'Interactive authentication required.' >&2; exit 1");
        tool("shutdown", "echo 'no such thing' >&2; exit 3");
        assert!(run_from(LOCK, &["/nonexistent", d]).is_ok());
        match run_from(SLEEP, &[d]) {
            Err(Failure::Refused(r)) => assert!(r.contains("cbb action enable sleep"), "{r}"),
            other => panic!("sleep: {other:?}"),
        }
        match run_from(REBOOT, &[d]) {
            Err(Failure::Failed(e)) => {
                assert!(e.to_string().contains("-r +1") && e.to_string().contains("no such thing"), "{e}")
            }
            other => panic!("reboot: {other:?}"),
        }
        let _ = run_from(SHUTDOWN, &[d]);
        let _ = run_from(CANCEL, &[d]);
        let ran = std::fs::read_to_string(dir.join("ran")).unwrap();
        let want = [
            format!("{d}/loginctl lock-sessions"),
            format!("{d}/systemctl suspend"),
            format!("{d}/shutdown -r +1"),
            format!("{d}/shutdown -P +1"),
            format!("{d}/shutdown -c"),
        ];
        assert_eq!(ran.lines().collect::<Vec<_>>(), want);
        match run_from(LOCK, &["/nonexistent"]) {
            Err(Failure::Failed(e)) => assert!(e.to_string().contains("no loginctl"), "{e}"),
            other => panic!("no tool: {other:?}"),
        }
        assert!(matches!(run_from("dance", &[d]), Err(Failure::Refused(r)) if r.contains("no action")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
