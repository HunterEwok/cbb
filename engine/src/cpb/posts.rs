// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What this device gives to the mailboxes of the others, and what came out of
//! its own (docs/bus-exchange.md, "Over a server"). All of it goes side by side
//! over the one connection to a server. Only so much is under way there that no
//! request of this device waits long behind another; the rest waits here.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cbb_core::bus::mail::{Came, Posted};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::{Owner, Putter};
use cbb_core::mailbox::code::Code;
use cbb_core::mailbox::unit::UNIT;

use super::lock;
use super::running::Waker;
use crate::Log;
use crate::mailbox::Clients;

/// What waited longer behind something else goes nowhere: the core counts on an
/// answer within half a minute.
const LATE: Duration = Duration::from_secs(20);
/// The most posts under way to a server, and the most of them that are long: a
/// text finds room beside a file.
const POSTS: usize = 8;
const LONG_POSTS: usize = 4;
/// A post with more is long.
const LONG: usize = 16 * UNIT;

/// Units for the mailbox of another device.
struct Post {
    group: u64,
    token: u64,
    to: Putter,
    life: u64,
    units: Vec<u8>,
    since: Instant,
}

impl Post {
    fn is_long(&self) -> bool {
        self.units.len() > LONG
    }
}

/// What a server is asked now, and what waits for that.
struct Line {
    at: Address,
    waiting: VecDeque<Post>,
    short: usize,
    long: usize,
    /// The owners whose units are being erased, and up to which number the next
    /// ones are.
    erases: Vec<(Owner, Option<u64>)>,
}

impl Line {
    fn new(at: Address) -> Line {
        Line { at, waiting: VecDeque::new(), short: 0, long: 0, erases: Vec::new() }
    }

    fn is_over(&self) -> bool {
        self.waiting.is_empty() && self.short + self.long == 0 && self.erases.is_empty()
    }

    /// The next post that has room.
    fn next(&mut self) -> Option<Post> {
        let room = self.short + self.long < POSTS;
        let i = self.waiting.iter().position(|p| room && !(p.is_long() && self.long >= LONG_POSTS))?;
        let p = self.waiting.remove(i)?;
        *(if p.is_long() { &mut self.long } else { &mut self.short }) += 1;
        Some(p)
    }
}

#[derive(Default)]
struct Inside {
    /// Which group runs: the core of another one knows no token of this one.
    group: u64,
    /// What the core did not take yet, and who has it look.
    came: VecDeque<Came>,
    waker: Option<Waker>,
    lines: Vec<Line>,
}

impl Inside {
    fn line(&mut self, at: &Address) -> &mut Line {
        let i = self.lines.iter().position(|l| l.at == *at).unwrap_or_else(|| {
            self.lines.push(Line::new(at.clone()));
            self.lines.len() - 1
        });
        &mut self.lines[i]
    }
}

/// The ways to the servers.
#[derive(Clone)]
pub(super) struct Posts {
    inside: Arc<Mutex<Inside>>,
    clients: Clients,
    log: Log,
}

impl Posts {
    pub fn new(clients: Clients, log: Log) -> Posts {
        Posts { inside: Arc::default(), clients, log }
    }

    /// A group runs from now on; `waker` has it look. Nobody waits for what the one
    /// before it posted.
    pub fn begin(&self, waker: Waker) {
        let mut i = lock(&self.inside);
        i.group = i.group.wrapping_add(1);
        i.came.clear();
        i.waker = Some(waker);
        i.lines.iter_mut().for_each(|l| l.waiting.clear());
    }

    /// The group ended, or the device left the network: what is on its way
    /// ends.
    pub fn cut(&self) {
        let waiting: Vec<Post> = lock(&self.inside).lines.iter_mut().flat_map(|l| l.waiting.drain(..)).collect();
        waiting.iter().for_each(|p| self.posted(p.group, p.token, Posted::Failed));
        self.clients.cut();
    }

    /// Tells the core.
    pub fn tell(&self, came: Came) {
        let waker = {
            let mut i = lock(&self.inside);
            i.came.push_back(came);
            i.waker.clone()
        };
        waker.iter().for_each(|w| w());
    }

    fn posted(&self, group: u64, token: u64, how: Posted) {
        if lock(&self.inside).group == group {
            self.tell(Came::Posted(token, how));
        }
    }

    pub fn next(&self) -> Option<Came> {
        lock(&self.inside).came.pop_front()
    }

