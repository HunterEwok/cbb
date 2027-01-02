// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Bug reports (docs/core-api.md, "Bug reports"), for every engine of the
//! app API (docs/api.md, "Bug reports"): the service on a computer and the
//! engine inside a phone's app keep them the same way, in their folder.
//!
//! One report at a time waits for the person's answer, in `panic.json`:
//! the engine's own break, or one the app filed (`report`). The service is
//! built with `panic = "abort"`: a panic ends it and the system starts it
//! again; before it ends, the hook installed here writes what broke and the
//! service's recent log lines there. The apps ask the person ("Oops,
//! something broke") and answer; with "Always allow" the engine sends by
//! itself. The core builds, filters and seals the report and keeps the
//! state, in `bug.json`. The service posts with curl; an engine inside the
//! app posts nothing itself: a report to send waits in the state's queue,
//! which the app takes (`outbox`), posts and answers (`sent`).

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{Value, json};

use crate::error::{Context, Error, Result};

/// The file the panic hook writes.
const PANIC_FILE: &str = "panic.json";
/// The core's bug report state.
const STATE_FILE: &str = "bug.json";
/// What broke and where, as the ffi's guard says it.
fn describe(info: &std::panic::PanicHookInfo<'_>) -> String {
    let p = info.payload();
    let what = p
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| p.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic without a message".to_string());
    let at = info.location().map(|l| format!(" at {}:{}:{}", l.file(), l.line(), l.column())).unwrap_or_default();
    let t = std::thread::current();
    let name = t.name().map(|n| format!(" in thread {n}")).unwrap_or_default();
    format!("panic: {what}{at}{name}")
}

/// Puts the hook in place for the service's process: a panic writes
/// panic.json in dir before the earlier hook runs and the process ends.
pub fn install(dir: &Path) {
    let dir = dir.to_path_buf();
    let earlier = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let details = describe(info);
        let log = cbb_core::bug::recent();
        let body = json!({ "details": details, "log": log, "at_ms": crate::uptime::wall_ms() });
        write_panic(&dir, &body);
        earlier(info);
    }));
}

/// The messages of Rust's own panics, which a panic line keeps as
/// templates: their values (a length, an error's text) go as `<...>`.
const STD_PANICS: &[&str] = &[
    "called `Result::unwrap()` on an `Err` value: {}",
    "called `Option::unwrap()` on a `None` value",
    "index out of bounds: the len is {} but the index is {}",
    "attempt to {} with overflow",
    "attempt to divide by zero",
    "byte index {} is not a char boundary; {}",
    "already borrowed: {}",
    "already mutably borrowed: {}",
    "internal error: entered unreachable code",
    "not yet implemented",
];

/// An error's or a panic's text as a bug report takes it: each line the
/// template of the sources it was made from (cbb_core::en!), each value as
/// `<...>`, the type of a cause the line names, and a panic's place in the
/// code and thread; a line no template makes is `<...>`. Nothing of the
/// text itself goes: only words of the code.
pub fn anonymous(text: &str) -> String {
    let shape = |m: &str| {
        crate::l10n::template_of(m)
            .or_else(|| crate::l10n::template_among(STD_PANICS.iter().copied(), m))
            .map_or_else(|| "<...>".to_string(), cbb_core::bug::template)
    };
    let line = |l: &str| -> String {
        if let Some(p) = panic_line(l) {
            return format!("panic: {}{}{}", shape(p.what), p.at, p.thread);
        }
        // `message (Type: Debug)`, as Error::details writes a cause: the
        // type stays when it is a path of the code.
        for (at, _) in l.match_indices(" (") {
            let rest = &l[at + 2..];
            if let Some((ty, _)) = rest.split_once(": ")
                && ty.contains("::")
                && ty.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '<' | '>' | ','))
            {
                return format!("{} ({ty})", shape(&l[..at]));
            }
        }
        shape(l)
    };
    text.lines().filter(|l| !l.trim().is_empty()).map(line).collect::<Vec<_>>().join("\n")
}

/// A panic's line as describe writes it, cut into its message, its place
/// in the code (` at file:line:column`) and its thread (` in thread name`).
struct PanicLine<'a> {
    what: &'a str,
    at: &'a str,
    thread: &'a str,
}

