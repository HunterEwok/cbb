// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The watch of a clipboard that counts its changes, over one that does what
//! the tests say.

use std::cell::Cell;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::agent::Log;
use crate::agent::connector::{Board, Item, Takes};
use crate::agent::media::Image;
use crate::agent::put_in::paste_through;
use crate::agent::stop::Stop;
use crate::agent::watch::{Held, Pasteboard, Watch};
use crate::error::{Error, Result};
use crate::fail::{Fail, refuse};

#[derive(Default)]
struct State {
    count: i64,
    item: Option<Item>,
    /// How many readings fail from now on, as while another program has the
    /// clipboard open.
    busy: u32,
    reads: u32,
    /// The copy is one that cannot be read.
    broken: bool,
    /// The clipboard takes no write.
    refuses: bool,
    closed: bool,
}

/// A clipboard of a system where a program empties it first and puts its copy
/// there a moment later, without another count, if SLOW is set.
#[derive(Default)]
struct Fake<const SLOW: bool>(Mutex<State>);

impl<const SLOW: bool> Fake<SLOW> {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap()
    }

    /// Another program changes the clipboard.
    fn changes(&self, item: Option<Item>) {
        let mut s = self.lock();
        s.count += 1;
        s.item = item;
        s.broken = false;
    }
}

impl<const SLOW: bool> Pasteboard for Fake<SLOW> {
    const FILLS_IN: Option<Duration> = if SLOW { Some(Duration::from_millis(1)) } else { None };

    fn count(&self) -> i64 {
        self.lock().count
    }

    fn read(&self) -> Result<Held> {
        let mut s = self.lock();
        s.reads += 1;
        if s.busy > 0 {
            s.busy -= 1;
            return Err(Error::msg("another program has it open"));
        }
        let item = if s.broken { Err(Error::msg("an image of no kind")) } else { Ok(s.item.clone()) };
        Ok(Held { count: s.count, item })
    }

    fn write(&self, it: &Item) -> Result<i64> {
        let mut s = self.lock();
        if s.refuses {
            return Err(Error::msg("no memory for it"));
        }
        // Windows counts each format of one write.
        s.count += 3;
        s.item = Some(it.clone());
        s.broken = false;
        Ok(s.count)
    }

    fn clear(&self) -> Result<i64> {
        let mut s = self.lock();
        s.count += 1;
        s.item = None;
        Ok(s.count)
    }

    fn close(&self) {
        self.lock().closed = true;
    }
}

type Lines = Arc<Mutex<Vec<String>>>;

fn watch<const SLOW: bool>(first: Option<Item>) -> (Arc<Watch<Fake<SLOW>>>, Lines) {
    let lines = Lines::default();
    let to = lines.clone();
    let log: Log = Arc::new(move |l: &str| to.lock().unwrap().push(l.to_string()));
    let board = Fake::default();
    if first.is_some() {
        board.changes(first);
    }
    (Arc::new(Watch::new(board, &log)), lines)
}

fn copy(text: &str) -> Option<Item> {
    Some(Item::text(text.as_bytes(), false))
}

/// What the watch reports within a few looks at the clipboard.
fn told<const SLOW: bool>(w: &Arc<Watch<Fake<SLOW>>>) -> Option<Item> {
    within(w, Duration::from_millis(1800), |_| {})
}

/// What it reports within time, while other does something meanwhile.
fn within<const SLOW: bool>(
    w: &Arc<Watch<Fake<SLOW>>>,
    time: Duration,
    other: impl FnOnce(&Fake<SLOW>),
) -> Option<Item> {
    let stop = Stop::new();
    let (at, theirs) = (stop.clone(), w.clone());
    let waits = std::thread::spawn(move || theirs.next(&at).unwrap());
    other(&w.board);
    let end = std::time::Instant::now() + time;
    while !waits.is_finished() && std::time::Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    stop.stop();
    waits.join().unwrap()
}

