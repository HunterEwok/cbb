// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The other programs of a Mac: osascript, which reaches AppKit's
//! pasteboards from JavaScript, and system tools that the test plays. The
//! pasteboard is one with a name of the test's own, so the tests leave the
//! user's alone.

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::computer::{Session, until};

/// The formats with which a program copies a text and a file.
pub const TEXT: &str = "public.utf8-plain-text";
pub const FILES: &str = "public.file-url";
pub const HTML: &str = "public.html";
pub const PNG: &str = "public.png";

/// run(name, op, what): put has the pasteboard hold what the file says, and
/// get returns the one format asked for, null without it. The Mac offers each
/// picture as a TIFF too, which takes hundreds of megabytes for a photo, so
/// nothing reads every format.
const SCRIPT: &str = r#"
ObjC.import('AppKit');
function run([name, op, what]) {
  const pb = $.NSPasteboard.pasteboardWithName(name);
  if (op === 'put') {
    const text = $.NSString.stringWithContentsOfFileEncodingError(what, $.NSUTF8StringEncoding, $());
    const want = JSON.parse(ObjC.unwrap(text));
    pb.clearContents;
    if (want.pause > 0) delay(want.pause);
    for (const {format, data} of want.formats) {
      const d = $.NSData.alloc.initWithBase64EncodedStringOptions(data, 0);
      if (!pb.setDataForType(d, format)) throw new Error('the pasteboard refused ' + format);
    }
    return '';
  }
  if (op === 'release') {
    pb.releaseGlobally;
    return '';
  }
  if (!(ObjC.deepUnwrap(pb.types) || []).includes(what)) return 'null';
  const d = pb.dataForType(what);
  return JSON.stringify(d.isNil() ? '' : ObjC.unwrap(d.base64EncodedStringWithOptions(0)));
}
"#;

/// The pasteboard as another program has it.
pub struct Clipboard {
    name: String,
    file: PathBuf,
}

impl Clipboard {
    pub fn new(name: &str, dir: &Path) -> Clipboard {
        Clipboard { name: name.into(), file: dir.join("copy.json") }
    }

    fn script(&self, op: &str, what: impl AsRef<OsStr>) -> String {
        let out = Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", SCRIPT, &self.name, op])
            .arg(what)
            .output()
            .unwrap();
        assert!(out.status.success(), "osascript: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim_end_matches('\n').into()
    }

    /// Copies, as a program does that offers these formats.
    pub fn put(&self, formats: &[(String, Vec<u8>)]) {
        self.put_slowly(formats, Duration::ZERO);
    }

    /// As put, by a program that empties the pasteboard first and has the
    /// copy only after a pause.
    pub fn put_slowly(&self, formats: &[(String, Vec<u8>)], pause: Duration) {
        let formats: Vec<Value> =
            formats.iter().map(|(f, d)| json!({"format": f, "data": STANDARD.encode(d)})).collect();
        let copy = json!({"pause": pause.as_secs_f64(), "formats": formats});
        std::fs::write(&self.file, copy.to_string()).unwrap();
        self.script("put", &self.file);
    }

    /// Copies a text.
    pub fn put_text(&self, text: &str) {
        self.put(&[(TEXT.into(), text.into())]);
    }

    /// What the pasteboard holds in this format.
    pub fn get(&self, format: &str) -> Option<Vec<u8>> {
        let out = self.script("get", format);
        let data: Option<String> =
            serde_json::from_str(&out).unwrap_or_else(|e| panic!("osascript said {out:?} for {format}: {e}"));
        data.map(|d| STANDARD.decode(d).unwrap())
    }

    pub fn text(&self) -> Option<String> {
        self.get(TEXT).map(|t| String::from_utf8(t).unwrap())
    }

    /// The paths of the files that were copied.
    pub fn files(&self) -> Vec<PathBuf> {
        let Some(url) = self.get(FILES) else { return Vec::new() };
        let url = String::from_utf8(url).unwrap();
        // The first item's alone, which is enough for the tests.
        let path = url.trim_end_matches('/').strip_prefix("file://").unwrap_or_else(|| panic!("{url}"));
        vec![PathBuf::from(path.replace("%20", " "))]
    }

    /// The copy of a file, as the Finder makes it.
    pub fn of_file(path: &Path) -> (String, Vec<u8>) {
        (FILES.into(), format!("file://{}", path.display().to_string().replace(' ', "%20")).into_bytes())
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.script("release", "");
        }
    }
}

