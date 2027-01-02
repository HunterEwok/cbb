// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! `cbb ui` in a real terminal over a real service: a group is made with the
//! keys alone, and the terminal is given back however the app ends. What each
//! screen shows is tested in console/tests.

#![cfg(all(unix, feature = "ui"))]

mod common;

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use common::*;

const WIDTH: usize = 80;
const HEIGHT: usize = 24;
const ENTER: &str = "\r";
const DOWN: &str = "\x1b[B";
const UP: &str = "\x1b[A";

/// A terminal as far as the app needs one: it puts text at places.
struct Cells {
    rows: Vec<Vec<char>>,
    at: (usize, usize),
    /// A control sequence that is not over yet.
    begun: Option<String>,
    /// The app has the alternate screen.
    taken: bool,
}

impl Cells {
    fn new() -> Cells {
        Cells { rows: vec![vec![' '; WIDTH]; HEIGHT], at: (0, 0), begun: None, taken: false }
    }

    fn take(&mut self, c: char) {
        let Some(begun) = &mut self.begun else {
            match c {
                '\x1b' => self.begun = Some(String::new()),
                '\r' => self.at.1 = 0,
                '\n' => self.at.0 += 1,
                c => {
                    let (row, column) = self.at;
                    if let Some(cell) = self.rows.get_mut(row).and_then(|r| r.get_mut(column)) {
                        *cell = c;
                    }
                    self.at.1 += 1;
                }
            }
            return;
        };
        begun.push(c);
        if begun.len() > 1 && c.is_ascii_alphabetic() {
            let sequence = self.begun.take().unwrap();
            match (c, sequence.as_str()) {
                ('H', s) => {
                    let mut to = s[1..s.len() - 1].split(';').map(|n| n.parse::<usize>().unwrap_or(1) - 1);
                    self.at = (to.next().unwrap_or(0), to.next().unwrap_or(0));
                }
                ('J', _) => self.rows.iter_mut().for_each(|r| r.fill(' ')),
                (_, "[?1049h") => self.taken = true,
                (_, "[?1049l") => self.taken = false,
                _ => {}
            }
        }
    }

    fn text(&self) -> String {
        self.rows.iter().map(|r| r.iter().collect::<String>().trim_end().to_owned()).collect::<Vec<_>>().join("\n")
    }
}

/// `cbb ui` in a terminal of the test's own.
struct Ui {
    child: Child,
    /// The side where the person is.
    person: Option<File>,
    /// The side of the program, to read its settings.
    line: File,
    before: String,
    cells: Arc<Mutex<Cells>>,
    /// What fills the cells, until it is told to stop.
    reader: Option<JoinHandle<()>>,
    stops: Arc<AtomicBool>,
}

/// The settings of a terminal, to compare.
fn settings(line: &File) -> String {
    // SAFETY: the descriptor is open, and tcgetattr fills what it is given.
    unsafe {
        let mut now: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(line.as_raw_fd(), &mut now), 0);
        format!("{:?} {:?} {:?} {:?}", now.c_iflag, now.c_oflag, now.c_cflag, now.c_lflag)
    }
}

fn ui(svc: &Svc) -> Ui {
    opened(svc, "xterm-256color")
}