#[test]
fn tells_what_others_copy_and_not_its_own_writes() {
    let (w, lines) = watch::<false>(copy("there before"));
    assert_eq!(w.takes(), Takes { images: true, files: true, html: true });
    assert!(w.target().is_none());
    assert_eq!(told(&w), None, "what was there before is no change");
    assert_eq!(w.current().unwrap(), copy("there before"));
    w.write(&Item::text(b"from the group", false)).unwrap();
    w.settled().unwrap();
    assert_eq!(told(&w), None, "its own write");
    // The same text, but another program's copy.
    w.board.changes(copy("from the group"));
    assert_eq!(told(&w), copy("from the group"));
    assert_eq!(told(&w), None, "it is told once");
    // A copy made just after a write is no write.
    w.write(&Item::text(b"two", false)).unwrap();
    w.board.changes(copy("copied at once"));
    assert_eq!(told(&w), copy("copied at once"));
    // What was asked for is known.
    w.board.changes(copy("asked for"));
    assert_eq!(w.current().unwrap(), copy("asked for"));
    assert_eq!(told(&w), None);
    // An emptied clipboard is no copy.
    w.board.changes(None);
    assert_eq!(told(&w), None);
    assert_eq!(w.current().unwrap(), None);
    w.close();
    assert!(w.board.lock().closed);
    assert_eq!(*lines.lock().unwrap(), [] as [String; 0]);
}

#[test]
fn clears_only_what_it_wrote() {
    let (w, _) = watch::<false>(copy("there before"));
    assert!(!w.holds(b"there before"), "it wrote nothing yet");
    w.clear_if_unchanged().unwrap();
    assert_eq!(w.current().unwrap(), copy("there before"));
    w.write(&Item::text(b"secret", true)).unwrap();
    assert!(w.holds(b"secret"));
    assert_eq!(w.current().unwrap(), Some(Item::text(b"secret", true)));
    assert!(w.holds(b"secret"), "looking changes nothing");
    w.clear_if_unchanged().unwrap();
    assert!(!w.holds(b"secret"));
    assert_eq!(w.current().unwrap(), None);
    assert_eq!(told(&w), None, "its own clearing");
    w.write(&Item::text(b"secret", true)).unwrap();
    w.board.changes(copy("the user's own"));
    assert!(!w.holds(b"secret"));
    w.clear_if_unchanged().unwrap();
    assert_eq!(told(&w), copy("the user's own"), "a copy nobody has seen yet stays, and is told");
    // A write that failed changed nothing: the secret before it is still the
    // agent's to give up.
    w.write(&Item::text(b"secret", true)).unwrap();
    w.board.lock().refuses = true;
    w.write(&Item::text(b"another", false)).unwrap_err();
    w.clear_if_unchanged().unwrap();
    assert_eq!(w.current().unwrap(), None, "the secret stayed");
}

#[test]
fn reads_again_what_was_busy() {
    let (w, lines) = watch::<false>(None);
    w.board.lock().busy = 2;
    w.board.changes(copy("one"));
    assert_eq!(within(&w, Duration::from_secs(10), |_| {}), copy("one"));
    assert_eq!(lines.lock().unwrap().len(), 1, "it says so once: {lines:?}");
    assert!(lines.lock().unwrap()[0].contains("another program has it open"), "{lines:?}");
    w.board.lock().busy = 1;
    w.current().unwrap_err();
    w.board.lock().busy = 1;
    w.board.changes(copy("two"));
    assert_eq!(within(&w, Duration::from_secs(10), |_| {}), copy("two"));
    assert_eq!(lines.lock().unwrap().len(), 2, "another change says so again: {lines:?}");
}

#[test]
fn leaves_a_copy_that_cannot_be_read() {
    let (w, lines) = watch::<false>(None);
    w.board.changes(copy("x"));
    w.board.lock().broken = true;
    assert_eq!(told(&w), None);
    assert_eq!(w.board.lock().reads, 1, "it is not read again and again");
    assert_eq!(lines.lock().unwrap().len(), 1, "{lines:?}");
    assert!(lines.lock().unwrap()[0].contains("an image of no kind"), "{lines:?}");
    assert!(w.current().is_err());
    w.board.changes(copy("the next one"));
    assert_eq!(told(&w), copy("the next one"));
}

/// On a Mac the counter moves when a program empties the clipboard, and its
/// copy comes after that.
#[test]
fn waits_for_a_copy_that_comes_later() {
    let (w, _) = watch::<true>(None);
    w.board.changes(None);
    let fills = |b: &Fake<true>| {
        std::thread::sleep(Duration::from_millis(1200));
        b.lock().item = copy("slow");
    };
    assert_eq!(within(&w, Duration::from_secs(10), fills), copy("slow"));
    assert_eq!(told(&w), None, "it is told once");
    // What the agent cleared itself is no copy to wait for.
    w.write(&Item::text(b"secret", true)).unwrap();
    w.clear_if_unchanged().unwrap();
    let reads = w.board.lock().reads;
    assert_eq!(told(&w), None);
    assert_eq!(w.board.lock().reads, reads);
    // One that stays empty is not read for ever.
    w.board.changes(None);
    assert_eq!(within(&w, Duration::from_secs(12), |_| {}), None);
    let reads = w.board.lock().reads;
    assert_eq!(told(&w), None);
    assert_eq!(w.board.lock().reads, reads);
}