    pub fn post(&self, at: &Address, token: u64, to: Putter, life: u64, units: Vec<u8>) {
        {
            let mut i = lock(&self.inside);
            let post = Post { group: i.group, token, to, life, units, since: Instant::now() };
            i.line(at).waiting.push_back(post);
        }
        self.goes_on(at);
    }

    /// Sends what waits and has room, each once.
    fn goes_on(&self, at: &Address) {
        loop {
            let next = {
                let mut i = lock(&self.inside);
                let next = i.line(at).next();
                i.lines.retain(|l| !l.is_over());
                next
            };
            let Some(p) = next else { return };
            let (me, at, long) = (self.clone(), at.clone(), p.is_long());
            let (group, token, life) = (p.group, p.token, p.life);
            let late = p.since.elapsed() > LATE;
            let client = self.clients.to(&at);
            let done = move |r| {
                let how = posted(r, life, |f| me.say(&at, f));
                {
                    let mut i = lock(&me.inside);
                    let l = i.line(&at);
                    let n = if long { &mut l.long } else { &mut l.short };
                    *n = n.saturating_sub(1);
                }
                me.posted(group, token, how);
                me.goes_on(&at);
            };
            if late {
                done(Err(Failure::cut("too much waits for the server")));
            } else {
                client.puts(&p.to, p.life, p.units, done);
            }
        }
    }

    /// Erases what this device has. One request at a time: the last number says it
    /// all.
    pub fn erase(&self, at: &Address, owner: Owner, upto: u64) {
        {
            let mut i = lock(&self.inside);
            let l = i.line(at);
            if let Some((_, next)) = l.erases.iter_mut().find(|(of, _)| of.name() == owner.name()) {
                *next = Some(next.map_or(upto, |n| n.max(upto)));
                return;
            }
            l.erases.push((owner.clone(), None));
        }
        self.erases(at, owner, upto);
    }

    fn erases(&self, at: &Address, owner: Owner, upto: u64) {
        let (me, there, of) = (self.clone(), at.clone(), owner.clone());
        self.clients.to(at).erases(&owner, upto, move |r| {
            let next = {
                let mut i = lock(&me.inside);
                let l = i.line(&there);
                let mine = l.erases.iter_mut().find(|(now, _)| now.name() == of.name());
                let next = mine.and_then(|(_, next)| next.take()).filter(|_| r.is_ok());
                if next.is_none() {
                    l.erases.retain(|(now, _)| now.name() != of.name());
                }
                i.lines.retain(|l| !l.is_over());
                next
            };
            if let Some(next) = next {
                me.erases(&there, of, next);
            }
            // What stays comes again with the next live answer, and is erased then.
            if let Err(f) = r {
                me.say(&there, &f);
            }
        });
    }

    /// Closes a mailbox that this device had. `closed` says whether it is.
    pub fn close(&self, at: &Address, owner: &Owner, closed: impl FnOnce(bool) + Send + 'static) {
        let (me, there) = (self.clone(), at.clone());
        self.clients.to(at).closes(owner, move |r| {
            // It may have been closed before, or its time was over.
            let failed = r.err().filter(|f| !f.is(Code::Closed));
            failed.iter().for_each(|f| me.say(&there, f));
            closed(failed.is_none());
        });
    }

    fn say(&self, at: &Address, f: &Failure) {
        // The device ended it itself.
        if *f != Failure::stopped() {
            (self.log)(&cbb_core::said!("mailbox: {at}: {f}"));
        }
    }
}

/// What came of units, by what the server said.
fn posted(r: Result<bool, Failure>, life: u64, say: impl Fn(&Failure)) -> Posted {
    let f = match r {
        Ok(false) if life == 0 => return Posted::Away,
        Ok(connected) => return Posted::Taken { connected },
        Err(f) => f,
    };
    match Code::of(&f.code) {
        Some(Code::Away) => Posted::Away,
        code => {
            say(&f);
            code.map_or(Posted::Failed, |c| Posted::Refused(c.text()))
        }
    }
}

// Windows runs no server.
#[cfg(all(test, not(windows)))]
mod tests {
    use std::net::TcpListener;

    use cbb_core::mailbox::frames::{Heard, Reader};
    use cbb_core::mailbox::names::Token;
    use cbb_core::mailbox::tiers::{HOUR, Tier};

    use super::*;
    use crate::mailbox::Client;
    use crate::mailbox::tests::{Serves, live};

