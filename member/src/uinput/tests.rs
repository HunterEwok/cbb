// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The keys helper, which runs as root: whom it presses keys for, and what it
//! takes from a caller.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use super::*;
use crate::agent::tests::{Scratch, alone};
use crate::control::{self, Header, Message};

/// A keyboard that remembers its keys, and breaks when told to.
#[derive(Clone, Default)]
struct Pressed(Arc<Mutex<(Vec<Key>, bool)>>);

impl Pressed {
    fn keys(&self) -> Vec<Key> {
        self.0.lock().unwrap().0.clone()
    }
}

impl Presser for Pressed {
    fn press(&mut self, keys: &[Key]) -> Result<()> {
        let mut p = self.0.lock().unwrap();
        if p.1 {
            return Err(Error::msg("the device is gone"));
        }
        p.0.extend(keys);
        Ok(())
    }
}

/// A helper on a socket in dir.
fn helper(dir: &Scratch, refuses: Refuses) -> (PathBuf, Pressed) {
    let (at, keys) = (dir.path().join("keys"), Pressed::default());
    let listener = UnixListener::bind(&at).unwrap();
    let h = Helper::new(Box::new(keys.clone()), refuses);
    std::thread::spawn(move || h.serve(&listener));
    (at, keys)
}

fn me() -> u32 {
    std::fs::metadata("/proc/self").unwrap().uid()
}

/// The reason of a refusal, or what failed.
fn why(r: Result<(), Fail>) -> std::result::Result<String, String> {
    match r {
        Ok(()) => panic!("the keys were pressed"),
        Err(Fail::Refused { reason, .. }) => Ok(reason),
        Err(Fail::Failed(e)) => Err(e.for_log()),
    }
}

/// The helper presses the keys of a paste and of Enter for the caller, whom
/// the kernel names, and only when nothing refuses them; a refusal says why.
#[test]
fn presses_what_is_granted() {
    let dir = Scratch::new();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    let refuses = move |uid: u32, request: &str, grant: &str| {
        seen.lock().unwrap().push((uid, request.to_string(), grant.to_string()));
        (grant != "g1").then(|| "no remote paste asked for these keys now".to_string())
    };
    let (at, keys) = helper(&dir, Box::new(refuses));
    ask(&at, "paste", "g1").unwrap();
    ask(&at, "enter", "g1").unwrap();
    let want = [(42, true), (110, true), (110, false), (42, false), (28, true), (28, false)];
    assert_eq!(keys.keys(), want, "Shift+Insert, then Enter");
    let refused = Ok("no remote paste asked for these keys now".to_string());
    assert_eq!(why(ask(&at, "paste", "g2")), refused);
    let none = why(ask(&at, "enter", "")).expect("a refusal");
    assert!(none.contains("only for a remote paste"), "no grant at all: {none}");
    let asked = asked.lock().unwrap().clone();
    let of = |request: &str, grant: &str| (me(), request.to_string(), grant.to_string());
    assert_eq!(asked[..3], [of("paste", "g1"), of("enter", "g1"), of("paste", "g2")]);

    // It knows no other keys, and says what breaks.
    for request in ["type", "PASTE", "", "paste g1 more"] {
        assert!(!why(ask(&at, request, "g1")).unwrap_or_else(|e| e).is_empty(), "{request:?}");
    }
    assert_eq!(keys.keys(), want, "nothing more was pressed");
    keys.0.lock().unwrap().1 = true;
    let e = why(ask(&at, "paste", "g1")).expect_err("no refusal");
    assert!(e.contains("the device is gone"), "{e}");
}