fn panic_line(l: &str) -> Option<PanicLine<'_>> {
    let rest = l.strip_prefix("panic: ")?;
    let (rest, thread) = match rest.rfind(" in thread ") {
        Some(i) => rest.split_at(i),
        None => (rest, ""),
    };
    let i = rest.rfind(" at ")?;
    let (what, at) = rest.split_at(i);
    // file:line:column, a path of the sources with two numbers after it.
    let mut parts = at[4..].rsplitn(3, ':');
    let numbers = parts.next()?.parse::<u32>().is_ok() && parts.next()?.parse::<u32>().is_ok();
    let file = parts.next()?;
    let source = file.ends_with(".rs") && !file.contains(char::is_whitespace);
    // A thread's name is the code's own, as words and dashes.
    let named = thread.chars().all(|c| c.is_ascii_alphanumeric() || " -_:".contains(c));
    (numbers && source && named).then_some(PanicLine { what, at, thread })
}

/// Writes panic.json in dir whole or not at all (write_atomic takes no lock,
/// so a panic hook may call it), for the service's user alone: its log lines
/// are not filtered yet. A power cut while the service dies leaves the report
/// before, never half of one.
fn write_panic(dir: &Path, body: &Value) {
    let _ = crate::files::write_atomic(&dir.join(PANIC_FILE), body.to_string().as_bytes(), 0o600);
}

/// An engine's bug reports, in its folder.
pub struct Bugs {
    dir: PathBuf,
    lock: Mutex<()>,
    /// The engine posts the reports itself (the service, with curl), or the
    /// app takes them from the queue.
    posts: bool,
    /// Where the reports go: the project's receiver, or in a test an
    /// address that refuses.
    url: String,
}

impl Bugs {
    /// The service's, which posts with curl.
    pub fn new(dir: &Path) -> Bugs {
        Bugs { dir: dir.to_path_buf(), lock: Mutex::new(()), posts: true, url: cbb_core::bug::URL.to_string() }
    }

    /// An engine's inside the app, whose app posts the reports.
    pub fn in_app(dir: &Path) -> Bugs {
        Bugs { dir: dir.to_path_buf(), lock: Mutex::new(()), posts: false, url: cbb_core::bug::URL.to_string() }
    }

    /// The report that waits, as the core's input without names and time:
    /// one the app filed, or the service's panic with its details and log
    /// lines.
    fn pending(&self) -> Option<Value> {
        let v: Value = serde_json::from_slice(&std::fs::read(self.dir.join(PANIC_FILE)).ok()?).ok()?;
        if let Some(i) = v.get("input").filter(|i| i.is_object()) {
            return Some(i.clone());
        }
        let details = v.get("details")?.as_str()?.to_string();
        let log: Vec<String> = v
            .get("log")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|l| l.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        Some(json!({
            "kind": "panic",
            "code": 5,
            "name": "panic",
            "message": "Something in CBB broke, and it started again.",
            "details": details,
            "app": "cbb",
            "version": crate::service::VERSION,
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "log": log,
        }))
    }

    /// Files a break's report, the core's input without names and time
    /// (docs/core-api.md, "bug_report"): it waits for the person's answer,
    /// in place of one that waited.
    pub fn report(&self, input: Value) -> Result<()> {
        let _g = self.lock.lock().unwrap();
        let body = json!({ "input": input, "at_ms": crate::uptime::wall_ms() });
        crate::files::write_atomic(&self.dir.join(PANIC_FILE), body.to_string().as_bytes(), 0o600)
    }

    /// Whether a report waits for the user's answer.
    pub fn waiting(&self) -> bool {
        self.dir.join(PANIC_FILE).exists()
    }

