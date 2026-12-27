// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What this device gives to the mailboxes of the others, and what came out of
//! its own (docs/bus-exchange.md, "Over a server"). Each server has a thread of its own
//! while there is something for it: one that does not answer holds nobody else
//! up.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use cbb_core::bus::card::Card;
use cbb_core::bus::mail::{Came, Posted};
use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::Failure;
use cbb_core::mailbox::ask::{Owner, Putter};
use cbb_core::mailbox::code::Code;
use cbb_core::mailbox::unit::{UNIT, UNITS_MAX};

use super::lock;
use super::running::Waker;
use crate::Log;
use crate::mailbox::{Client, Stop};

/// A connection to a server stays open this long after its last use.
const IDLE: Duration = Duration::from_secs(30);
/// What waited longer behind something else goes nowhere: the core counts on an
/// answer within half a minute.
const LATE: Duration = Duration::from_secs(20);

/// The most bytes of one request.
const REQUEST: usize = UNITS_MAX as usize * UNIT;

/// Units for the mailbox of another device.
struct Post {
    group: u64,
    token: u64,
    to: Putter,
    life: u64,
    units: Vec<u8>,
}

/// What a server is asked.
enum Job {
    Post(Post),
    /// The units up to this number.
    Erase(Owner, u64),
    /// A mailbox that this device had.
    Close(Owner),
}

#[derive(Default)]
struct Inside {
    /// Which group runs: the core of another one knows no token of this one.
    group: u64,
    /// What the core did not take yet, and who has it look.
    came: VecDeque<Came>,
    waker: Option<Waker>,
    lines: Vec<(Address, Sender<(Instant, Job)>)>,
    stop: Stop,
}

/// The lines to the servers.
#[derive(Clone)]
pub(super) struct Posts {
    inside: Arc<Mutex<Inside>>,
    log: Log,
}

impl Posts {
    pub fn new(log: Log) -> Posts {
        Posts { inside: Arc::default(), log }
    }

    /// A group runs from now on; `waker` has it look.
    pub fn begin(&self, waker: Waker) {
        let mut i = lock(&self.inside);
        i.stop.stop();
        *i = Inside { group: i.group.wrapping_add(1), waker: Some(waker), ..Inside::default() };
    }

    /// The group ended, or the device left the network: what is on its way
    /// ends.
    pub fn cut(&self) {
        let mut i = lock(&self.inside);
        i.stop.stop();
        i.stop = Stop::default();
        i.lines.clear();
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

    pub fn next(&self) -> Option<Came> {
        lock(&self.inside).came.pop_front()
    }

    pub fn post(&self, at: Address, token: u64, to: &Card, life: u64, units: Vec<u8>) {
        let group = lock(&self.inside).group;
        if !self.hand(at, Job::Post(Post { group, token, to: to.putter(), life, units })) {
            self.tell(Came::Posted(token, Posted::Failed));
        }
    }

    pub fn erase(&self, at: Address, owner: Owner, upto: u64) {
        self.hand(at, Job::Erase(owner, upto));
    }

    pub fn close(&self, at: Address, owner: Owner) {
        self.hand(at, Job::Close(owner));
    }

    /// Hands `job` to the line to `at`; false when the system gives no thread
    /// for one.
    fn hand(&self, at: Address, job: Job) -> bool {
        let mut i = lock(&self.inside);
        let mut job = (Instant::now(), job);
        if let Some((_, line)) = i.lines.iter().find(|(a, _)| *a == at) {
            match line.send(job) {
                Ok(()) => return true,
                Err(back) => job = back.0,
            }
        }
        i.lines.retain(|(a, _)| *a != at);
        let (line, jobs) = channel();
        // The line was just made.
        let _ = line.send(job);
        let run = Line {
            client: Client::new(at.clone(), i.stop.clone()),
            at: at.clone(),
            stop: i.stop.clone(),
            posts: Posts { inside: self.inside.clone(), log: self.log.clone() },
            of: Arc::downgrade(&self.inside),
        };
        let thread = std::thread::Builder::new().name("mailbox-post".into()).spawn(move || run.run(&jobs));
        if let Err(e) = &thread {
            (self.log)(&cbb_core::said!("mailbox: no thread for {at}: {e}"));
            return false;
        }
        i.lines.push((at, line));
        true
    }
}

/// What waits for a server.
type Waiting = VecDeque<(Instant, Job)>;

/// The thread of one server.
struct Line {
    client: Client,
    at: Address,
    stop: Stop,
    posts: Posts,
    of: Weak<Mutex<Inside>>,
}

impl Line {
    fn run(mut self, jobs: &Receiver<(Instant, Job)>) {
        let mut waiting = Waiting::new();
        loop {
            waiting.extend(jobs.try_iter());
            if let Some(job) = waiting.pop_front() {
                self.does(job, &mut waiting);
                continue;
            }
            waiting.push_back(match jobs.recv_timeout(IDLE) {
                Ok(job) => job,
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {
                    let Some(inside) = self.of.upgrade() else { return };
                    let mut inside = lock(&inside);
                    // Nobody can hand it anything while the lock is held.
                    match jobs.try_recv() {
                        Ok(job) => job,
                        Err(_) => {
                            if !self.stop.told() {
                                inside.lines.retain(|(a, _)| *a != self.at);
                            }
                            return;
                        }
                    }
                }
            });
        }
    }