/// The system's tools, as the test plays them: each writes what it was asked
/// into a file, and ends as the test says.
fn tools(s: &Session) {
    for name in ["pmset", "osascript"] {
        let at = s.dir.join("tools").join(name);
        let script = "#!/bin/sh\nprintf '%s\\n' \"$(basename \"$0\") $*\" >>\"$0.asked\"\n[ -e \"$0.fails\" ] || exit 0\ncat \"$0.fails\" >&2\nexit 1\n";
        std::fs::write(&at, script).unwrap();
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn asked(s: &Session, name: &str) -> String {
    std::fs::read_to_string(s.dir.join("tools").join(format!("{name}.asked"))).unwrap_or_default()
}

/// A program that empties the pasteboard first and copies later is heard all
/// the same: the change counter moves only when it empties it.
#[test]
fn hears_a_program_that_copies_slowly() {
    let s = Session::new().unwrap();
    let (_a, mut w) = s.link();
    s.clipboard.put_slowly(&[(TEXT.into(), b"after a while".into())], Duration::from_secs(2));
    assert_eq!(w.expect("copied").payload, b"after a while");
}

/// A Mac's agent puts nothing in, which is the Mac app's work.
#[test]
fn offers_no_paste() {
    let s = Session::new().unwrap();
    let (_a, mut w) = s.link();
    assert_eq!(w.first.h["inject"], Value::Null);
    let m = w.inject(json!({"seq": 1, "method": "paste"}), "x");
    assert_eq!(m.h["refused"], true, "{:?}", m.h);
    assert_eq!(s.clipboard.text(), None);
}

/// The quick actions are the system's tools' work: the display that sleeps
/// locks the Mac, and the apps are asked to quit before a restart.
#[test]
fn runs_the_quick_actions() {
    let mut s = Session::new().unwrap();
    s.set("CBB_TEST_ACTION_DELAY_MS", "1000");
    tools(&s);
    let (a, mut w) = s.link();
    let mut act = |name: &str| {
        w.send(&json!({"op": "act", "seq": 5, "name": name}), b"");
        w.expect("acted")
    };
    let went = json!({"op": "acted", "seq": 5});
    assert_eq!(act("lock").h, went);
    assert_eq!(asked(&s, "pmset"), "pmset displaysleepnow\n");
    assert_eq!(act("sleep").h, went);
    assert_eq!(asked(&s, "pmset"), "pmset displaysleepnow\npmset sleepnow\n");

    let m = act("cancel-shutdown");
    assert_eq!((m.h["refused"].clone(), m.error()), (json!(true), "no reboot or shutdown is pending here"));
    // One that is stopped within its minute asks nobody.
    assert_eq!(act("shutdown").h, went);
    let m = act("reboot");
    assert!(m.h["refused"] == true && m.error().contains("is pending here already"), "{:?}", m.h);
    assert_eq!(act("cancel-shutdown").h, went);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(asked(&s, "osascript"), "");
    for (name, event) in [("reboot", "aevtrrst"), ("shutdown", "aevtrsdn")] {
        let before = asked(&s, "osascript");
        assert_eq!(act(name).h, went);
        assert_eq!(asked(&s, "osascript"), before, "{name} gives a minute");
        let said = until(name, || Some(asked(&s, "osascript")).filter(|a| *a != before));
        let want = format!("{before}osascript -e tell application \"loginwindow\" to \u{ab}event {event}\u{bb}\n");
        assert_eq!(said, want);
        // It is no longer pending, so nothing is there to stop.
        until("it is over", || (act("cancel-shutdown").h["refused"] == true).then_some(()));
    }

    let m = act("dance");
    assert!(m.h["refused"] == true && m.error().contains("has no action \"dance\""), "{:?}", m.h);
    std::fs::write(s.dir.join("tools/pmset.fails"), "no such display").unwrap();
    let m = act("lock");
    assert_eq!((m.error(), m.h["refused"].clone()), ("the session could not run lock", Value::Null));
    assert!(m.s("detail").contains("no such display"), "{:?}", m.h);
    // Nobody waits for an answer by the time that macOS refuses, so the log
    // says what its user can do.
    std::fs::write(s.dir.join("tools/osascript.fails"), "Not authorized to send Apple events to loginwindow. (-1743)")
        .unwrap();
    assert_eq!(act("reboot").h, went);
    a.says("System Settings, Privacy & Security, Automation");
}

/// An agent that is asked to stop ends, and leaves no secret behind.
#[test]
fn stops_when_asked() {
    let s = Session::new().unwrap();
    let (mut a, mut w) = s.link();
    w.send(&json!({"op": "write", "seq": 1, "kind": "secret", "ttl_ms": 600_000}), b"hunter2");
    until("the secret is there", || s.clipboard.text());
    a.terminate();
    a.end();
    assert_eq!(s.clipboard.text(), None);
    assert!(w.read().is_none());
}