/// The same in a terminal that says so of itself.
fn opened(svc: &Svc, term: &str) -> Ui {
    let (mut person, mut line) = (0, 0);
    let mut size = libc::winsize { ws_row: HEIGHT as u16, ws_col: WIDTH as u16, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: openpty writes the two descriptors that it opens; the name and the settings may be null.
    let (person, line) = unsafe {
        let none = std::ptr::null_mut();
        assert_eq!(libc::openpty(&mut person, &mut line, none, std::ptr::null_mut(), &raw mut size), 0);
        // No program of another test holds the terminal open.
        libc::fcntl(person, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(line, libc::F_SETFD, libc::FD_CLOEXEC);
        (File::from_raw_fd(person), File::from_raw_fd(line))
    };
    let before = settings(&line);
    let child = command(svc.dir.as_path(), &svc.socket(false))
        .env("TERM", term)
        .stdin(Stdio::from(line.try_clone().unwrap()))
        .stdout(Stdio::from(line.try_clone().unwrap()))
        .spawn()
        .expect("cbb ui starts");
    let cells = Arc::new(Mutex::new(Cells::new()));
    let stops = Arc::new(AtomicBool::new(false));
    let (mut reads, fills, stop) = (person.try_clone().unwrap(), cells.clone(), stops.clone());
    let reader = std::thread::spawn(move || {
        let (mut rest, mut some) = (Vec::new(), [0; 4096]);
        while !stop.load(Ordering::SeqCst) {
            let mut there = libc::pollfd { fd: reads.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            // SAFETY: one descriptor, which is open.
            if unsafe { libc::poll(&raw mut there, 1, 20) } == 0 {
                continue;
            }
            let Ok(n @ 1..) = reads.read(&mut some) else { return };
            rest.extend_from_slice(&some[..n]);
            let whole = match std::str::from_utf8(&rest) {
                Ok(_) => rest.len(),
                Err(e) => e.valid_up_to(),
            };
            let text = String::from_utf8(rest.drain(..whole).collect()).unwrap();
            let mut cells = fills.lock().unwrap();
            text.chars().for_each(|c| cells.take(c));
        }
    });
    Ui { child, person: Some(person), line, before, cells, reader: Some(reader), stops }
}

fn command(home: &Path, socket: &Path) -> Command {
    let mut cmd = Command::new(cbb());
    cmd.arg("-socket").arg(socket).arg("ui");
    for unset in ["CBB_DEBUG", "CBB_ROOTLESS", "CBB_STATE", "CBB_SOCKET", "SUDO_UID", "SUDO_GID", "SUDO_USER"] {
        cmd.env_remove(unset);
    }
    for folder in ["XDG_CONFIG_HOME", "XDG_STATE_HOME"] {
        cmd.env(folder, home.join(folder));
    }
    cmd.env("HOME", home).env("CBB_LANG", "en").env("TERM", "xterm-256color").env("LC_ALL", "C.UTF-8");
    cmd
}

impl Ui {
    fn until(&mut self, so: impl Fn(&Cells) -> bool, what: &str) {
        let end = Instant::now() + Duration::from_secs(30);
        while !so(&self.cells.lock().unwrap()) {
            let over = self.child.try_wait().unwrap();
            let screen = self.cells.lock().unwrap().text();
            assert!(over.is_none() && Instant::now() < end, "{what} did not come ({over:?}):\n{screen}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn says(&mut self, text: &str) {
        self.until(|cells| cells.text().contains(text), text);
    }

    fn types(&mut self, keys: &str) {
        self.person.as_mut().unwrap().write_all(keys.as_bytes()).unwrap();
    }

    /// The person's side of the terminal is no more.
    fn hangs_up(&mut self) {
        self.stops.store(true, Ordering::SeqCst);
        self.reader.take().unwrap().join().unwrap();
        self.person = None;
    }

    fn ends(&mut self) -> ExitStatus {
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                return status;
            }
            assert!(Instant::now() < end, "cbb ui does not end");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The terminal is as it was before the app.
    fn given_back(&self) {
        assert_eq!(settings(&self.line), self.before);
        let end = Instant::now() + Duration::from_secs(5);
        while self.cells.lock().unwrap().taken {
            assert!(Instant::now() < end, "the app keeps the alternate screen");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        _ = self.child.kill();
        _ = self.child.wait();
        self.stops.store(true, Ordering::SeqCst);
    }
}

#[test]
fn a_group_is_made_with_the_keys() {
    let svc = Svc::start("Desk", &["-no-mdns", "-no-listen"], &[]);
    let mut ui = ui(&svc);
    ui.says("[ Create a group ]");
    assert_ne!(settings(&ui.line), ui.before, "the keys come one by one");
    ui.types(ENTER);
    // A computer with no hardware for keys asks first.
    let asks = |cells: &Cells| cells.text().contains("keys in a file?") || cells.text().contains("recovery key");
    ui.until(asks, "the key, or the question of a computer without hardware for keys");
    if ui.cells.lock().unwrap().text().contains("keys in a file?") {
        ui.types(ENTER);
    }
    ui.says("[ I kept it ]");
    // The last button of the page, and the first of the question.
    ui.types(&format!("{UP}{ENTER}"));
    ui.says("Did you keep the sheet?");
    ui.types(ENTER);
    ui.says("1 of 1 online");
    ui.says("* Desk");
    ui.types("q");
    assert!(ui.ends().success());
    ui.given_back();
    // What it keeps is under the person's own folders.
    assert!(svc.dir.join("XDG_CONFIG_HOME/cbb/ui.json").exists() || svc.dir.join("XDG_STATE_HOME/cbb").exists());
}

#[test]
fn a_signal_and_a_closed_terminal_end_it() {
    let svc = Svc::start("Desk", &["-no-mdns", "-no-listen"], &[]);
    let mut told = ui(&svc);
    told.says("[ Create a group ]");
    told.types(DOWN);
    // SAFETY: kill only takes numbers, and the child is still ours.
    unsafe { libc::kill(told.child.id() as i32, libc::SIGTERM) };
    let status = told.ends();
    assert_eq!((status.code(), status.signal()), (Some(0), None));
    told.given_back();

    // The connection over SSH is gone: nobody types, and it does not go on alone.
    let mut gone = ui(&svc);
    gone.says("[ Create a group ]");
    gone.hangs_up();
    gone.ends();
}

#[test]
fn it_says_why_it_does_not_open() {
    let svc = Svc::start("Desk", &["-no-mdns", "-no-listen"], &[]);
    let out = command(&svc.dir, &svc.socket(false)).stdin(Stdio::null()).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("cbb ui needs a terminal"));
    let out = command(&svc.dir, &svc.socket(false)).arg("more").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("usage: cbb ui"));
    // A terminal that puts text only at the end, as an editor's, is none to draw on.
    let mut dumb = opened(&svc, "dumb");
    assert_eq!(dumb.ends().code(), Some(1));
    dumb.given_back();
    assert!(!dumb.cells.lock().unwrap().text().contains("Create a group"));
}