/// What the agent makes of the helper's answers.
#[test]
fn hears_the_answer() {
    let dir = Scratch::new();
    let answering = |name: &str, answer: &'static str| {
        let at = dir.path().join(name);
        let listener = UnixListener::bind(&at).unwrap();
        std::thread::spawn(move || {
            let (mut c, _) = listener.accept().unwrap();
            let mut line = Vec::new();
            while line.last() != Some(&b'\n') {
                let mut b = [0];
                c.read_exact(&mut b).unwrap();
                line.push(b[0]);
            }
            c.write_all(answer.as_bytes()).unwrap();
            line
        });
        at
    };
    ask(&answering("ok", "ok\n"), "paste", "g").unwrap();
    assert_eq!(
        why(ask(&answering("refused", "refused the session is locked\n"), "paste", "g")),
        Ok("the session is locked".into())
    );
    for (name, answer, want) in
        [("error", "error no keyboard\n", "no keyboard"), ("other", "maybe\n", "maybe"), ("none", "", "")]
    {
        let e = why(ask(&answering(name, answer), "enter", "g")).expect_err(name);
        assert!(e.contains(want) && !e.is_empty(), "{name}: {e}");
    }
    assert!(why(ask(&dir.path().join("nobody"), "paste", "g")).is_err(), "no helper");
}

/// A caller cannot fill the helper's memory or hold all its time: a request
/// is a short line, and only so many callers are served at once.
#[test]
fn the_helper_bounds_its_input() {
    let dir = Scratch::new();
    let pressed = Arc::new(AtomicUsize::new(0));
    let count = pressed.clone();
    let (at, _) = helper(
        &dir,
        Box::new(move |_, _, _| {
            count.fetch_add(1, Ordering::SeqCst);
            None
        }),
    );
    let dial = || {
        let c = UnixStream::connect(&at).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        c
    };
    let asked = |line: &str| {
        let mut c = dial();
        let (mut w, line) = (c.try_clone().unwrap(), line.to_string());
        std::thread::spawn(move || {
            let _ = w.write_all(line.as_bytes()); // the helper may have hung up
        });
        let mut b = Vec::new();
        let _ = c.read_to_end(&mut b);
        String::from_utf8(b).unwrap()
    };
    assert_eq!(asked("paste grant\n"), "ok\n");
    let from = Instant::now();
    assert!(!asked(&format!("paste {}\n", "g".repeat(1 << 20))).starts_with("ok"), "a long request went through");
    assert!(from.elapsed() < Duration::from_secs(2), "a long request held its connection");
    assert_eq!(pressed.load(Ordering::SeqCst), 1);

    let held: Vec<UnixStream> = (0..MAX_CONNS).map(|_| dial()).collect();
    // Once the helper has taken them all, one more is closed without a word.
    while !asked("paste grant\n").is_empty() {
        assert!(from.elapsed() < Duration::from_secs(20), "it serves more than {MAX_CONNS} at once");
    }
    drop(held);
    while asked("paste grant\n") != "ok\n" {
        assert!(from.elapsed() < Duration::from_secs(20), "a place did not come free");
    }
}

/// The helper asks the service whether it handed this paste to this user, and
/// presses nothing when the service says no or is not there.
#[test]
fn asks_the_service() {
    let dir = Scratch::new();
    let at = dir.path().join("control");
    let listener = UnixListener::bind(&at).unwrap();
    let service = std::thread::spawn(move || {
        ["", "no paste was handed under this grant"].map(|refusal| {
            let (mut c, _) = listener.accept().unwrap();
            let m = control::Reader::new(c.try_clone().unwrap()).read().unwrap().unwrap();
            let answer = Header { op: "reply".into(), error: refusal.into(), ..Default::default() };
            control::write(&mut c, &Message::new(answer, Vec::new())).unwrap();
            (m.header.op, m.header.name, m.header.value, m.header.keys)
        })
    });
    assert_eq!(ungranted(&at, 1000, "paste", "g1"), None);
    assert_eq!(ungranted(&at, 1000, "enter", "g2").unwrap(), "no paste was handed under this grant");
    let of = |name: &str, grant: &str| ("keys".into(), name.into(), "1000".into(), grant.into());
    assert_eq!(service.join().unwrap(), [of("paste", "g1"), of("enter", "g2")]);
    for (name, at) in [("gone", at), ("never there", dir.path().join("none"))] {
        let why = ungranted(&at, 1000, "paste", "g3").expect(name);
        assert!(why.contains("cannot reach the service"), "{name}: {why}");
    }
}

