// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The terminal itself: it is taken for the app, listened to, and given back
//! as it was however the app ends.

use std::io::{self, IsTerminal, Stdout, Write, stdout};
use std::panic;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use std::time::Duration;

use cbb_desk::engine::service::ServiceEngine;
use cbb_desk::guard;
use cbb_screens::Screens;
use ratatui_core::layout::Rect;
use ratatui_core::terminal::{Terminal, TerminalOptions, Viewport};
use ratatui_crossterm::CrosstermBackend;
use ratatui_crossterm::crossterm::cursor::Show;
use ratatui_crossterm::crossterm::event::{self, DisableBracketedPaste, EnableBracketedPaste};
use ratatui_crossterm::crossterm::execute;
use ratatui_crossterm::crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, size,
};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use signal_hook::consts::{SIGHUP, SIGTERM};
use signal_hook::flag;

use crate::face::Face;
use crate::{End, Said, Session, Start, channel};

/// How long the keys may wait for the word that the app is over.
const LOOK: Duration = Duration::from_millis(200);

/// Whether there is a terminal that the app can draw on.
pub fn is_there() -> bool {
    io::stdin().is_terminal() && stdout().is_terminal() && std::env::var_os("TERM").is_none_or(|t| t != "dumb")
}

/// Runs the app in this terminal until the person leaves it.
pub fn run(start: &Start) -> io::Result<End> {
    let (says, heard) = channel();
    let engine = Rc::new(ServiceEngine::new(start.socket.clone()));
    let logic = Box::new(Screens::default());
    let copies = |text: &str| _ = stdout().write_all(text.as_bytes()).and_then(|()| stdout().flush());
    let mut session = Session::new(start, Face::of_surroundings(), engine, logic, (says.clone(), heard), copies);
    let taken = Taken::new()?;
    gives_back_on_a_panic();
    let broken = session.app.clone();
    guard::on_break(move |why| broken.failed(&guard::failure(why)), session.app.log.clone());
    let ears = Ears::new(says)?;
    let end = terminal().and_then(|mut terminal| session.serve(&mut terminal));
    drop((ears, taken));
    guard::rest();
    end
}

/// The cells of the whole terminal. A serial line says no size: it is taken for a terminal of 80 by 24.
fn terminal() -> io::Result<Terminal<CrosstermBackend<Stdout>>> {
    let known = size().is_ok_and(|(columns, rows)| columns > 0 && rows > 0);
    let viewport = if known { Viewport::Fullscreen } else { Viewport::Fixed(Rect::new(0, 0, 80, 24)) };
    // A console without an alternate screen still has the last lines. Not
    // Terminal::clear, which asks the terminal where the cursor is: a serial
    // line may not answer.
    execute!(stdout(), Clear(ClearType::All))?;
    Terminal::with_options(CrosstermBackend::new(stdout()), TerminalOptions { viewport })
}

/// The terminal while the app has it.
struct Taken;

impl Taken {
    fn new() -> io::Result<Taken> {
        enable_raw_mode()?;
        let taken = Taken;
        execute!(stdout(), EnterAlternateScreen, EnableBracketedPaste)?;
        Ok(taken)
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        give_back();
    }
}

fn give_back() {
    // A terminal that is gone takes nothing back.
    _ = execute!(stdout(), DisableBracketedPaste, LeaveAlternateScreen, Show);
    _ = disable_raw_mode();
}

/// A release ends at a panic, and says why on the terminal as it was before.
/// A debug build goes on: the page and the log say it, and nothing writes over the screen.
fn gives_back_on_a_panic() {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if cfg!(panic = "abort") {
            give_back();
            usual(info);
        }
    }));
}

/// Hears the keys on a thread of its own. Once it is dropped nobody reads the
/// terminal, so that what runs in it next gets what is typed.
struct Ears {
    over: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Ears {
    fn new(says: Sender<Said>) -> io::Result<Ears> {
        let (over, told) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        for signal in [SIGTERM, SIGHUP] {
            // Once the app is over the signal ends the program, as any other.
            flag::register_conditional_default(signal, over.clone())?;
            flag::register(signal, told.clone())?;
        }
        let ends = over.clone();
        let thread = std::thread::Builder::new().name("keys".into()).spawn(move || {
            while !ends.load(Relaxed) {
                if told.load(Relaxed) || is_gone() {
                    _ = says.send(Said::Ends(End::Left));
                    return;
                }
                // One read may bring several keys.
                while !ends.load(Relaxed) && matches!(event::poll(Duration::ZERO), Ok(true)) {
                    let Ok(event) = event::read() else { break };
                    if says.send(Said::Event(event)).is_err() {
                        return;
                    }
                }
            }
        })?;
        Ok(Ears { over, thread: Some(thread) })
    }
}

/// Waits a little for keys. True once the terminal is no more: reading on would
/// find its end again and again.
fn is_gone() -> bool {
    let stdin = io::stdin();
    let mut keys = [PollFd::new(&stdin, PollFlags::IN)];
    let wait = Timespec::try_from(LOOK).expect("a short time");
    let broken = PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL;
    match poll(&mut keys, Some(&wait)) {
        Ok(_) => keys[0].revents().intersects(broken),
        // A signal, such as a new size of the terminal.
        Err(e) => e != Errno::INTR,
    }
}

impl Drop for Ears {
    fn drop(&mut self) {
        self.over.store(true, Relaxed);
        if let Some(thread) = self.thread.take() {
            _ = thread.join();
        }
    }
}