/// A remote paste goes through the clipboard, which holds whole what it held
/// after it, whatever that was; none of it is a copy to tell of.
#[test]
fn a_paste_gives_the_clipboard_back() {
    let image = Image { kind: "image/png".into(), data: Arc::new(b"a picture".to_vec()) };
    let held = [
        None,
        copy("a text"),
        Some(Item::text(b"marked", true)),
        Some(Item { text: b"alt".to_vec(), image: Some(image), ..Default::default() }),
        Some(Item { files: vec!["/a b".into(), "/c".into()], ..Default::default() }),
        Some(Item { text: b"x".to_vec(), html: b"<b>x</b>".to_vec(), ..Default::default() }),
    ];
    std::thread::scope(|s| {
        for held in &held {
            for (secret, presses) in [(false, true), (true, true), (false, false), (true, false)] {
                s.spawn(move || pastes_over(held, secret, presses));
            }
        }
    });
}

fn pastes_over(held: &Option<Item>, secret: bool, presses: bool) {
    let (w, lines) = watch::<false>(held.clone());
    let press = || {
        assert_eq!(w.board.lock().item, Some(Item::text(b"pasted", secret)), "it is there before the keys");
        if presses { Ok(()) } else { refuse("locked") }
    };
    let got = paste_through(&*w, b"pasted", secret, &press, &|| None, &w.log);
    assert_eq!(got.is_ok(), presses);
    assert_eq!(w.board.lock().item, *held);
    assert_eq!(*lines.lock().unwrap(), [] as [String; 0]);
    assert_eq!(told(&w), None);
}

#[test]
fn a_paste_keeps_what_was_copied_meanwhile() {
    let (w, _) = watch::<false>(copy("before"));
    let press = || {
        w.board.changes(copy("copied meanwhile"));
        Ok(())
    };
    paste_through(&*w, b"pasted", true, &press, &|| None, &w.log).unwrap();
    assert_eq!(told(&w), copy("copied meanwhile"));
}

/// Where the field with the focus tells whether it took the paste, the
/// clipboard has the text until it did, or until it is clear that it does not,
/// which the log says.
#[test]
fn a_paste_waits_for_a_field_that_is_slow() {
    for takes in [true, false] {
        let (w, lines) = watch::<false>(copy("before"));
        let asked = Cell::new(0);
        let took = || {
            assert_eq!(w.board.lock().item, copy("pasted"), "the text is there while the field has yet to take it");
            asked.set(asked.get() + 1);
            Some(takes && asked.get() > 5)
        };
        paste_through(&*w, b"pasted", false, &|| Ok(()), &took, &w.log).unwrap();
        assert_eq!(w.board.lock().item, copy("before"));
        let said = lines.lock().unwrap().join("\n");
        assert_eq!(said, if takes { "" } else { "cbb: nothing took a pasted text within 1.2s" });
    }
}

/// Where what was there cannot come back, the paste still went in and the
/// log says why; a secret does not stay.
#[test]
fn a_paste_says_when_nothing_comes_back() {
    for secret in [false, true] {
        for unreadable in [false, true] {
            let (w, lines) = watch::<false>(copy("before"));
            w.board.lock().broken = unreadable;
            let press = || {
                w.board.lock().refuses = !unreadable;
                Ok(())
            };
            paste_through(&*w, b"pasted", secret, &press, &|| None, &w.log).unwrap();
            let want = (!secret).then(|| Item::text(b"pasted", false));
            // A write that failed may have left nothing of what was there.
            assert_eq!(w.board.lock().item, want, "secret: {secret}, unreadable: {unreadable}");
            assert_eq!(lines.lock().unwrap().len(), 1, "{lines:?}");
        }
    }
    // Nothing is pressed when the clipboard does not take the text.
    let (w, _) = watch::<false>(copy("before"));
    w.board.lock().refuses = true;
    let press = || panic!("the keys were pressed");
    assert!(matches!(paste_through(&*w, b"pasted", false, &press, &|| None, &w.log), Err(Fail::Failed(_))));
    assert_eq!(w.board.lock().item, copy("before"));
}