    fn state(&self) -> Value {
        std::fs::read(self.dir.join(STATE_FILE))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| json!({}))
    }

    fn keep(&self, answer: &Value) -> Result<()> {
        if let Some(s) = answer.get("state") {
            crate::files::write_atomic(&self.dir.join(STATE_FILE), s.to_string().as_bytes(), 0o600)?;
        }
        Ok(())
    }

    /// The core's answer to op with args, its `ok`.
    fn core(op: &str, args: Value) -> Result<Value> {
        let req = json!({ "abi": cbb_core::api::ABI, "op": op, "args": args });
        let a: Value = serde_json::from_slice(&cbb_core::api::call(req.to_string().as_bytes()))
            .context(cbb_core::en!("the core's answer does not read"))?;
        if let Some(e) = a.get("error") {
            return Err(Error::msg(format!(
                "{} ({})",
                e.get("message").and_then(Value::as_str).unwrap_or("the core refused"),
                e.get("details").and_then(Value::as_str).unwrap_or_default()
            )));
        }
        a.get("ok").cloned().ok_or_else(|| Error::msg(cbb_core::en!("the core's answer has no ok")))
    }

    /// The report that waits, as the core makes it (`ask`, `send` or
    /// `skip` and the report), with names replaced; None when none waits.
    pub fn offer(&self, names: &[String]) -> Result<Option<Value>> {
        let _g = self.lock.lock().unwrap();
        let Some(mut input) = self.pending() else { return Ok(None) };
        // The names the report was filed with, and the group's now.
        let mut all: Vec<String> = input
            .get("names")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|n| n.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        all.extend(names.iter().cloned());
        all.sort();
        all.dedup();
        input["names"] = json!(all);
        // An error's or a panic's message and details are its text, which
        // may hold what was put into it: only their templates go.
        for key in ["message", "details"] {
            let text = input.get(key).and_then(Value::as_str).unwrap_or_default();
            input[key] = json!(anonymous(text));
        }
        input["now_ms"] = json!(crate::uptime::wall_ms());
        Self::core("bug_report", json!({ "input": input, "state": self.state() })).map(Some)
    }

    /// The report that waits as engine.bug answers it (docs/api.md, "Bug
    /// reports"): empty when none waits.
    pub fn answer(&self, names: &[String]) -> Result<cbb_api::v1::EngineBugResult> {
        let Some(o) = self.offer(names)? else { return Ok(Default::default()) };
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let report = o.get("report").cloned().unwrap_or(Value::Null);
        Ok(cbb_api::v1::EngineBugResult {
            report: if report.is_null() {
                String::new()
            } else {
                serde_json::to_string_pretty(&report).unwrap_or_default()
            },
            details: report.get("details").map(text).unwrap_or_default(),
            action: o.get("action").map(text).unwrap_or_default(),
            offer_always: o.get("offer_always").and_then(Value::as_bool).unwrap_or(false),
            fixed_in: o.get("fixed_in").map(text).unwrap_or_default(),
        })
    }

    /// The user allowed the report, and maybe always: it goes, and the
    /// panic no longer waits.
    pub fn allow(&self, always: bool, names: &[String]) -> Result<()> {
        let offer = self.offer(names)?;
        {
            let _g = self.lock.lock().unwrap();
            let a = Self::core("bug_allow", json!({ "state": self.state(), "always": always }))?;
            self.keep(&a)?;
            let _ = std::fs::remove_file(self.dir.join(PANIC_FILE));
        }
        if let Some(o) = offer {
            self.send_offer(&o);
        }
        Ok(())
    }

    /// The user cancelled the report: nothing goes, and the panic no longer
    /// waits.
    pub fn cancel(&self) {
        let _g = self.lock.lock().unwrap();
        let _ = std::fs::remove_file(self.dir.join(PANIC_FILE));
    }

    /// At the start, and after a new report: one the user allowed always
    /// goes by itself, one the core would not make again stops waiting,
    /// and the service sends again the reports that could not go.
    pub fn start(&self, names: &[String], log: &(dyn Fn(&str) + Send + Sync)) {
        match self.offer(names) {
            Ok(Some(o)) => match o.get("action").and_then(Value::as_str) {
                Some("send") => {
                    let _ = std::fs::remove_file(self.dir.join(PANIC_FILE));
                    self.send_offer(&o);
                }
                Some("skip") => {
                    log(&cbb_core::said!(
                        "cbb: the service broke and started again; this break was reported for this version before"
                    ));
                    let _ = std::fs::remove_file(self.dir.join(PANIC_FILE));
                }
                _ => log(&cbb_core::said!("cbb: the service broke and started again; the app asks to send a report")),
            },
            Ok(None) => {}
            Err(e) => log(&cbb_core::said!("cbb: no bug report: {}", e.for_log())),
        }
        if !self.posts {
            return;
        }
        let pending = {
            let _g = self.lock.lock().unwrap();
            Self::core("bug_pending", json!({ "state": self.state(), "now_ms": crate::uptime::wall_ms() }))
        };
        if let Ok(p) = pending {
            let _ = self.keep(&p);
            for q in p.get("queue").and_then(Value::as_array).cloned().unwrap_or_default() {
                let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
                self.send(&s("fingerprint"), &s("version"), &s("post"), &self.url);
            }
        }
    }

    fn send_offer(&self, o: &Value) {
        let s = |v: Option<&Value>| v.and_then(Value::as_str).unwrap_or_default().to_string();
        self.send(&s(o.get("fingerprint")), &s(o.pointer("/report/version")), &s(o.get("post")), &self.url);
    }

    /// Posts a report's body, and keeps whether it went; inside the app it
    /// waits in the queue for the app (`outbox`).
    fn send(&self, fingerprint: &str, version: &str, body: &str, url: &str) {
        if body.is_empty() {
            return;
        }
        if !self.posts {
            self.keep_sent(fingerprint, version, body, false, "");
            return;
        }
        let fixed = post(url, body.as_bytes()).ok().map(|answer| {
            serde_json::from_slice::<Value>(&answer)
                .ok()
                .and_then(|v| v.get("fixed_in").and_then(Value::as_str).map(str::to_string))
                .unwrap_or_default()
        });
        self.keep_sent(fingerprint, version, body, fixed.is_some(), &fixed.unwrap_or_default());
    }

    fn keep_sent(&self, fingerprint: &str, version: &str, body: &str, ok: bool, fixed_in: &str) {
        let _g = self.lock.lock().unwrap();
        let args = json!({
            "state": self.state(),
            "fingerprint": fingerprint,
            "version": version,
            "post": body,
            "ok": ok,
            "fixed_in": fixed_in,
            "now_ms": crate::uptime::wall_ms(),
        });
        if let Ok(a) = Self::core("bug_sent", args) {
            let _ = self.keep(&a);
        }
    }

    /// The reports for the app to post now (an engine inside the app): the
    /// queue, without those too old: fingerprint, version, url and body.
    pub fn outbox(&self) -> Result<Vec<(String, String, String, String)>> {
        let _g = self.lock.lock().unwrap();
        let p = Self::core("bug_pending", json!({ "state": self.state(), "now_ms": crate::uptime::wall_ms() }))?;
        self.keep(&p)?;
        let queue = p.get("queue").and_then(Value::as_array).cloned().unwrap_or_default();
        Ok(queue
            .iter()
            .map(|q| {
                let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
                (s("fingerprint"), s("version"), cbb_core::bug::URL.to_string(), s("post"))
            })
            .collect())
    }

    /// The app posted a report of the outbox (ok, maybe with the release
    /// that fixes it), or it did not go and waits for its next try.
    pub fn sent(&self, fingerprint: &str, ok: bool, fixed_in: &str) -> Result<()> {
        let st = self.state();
        let q = st
            .get("queue")
            .and_then(Value::as_array)
            .and_then(|q| q.iter().find(|q| q.get("fingerprint").and_then(Value::as_str) == Some(fingerprint)).cloned())
            .ok_or_else(|| Error::msg(cbb_core::en!("no report with this fingerprint waits")))?;
        let s = |k: &str| q.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
        self.keep_sent(fingerprint, &s("version"), &s("post"), ok, fixed_in);
        Ok(())
    }
}