/// Makes the loginctl in dir say that this session is on the screen.
fn on_screen(dir: &Path, session: &str) {
    // As logind's tool, it says only what it is asked.
    let script = format!(
        "#!/bin/sh\ncase \"$1\" in\nshow-seat) echo c1 ;;\nshow-session) printf '{session}' | while IFS== read -r name is; do\n\
         case \" $* \" in *\" -p $name \"*) echo \"$name=$is\" ;; esac\ndone ;;\nesac\n"
    );
    // Written beside and moved there: a file open for writing cannot run.
    let new = dir.join("new");
    std::fs::write(&new, script).unwrap();
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::rename(&new, dir.join("loginctl")).unwrap();
}

/// The keys go only to the user of the graphical session on the computer's
/// own screen, and not while it is locked, as logind tells it.
#[test]
fn presses_only_for_the_user_on_the_screen() {
    let dir = Scratch::new();
    let name = "uinput::tests::presses_only_for_the_user_on_the_screen";
    if !alone(name, &[("PATH", dir.path().to_str().unwrap())]) {
        return;
    }
    let dir = PathBuf::from(std::env::var_os("PATH").unwrap());
    let logind = |session: &str| on_screen(&dir, session);
    assert!(not_on_screen(1000).is_some(), "without logind");
    for (name, session, want) in [
        ("a login screen", r"Class=greeter\nUser=1000\nType=wayland\nLockedHint=no\n", "the login screen is showing"),
        (
            "another user",
            r"Class=user\nUser=1001\nType=wayland\nLockedHint=no\n",
            "the keys go only to the user of the session on the screen",
        ),
        (
            "a text console",
            r"Class=user\nUser=1000\nType=tty\nLockedHint=no\n",
            "the session on the screen is not graphical",
        ),
        ("a locked session", r"Class=user\nUser=1000\nType=x11\nLockedHint=yes\n", "the session is locked"),
    ] {
        logind(session);
        assert_eq!(not_on_screen(1000).as_deref(), Some(want), "{name}");
    }
    for session in [r"", r"Class=user\nUser=1000\n"] {
        logind(session);
        assert!(not_on_screen(1000).is_some(), "logind says only {session:?}");
    }
    // Whether a session that does not tell takes pastes is its user's choice,
    // which the agent looks up before it asks.
    for hint in [r"LockedHint=no\n", ""] {
        logind(&format!(r"Class=user-early\nUser=1000\nType=wayland\n{hint}"));
        // Another test may run a screen locker meanwhile.
        loop {
            let locker = crate::lockcheck::locker(None);
            let got = not_on_screen(1000);
            if locker == crate::lockcheck::locker(None) {
                assert_eq!(got, locker.map(|n| format!("the screen is locked ({n} runs)")), "the user's own session");
                break;
            }
        }
    }
}

/// The log tells a refusal of the person at the screen from that of anybody
/// else, in words.
#[test]
fn the_log_says_who_was_refused() {
    let dir = Scratch::new();
    let path = dir.path().to_str().unwrap();
    if !alone("uinput::tests::the_log_says_who_was_refused", &[("PATH", path)]) {
        return;
    }
    let bin = PathBuf::from(std::env::var_os("PATH").unwrap());
    let log = bin.join("log");
    crate::logfile::set(&log).unwrap();
    let (at, keys) = helper(&dir, Box::new(|uid, _, _| not_on_screen(uid)));
    why(ask(&at, "paste", "g1")).unwrap();
    for user in [me(), me() + 1] {
        on_screen(&bin, &format!(r"Class=user\nUser={user}\nType=x11\nLockedHint=yes\n"));
        why(ask(&at, "enter", "g1")).unwrap();
    }
    let log = std::fs::read_to_string(&log).unwrap();
    let said: Vec<&str> = log.lines().filter_map(|l| l.split_once("cbb: refused ")).map(|(_, l)| l).collect();
    println!("{said:#?}"); // a panic's words go to the log, as standard error does
    assert_eq!(
        said,
        [
            "Shift+Insert to a user, while no session is on the screen: no session is active on this computer's screen",
            "Enter to the user of the session on the screen: the session is locked",
            "Enter to another user than that of the session on the screen: the keys go only to the user of the session on the screen",
        ]
    );
    assert_eq!(keys.keys(), []);
}