    const END: Duration = Duration::from_secs(60);

    fn posts() -> Posts {
        let posts = Posts::new(Clients::default(), Arc::new(|_| ()));
        posts.begin(Arc::new(|| ()));
        posts
    }

    fn own(secret: u8) -> Owner {
        Owner::new(Token::new([secret; 32]))
    }

    /// What came of so many posts, by their tokens.
    #[track_caller]
    fn came(posts: &Posts, n: usize) -> Vec<(u64, Posted)> {
        let end = Instant::now() + END;
        let mut all = Vec::new();
        while all.len() < n {
            match posts.next() {
                Some(Came::Posted(token, how)) => all.push((token, how)),
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(5)),
            }
            assert!(Instant::now() < end, "only {all:?}");
        }
        all.sort_by_key(|(token, _)| *token);
        all
    }

    #[test]
    fn a_text_finds_room_beside_files() {
        let post = |token, units| {
            let to = own(1).putter(&Tier::OWN);
            Post { group: 1, token, to, life: 0, units: vec![0; units * UNIT], since: Instant::now() }
        };
        let mut line = Line::new(Address::project());
        line.waiting.extend((0..10).map(|n| post(n, 100)));
        line.waiting.extend((10..20).map(|n| post(n, 1)));
        let first: Vec<u64> = std::iter::from_fn(|| line.next()).map(|p| p.token).collect();
        assert_eq!(first, [0, 1, 2, 3, 10, 11, 12, 13]);
        line.long -= 1;
        assert_eq!(line.next().unwrap().token, 4);
        line.short -= 1;
        assert_eq!(line.next().unwrap().token, 14);
        assert!(!line.is_over());
    }

    /// Whatever is posted has one end, also when the device leaves the network.
    #[test]
    fn a_cut_ends_every_post() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = Address::typed(&l.local_addr().unwrap().to_string()).unwrap();
        let posts = posts();
        let post = |n| posts.post(&at, n, own(1).putter(&Tier::OWN), 0, vec![0; UNIT]);
        (0..20).for_each(post);
        let _held = l.accept().unwrap();
        posts.cut();
        assert!(came(&posts, 20).iter().enumerate().all(|(i, p)| *p == (i as u64, Posted::Failed)));
        assert!(lock(&posts.inside).lines.is_empty());
        // A group that begins hears nothing of the one before it.
        (0..20).for_each(post);
        posts.begin(Arc::new(|| ()));
        posts.cut();
        assert_eq!(posts.next(), None);
    }

    /// Only the last number counts, and without a connection nobody makes one for
    /// it.
    #[test]
    fn what_was_taken_is_erased_over_a_connection_that_is_there() {
        let (server, posts, me) = (Serves::new(), posts(), own(1));
        let at = server.address();
        let tier = server.client().open(&me).unwrap();
        (0..20).for_each(|n| posts.post(&at, n, me.putter(&tier), HOUR, vec![0; UNIT]));
        assert!(came(&posts, 20).iter().all(|(_, how)| *how == Posted::Taken { connected: false }));
        let numbers = lies(&posts.clients.to(&at), &me);
        let last = *numbers.last().unwrap();
        posts.clients.cut();
        posts.erase(&at, me.clone(), last);
        assert_eq!(posts.clients.to(&at).opened(), 1, "it connected to erase");
        assert_eq!(lies(&posts.clients.to(&at), &me), numbers);
        numbers.iter().for_each(|n| posts.erase(&at, me.clone(), *n));
        let end = Instant::now() + END;
        while !lock(&posts.inside).lines.is_empty() {
            assert!(Instant::now() < end);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(lies(&posts.clients.to(&at), &me).is_empty());
    }

    /// The numbers of what lies in a mailbox.
    #[track_caller]
    fn lies(c: &Client, me: &Owner) -> Vec<u64> {
        let (live, end) = (live(c, me).unwrap(), Instant::now() + END);
        let (mut frames, mut numbers) = (Reader::default(), Vec::new());
        loop {
            frames.push(&live.take().bytes);
            match frames.take().unwrap() {
                Some(Heard::All) => return numbers,
                Some(Heard::Unit(n, _)) => numbers.extend(n),
                Some(_) => {}
                None => std::thread::sleep(Duration::from_millis(5)),
            }
            assert!(Instant::now() < end, "only {numbers:?}");
        }
    }
}