/// Posts body to url with curl, https only, and returns the answer.
pub fn post(url: &str, body: &[u8]) -> Result<Vec<u8>> {
    if !url.starts_with("https://") {
        return Err(Error::msg(cbb_core::en!("a bug report goes only over https")));
    }
    let mut child = Command::new("curl")
        .args([
            "-fsS",
            "--proto",
            "=https",
            "--max-time",
            "30",
            "--max-filesize",
            "4096",
            "-A",
            "cbb",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context(cbb_core::en!("sending a bug report needs curl"))?;
    child
        .stdin
        .take()
        .ok_or_else(|| Error::msg(cbb_core::en!("curl took no input")))?
        .write_all(body)
        .context(cbb_core::en!("cannot hand curl the report"))?;
    let out = wait(child, Duration::from_secs(40))?;
    Ok(out)
}

/// Waits for child, at most time, and returns what it wrote.
fn wait(child: std::process::Child, time: Duration) -> Result<Vec<u8>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let out = rx
        .recv_timeout(time)
        .map_err(|_| Error::msg(cbb_core::en!("curl took too long")))?
        .context(cbb_core::en!("curl did not finish"))?;
    if !out.status.success() {
        return Err(Error::msg(cbb_core::en!("the bug report did not go")));
    }
    Ok(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests that keep log lines or set the panic hook run one at a
    /// time: the recent lines and the hook are the process's, and cargo
    /// test runs the tests of a binary on threads side by side.
    static SERIAL: Mutex<()> = Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The panic's file, with its unfiltered log, is the service user's
    /// alone.
    #[cfg(unix)]
    #[test]
    fn the_panic_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("cbb-panic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        write_panic(&dir, &json!({"details": "panic: x", "log": ["a line"]}));
        let mode = std::fs::metadata(dir.join(PANIC_FILE)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// panic.json cut at every step: the report before stays whole.
    #[test]
    fn a_panic_report_cut_short_leaves_the_one_before() {
        use cbb_engine::whole::faults::{self, How};
        let dir = std::env::temp_dir().join(format!("cbb-panic-cut-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        write_panic(&dir, &json!({"details": "panic: first", "log": []}));
        let before = std::fs::read(dir.join(PANIC_FILE)).unwrap();
        for step in 0..200 {
            for how in [How::Dies, How::Fails] {
                faults::at(step, how);
                write_panic(&dir, &json!({"details": "panic: second", "log": ["a line"]}));
                let now = std::fs::read(dir.join(PANIC_FILE)).unwrap();
                assert!(now == before || serde_json::from_slice::<Value>(&now).is_ok(), "step {step}: a torn report");
                if now != before {
                    // Renamed: the new report, whole.
                    assert!(String::from_utf8_lossy(&now).contains("panic: second"));
                    std::fs::write(dir.join(PANIC_FILE), &before).unwrap();
                }
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_panic_waits_until_the_user_answers() {
        let _serial = serial();
        let dir = std::env::temp_dir().join(format!("cbb-bugs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // An address that refuses: the report the user allows waits.
        let b = Bugs { url: "https://127.0.0.1:1/".into(), ..Bugs::new(&dir) };
        assert!(!b.waiting());
        assert!(b.offer(&[]).unwrap().is_none());
        std::fs::write(
            dir.join(PANIC_FILE),
            json!({"details": "panic: boom at member/src/x.rs:1:2 in thread node", "log": ["dialed 192.168.0.2 for pi"]})
                .to_string(),
        )
        .unwrap();
        assert!(b.waiting());
        let o = b.offer(&["pi".into()]).unwrap().unwrap();
        assert_eq!(o["report"]["where"], "member/src/x.rs:1:2", "{o}");
        assert_eq!(o["report"]["app"], "cbb");
        let log = o["report"]["log"].to_string();
        assert!(!log.contains("192.168.0.2") && !log.contains("pi\""), "{log}");
        // Allowing seals the report to the robot and posts it; the address
        // refuses, so it waits in the queue, and the panic no longer waits.
        b.allow(false, &[]).unwrap();
        assert!(!b.waiting());
        let st: Value = serde_json::from_slice(&std::fs::read(dir.join(STATE_FILE)).unwrap()).unwrap();
        assert_eq!(st["allowed"], 1);
        assert_eq!(st["queue"].as_array().map(Vec::len), Some(1), "{st}");
        std::fs::write(dir.join(PANIC_FILE), r#"{"details":"panic: again"}"#).unwrap();
        b.cancel();
        assert!(!b.waiting());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbb-bugs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The service's lines reach a report as their templates, cut at a
    /// character, the last of them only.
    #[test]
    fn remember_keeps_the_last_lines_cut_at_a_character() {
        let _serial = serial();
        let line = cbb_core::said!("\u{e9}{}", "\u{e9}".repeat(cbb_core::bug::MAX_LINE));
        assert!(line.len() > cbb_core::bug::MAX_LINE);
        let r = cbb_core::bug::recent();
        let kept = r.iter().rfind(|l| l.starts_with('\u{e9}')).unwrap();
        assert_eq!(kept, "\u{e9}<...>");
        for i in 0..cbb_core::bug::MAX_LINES + 3 {
            let _ = cbb_core::said!("line {i}");
        }
        let r = cbb_core::bug::recent();
        assert!(r.len() <= cbb_core::bug::MAX_LINES);
        assert!(r.iter().all(|l| l == "line <...>" || !l.starts_with("line ")), "{r:?}");
    }

    /// An error's text goes as the templates it was made from and the
    /// types of its causes, never its own words.
    #[test]
    fn an_error_goes_as_its_templates() {
        let details = "The group's main device Kitchen does not answer.\n\
                       cannot read /Users/zoe/tax-return.pdf (std::io::error::Error: Os { code: 2, kind: NotFound })\n\
                       Kitchen said no (Kitchen: 1)";
        let got = anonymous(details);
        assert_eq!(
            got,
            "The group's main device <...> does not answer.\ncannot read <...> (std::io::error::Error)\n<...>"
        );
        assert!(!got.contains("Kitchen") && !got.contains("tax") && !got.contains("zoe"), "{got}");
        assert_eq!(anonymous(""), "");
    }

    /// A panic's line keeps its place in the code and its thread, and its
    /// message only as Rust's or the sources' template.
    #[test]
    fn a_panic_goes_as_its_place_and_template() {
        let at = " at member/src/bugs.rs:12:5 in thread clip-watch";
        let unwrap = format!("panic: called `Result::unwrap()` on an `Err` value: \"/Users/zoe/a.txt\"{at}");
        assert_eq!(anonymous(&unwrap), format!("panic: called `Result::unwrap()` on an `Err` value: <...>{at}"));
        let own = format!("panic: zoe's secret{at}");
        assert_eq!(anonymous(&own), format!("panic: <...>{at}"));
        let bounds = "panic: index out of bounds: the len is 3 but the index is 7 at core/src/a.rs:1:2";
        assert_eq!(
            anonymous(bounds),
            "panic: index out of bounds: the len is <...> but the index is <...> at core/src/a.rs:1:2"
        );
        // Not a place of the code: the whole line is a value.
        assert_eq!(anonymous("panic: x at zoe's house"), "<...>");
    }

    #[test]
    fn the_hook_writes_what_broke_and_where() {
        let _serial = serial();
        let dir = fresh("hook");
        let _ = cbb_core::said!("before the panic {}", "a value");
        install(&dir);
        let r = std::thread::Builder::new()
            .name("breaker".into())
            .spawn(|| std::panic::panic_any(String::from("the test breaks")))
            .unwrap()
            .join();
        let _ = std::panic::take_hook();
        assert!(r.is_err());
        let v: Value = serde_json::from_slice(&std::fs::read(dir.join(PANIC_FILE)).unwrap()).unwrap();
        let details = v["details"].as_str().unwrap();
        assert!(details.starts_with("panic: the test breaks at "), "{details}");
        assert!(details.ends_with(" in thread breaker"), "{details}");
        assert!(v["log"].as_array().unwrap().iter().any(|l| l == "before the panic <...>"), "{v}");
        assert!(!v.to_string().contains("a value"), "{v}");
        let b = Bugs::new(&dir);
        assert!(b.waiting());
        assert_eq!(b.pending().unwrap()["details"], details);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_report_that_cannot_go_waits_and_goes_again_at_the_start() {
        let dir = fresh("queue");
        // An address that refuses: curl fails, and the report waits.
        let refuses = "https://127.0.0.1:1/";
        let b = Bugs { url: refuses.into(), ..Bugs::new(&dir) };
        b.send("fp", "0.6.0", "{\"sealed\":1}", refuses);
        let st = b.state();
        assert_eq!(st["queue"][0]["fingerprint"], "fp", "{st}");
        // A panic at the start waits for the user's answer, and the waiting
        // report is tried again and still waits.
        std::fs::write(dir.join(PANIC_FILE), r#"{"details":"panic: at the start"}"#).unwrap();
        let lines = Mutex::new(Vec::<String>::new());
        b.start(&[], &|l: &str| lines.lock().unwrap().push(l.to_string()));
        assert!(b.waiting());
        assert!(lines.lock().unwrap().iter().any(|l| l.contains("the app asks to send a report")), "{lines:?}");
        assert_eq!(b.state()["queue"][0]["fingerprint"], "fp");
        assert_eq!(b.state()["queue"].as_array().unwrap().len(), 1);
        // An empty post is not sent at all.
        b.send("other", "0.6.0", "", refuses);
        assert_eq!(b.state()["queue"].as_array().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A report the app files waits like a panic of the engine's, and an
    /// engine inside the app hands the reports to send to the app.
    #[test]
    fn an_app_files_its_report_and_posts_it_from_the_outbox() {
        let dir = fresh("app");
        let b = Bugs::in_app(&dir);
        b.report(json!({
            "kind": "error", "code": 5, "name": "app/broke", "message": "The app broke.",
            "details": "in the screen of 192.168.0.2 for Office Mac", "app": "ios", "version": "0.6.0", "os": "ios",
            "log": ["a line"], "names": ["Office Mac"]
        }))
        .unwrap();
        assert!(b.waiting());
        let o = b.offer(&[]).unwrap().unwrap();
        assert_eq!(o["report"]["app"], "ios", "{o}");
        let details = o["report"]["details"].to_string();
        assert!(!details.contains("192.168.0.2") && !details.contains("Office Mac"), "{o}");
        // Nothing posts here: a report to send waits in the queue, and the
        // app answers how it went.
        b.send("fp", "0.6.0", "{\"sealed\":1}", cbb_core::bug::URL);
        let out = b.outbox().unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].0.as_str(), out[0].1.as_str(), out[0].3.as_str()), ("fp", "0.6.0", "{\"sealed\":1}"));
        b.sent("fp", false, "").unwrap();
        assert_eq!(b.outbox().unwrap().len(), 1, "a report that did not go waits");
        b.sent("fp", true, "0.6.1").unwrap();
        assert!(b.outbox().unwrap().is_empty());
        assert_eq!(b.state()["sent"][0]["fixed_in"], "0.6.1");
        assert!(b.sent("fp", true, "").is_err(), "no such report waits now");
        // The start leaves the queue to the app.
        b.send("fp2", "0.6.0", "{}", cbb_core::bug::URL);
        b.start(&[], &|_: &str| {});
        assert_eq!(b.outbox().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_broken_state_or_panic_file_reads_as_none() {
        let dir = fresh("broken");
        let b = Bugs::new(&dir);
        std::fs::write(dir.join(STATE_FILE), "not json").unwrap();
        assert_eq!(b.state(), json!({}));
        std::fs::write(dir.join(PANIC_FILE), "{").unwrap();
        assert!(b.waiting() && b.pending().is_none());
        std::fs::write(dir.join(PANIC_FILE), r#"{"log":["x"]}"#).unwrap();
        assert!(b.pending().is_none());
        std::fs::write(dir.join(PANIC_FILE), r#"{"details":"d","log":[1,"x"]}"#).unwrap();
        assert_eq!(b.pending().unwrap()["log"], json!(["x"]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_report_goes_only_over_https() {
        let e = post("http://127.0.0.1:1/", b"{}").unwrap_err();
        assert!(e.to_string().contains("only over https"), "{e}");
        let e = post("https://127.0.0.1:1/", b"{}").unwrap_err();
        assert!(e.to_string().contains("did not go"), "{e}");
    }

    #[test]
    fn the_core_refusal_reads_as_an_error() {
        let e = Bugs::core("no_such_op", json!({})).unwrap_err();
        assert!(!e.to_string().is_empty());
    }

    /// The recent lines stay within their bounds however many come: a
    /// service up for months keeps at most MAX_LINES lines of MAX_LINE bytes,
    /// none with a value.
    #[test]
    fn the_recent_lines_stay_bounded() {
        let _serial = serial();
        let long = "\u{2}\u{436}\"".repeat(cbb_core::bug::MAX_LINE);
        for i in 0..cbb_core::bug::MAX_LINES * 4 {
            let _ = cbb_core::said!("{i} {long}");
        }
        let r = cbb_core::bug::recent();
        assert!(r.len() <= cbb_core::bug::MAX_LINES, "{} lines", r.len());
        assert!(r.iter().all(|l| l.len() <= cbb_core::bug::MAX_LINE && !l.contains('\u{436}')));
    }
}