/// Whether the kernel's keyboard can be made: /dev/uinput, and the event
/// devices as root. CI runs these tests with CBB_TEST_UINPUT=1, which makes a
/// missing device a failure.
fn uinput() -> bool {
    match std::fs::OpenOptions::new().write(true).open("/dev/uinput") {
        Ok(_) => true,
        Err(e) => {
            assert_ne!(std::env::var("CBB_TEST_UINPUT").as_deref(), Ok("1"), "/dev/uinput: {e}");
            eprintln!("skipped: /dev/uinput: {e}");
            false
        }
    }
}

/// The helper as the system starts it: agents of the service's group reach it,
/// and it presses nothing unless both the service and the screen allow it.
#[test]
fn kernel_keys_need_the_service_and_the_screen() {
    let dir = Scratch::new();
    let keys = dir.path().join("keys");
    let path = format!("{}:/usr/bin:/bin", dir.path().display());
    let name = "uinput::tests::kernel_keys_need_the_service_and_the_screen";
    // Only a build for tests takes another socket than the system's.
    if !uinput()
        || !crate::testbuild::HOOKS
        || !alone(name, &[("PATH", &path), ("CBB_TEST_KEYS_SOCKET", keys.to_str().unwrap())])
    {
        return;
    }
    let keys = socket();
    let dir = keys.parent().unwrap();
    let control = dir.join("control");
    let listener = UnixListener::bind(&control).unwrap();
    std::os::unix::fs::chown(&control, None, Some(4711)).unwrap();
    let refusal = Arc::new(Mutex::new("no paste was handed"));
    let says = refusal.clone();
    std::thread::spawn(move || {
        for c in listener.incoming() {
            let mut c = c.unwrap();
            control::Reader::new(c.try_clone().unwrap()).read().unwrap().unwrap();
            let answer = Header { op: "reply".into(), error: says.lock().unwrap().to_string(), ..Default::default() };
            control::write(&mut c, &Message::new(answer, Vec::new())).unwrap();
        }
    });
    on_screen(dir, r"Class=user\nUser=0\nType=wayland\nLockedHint=no\n");
    std::thread::spawn(move || run(&control));
    let until = Instant::now() + Duration::from_secs(20);
    let of = loop {
        // The rights are the last thing that it sets.
        match std::fs::metadata(&keys) {
            Ok(m) if m.permissions().mode() & 0o777 == 0o660 => break m,
            _ => assert!(Instant::now() < until, "no helper listens"),
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!((of.uid(), of.gid()), (0, 4711));
    assert_eq!(why(ask(&keys, "paste", "g")), Ok("no paste was handed".into()));
    *refusal.lock().unwrap() = "";
    ask(&keys, "paste", "g").unwrap();
    on_screen(dir, r"Class=greeter\nUser=0\nType=wayland\nLockedHint=no\n");
    assert_eq!(why(ask(&keys, "enter", "g")), Ok("the login screen is showing".into()));
}

/// The keys come out of the kernel's keyboard.
#[test]
fn kernel_keys_come_out() {
    if !uinput() {
        return;
    }
    let name = format!("CBB test {}", std::process::id());
    let mut k = Keyboard::open(Path::new("/dev/uinput"), &name).unwrap();
    let event = std::fs::read_dir("/sys/class/input")
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| std::fs::read_to_string(p.join("device/name")).is_ok_and(|n| n.trim() == name))
        .expect("the keyboard has no event device");
    let mut f = File::open(Path::new("/dev/input").join(event.file_name().unwrap())).unwrap();
    let want = [PASTE, RETURN].concat();
    k.press(&want).unwrap();
    let (to, got) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // struct input_event: the time, two words of 16 bits, one of 32.
        let mut b = [0; size_of::<libc::input_event>()];
        while f.read_exact(&mut b).is_ok() {
            let at = b.len() - 8;
            let word = |i: usize| u16::from_ne_bytes([b[at + i], b[at + i + 1]]);
            if word(0) == 1 && to.send((word(2), b[at + 4] == 1)).is_err() {
                return;
            }
        }
    });
    let got: Vec<Key> = (0..want.len()).map(|_| got.recv_timeout(Duration::from_secs(5)).unwrap()).collect();
    assert_eq!(got, want);
}