    /// Does a job, and with it those that wait and fit into its request.
    fn does(&mut self, (since, job): (Instant, Job), waiting: &mut Waiting) {
        match job {
            Job::Post(p) => {
                let mut asked = vec![(p.group, p.token)];
                let how = if self.stop.told() || since.elapsed() > LATE {
                    Posted::Failed
                } else {
                    let mut units = p.units;
                    if p.life == 0 {
                        asked.extend(joined(waiting, &p.to, &mut units));
                    }
                    posted(self.client.put(&p.to, p.life, &units), p.life, |f| self.say(f))
                };
                let runs = lock(&self.posts.inside).group;
                for (_, token) in asked.into_iter().filter(|(group, _)| *group == runs) {
                    self.posts.tell(Came::Posted(token, how.clone()));
                }
            }
            Job::Erase(owner, mut upto) => {
                waiting.retain(|(_, j)| match j {
                    Job::Erase(o, n) if o.name() == owner.name() => {
                        upto = upto.max(*n);
                        false
                    }
                    _ => true,
                });
                // What stays comes again with the next connection, and is
                // erased then.
                if let Err(f) = self.client.erase(&owner, upto)
                    && !self.stop.told()
                {
                    self.say(&f);
                }
            }
            Job::Close(owner) => {
                // It may have been closed before, or its time was over.
                if let Err(f) = self.client.close(&owner)
                    && !self.stop.told()
                    && Code::of(&f.code) != Some(Code::Closed)
                {
                    self.say(&f);
                }
            }
        }
    }

    fn say(&self, f: &Failure) {
        (self.posts.log)(&cbb_core::said!("mailbox: {}: {f}", self.at));
    }
}

/// Takes out of what waits the units that are passed on to the same mailbox, in
/// their order and as many as one request has, and adds them to `units`: a row
/// of transfers then goes at the speed of the line, and not of its answers. It
/// returns whose they are.
fn joined(waiting: &mut Waiting, to: &Putter, units: &mut Vec<u8>) -> Vec<(u64, u64)> {
    let (mut whose, mut full) = (Vec::new(), false);
    waiting.retain_mut(|(since, job)| {
        let Job::Post(p) = job else { return true };
        if full || p.life > 0 || p.to.name != to.name || p.to.token != to.token || since.elapsed() > LATE {
            return true;
        }
        full = units.len() + p.units.len() > REQUEST;
        if !full {
            units.append(&mut p.units);
            whose.push((p.group, p.token));
        }
        full
    });
    whose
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
