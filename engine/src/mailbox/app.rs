// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Requests that the app sends with the HTTP of its system, where the engine has no
//! sockets (docs/mailbox-client.md, "Over the app"). The system keeps the
//! connections. Which server it is, what a request says and how long it may take
//! stay here.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use cbb_core::mailbox::address::Address;
use cbb_core::mailbox::answer::{Failure, Head, SMALL};
use cbb_core::mailbox::pad;
use zeroize::Zeroizing;

use super::link::Link;
use super::trust;
use super::wire::{Answer, Flow, Live, Question, SILENCE, Source, Wants, authority, ended, silent};
use crate::cpb::lock;

/// What came of a live answer and nobody read, after which the next piece waits, and
/// for how long.
const MAX_CAME: usize = 1 << 20;
const ROOM: Duration = Duration::from_secs(10);

/// What the app does for a request.
pub enum Does {
    Send(Send),
    /// Nobody waits for its answer any more.
    Over,
}

/// A request as the app sends it. Its address and its fields have secrets.
pub struct Send {
    pub url: Zeroizing<String>,
    pub method: &'static str,
    pub fields: Vec<(&'static str, Zeroizing<String>)>,
    pub body: Vec<u8>,
}

/// Tells the app; it may call back at once.
pub type Out = Box<dyn Fn(u64, Does) + std::marker::Send + Sync>;

/// How a request goes on.
pub enum Says {
    /// The system took some of the body.
    Sent,
    Head(Head),
    Bytes(Vec<u8>),
    /// Nothing follows: the answer is whole, or why it is not.
    End(Option<Failure>),
}

/// The requests that the app has.
pub struct App {
    out: Out,
    /// How long nothing may be heard of a request.
    silence: Duration,
    state: Mutex<State>,
    /// A request ended, or somebody read what came.
    moves: Condvar,
}

#[derive(Default)]
struct State {
    last: u64,
    asked: BTreeMap<u64, Asked>,
    /// The servers that were the right ones. A system that goes on with the TLS of an
    /// earlier connection names its server to nobody again.
    proven: Vec<Address>,
    /// Whether a thread keeps the times.
    timed: bool,
}

struct Asked {
    link: Weak<Link>,
    /// None once its live answer began.
    question: Option<Question>,
    began: Instant,
    moved: Instant,
    head: Option<(Head, Duration)>,
    body: Vec<u8>,
    flow: Option<Arc<Flow>>,
}

impl Asked {
    /// The end of a request: its answer is there, or it failed.
    fn ends(self, f: Option<Failure>) {
        if let Some(flow) = self.flow {
            return flow.ends(f.unwrap_or_else(ended));
        }
        let Some(q) = self.question else { return };
        match (f, self.head, q.wants) {
            (Some(f), _, wants) => wants.fails(f),
            (None, None, wants) => wants.fails(ended()),
            (None, Some((head, took)), Wants::Whole(done)) => done(Ok(Answer { head, body: self.body, took })),
            (None, Some((head, _)), Wants::Live(_, done)) => done(Err(head.failure(&self.body))),
        }
    }
}

impl App {
    pub fn new(out: Out) -> Arc<App> {
        App::with(out, SILENCE)
    }

    fn with(out: Out, silence: Duration) -> Arc<App> {
        Arc::new(App { out, silence, state: Mutex::default(), moves: Condvar::new() })
    }

    /// Has the app send a request of `link`, once.
    pub(super) fn ask(self: &Arc<Self>, link: &Arc<Link>, q: Question) {
        let (to, mut body) = (link.address(), q.body.clone());
        if q.ask.units {
            body.extend(pad::after_units());
        }
        let mut fields = q.ask.fields(body.len());
        // The system counts the body itself.
        fields.retain(|(name, _)| *name != "content-length");
        let url = Zeroizing::new(format!("https://{}{}", authority(to), *q.ask.path_at(to)));
        let send = Send { url, method: q.ask.method, fields, body };
        let now = Instant::now();
        let (link, question) = (Arc::downgrade(link), Some(q));
        let asked = Asked { link, question, began: now, moved: now, head: None, body: Vec::new(), flow: None };
        let (number, timed) = {
            let mut s = lock(&self.state);
            s.last += 1;
            let number = s.last;
            s.asked.insert(number, asked);
            (number, std::mem::replace(&mut s.timed, true))
        };
        if !timed {
            let me = self.clone();
            if let Err(e) = std::thread::Builder::new().name("mailbox-app".into()).spawn(move || me.times()) {
                lock(&self.state).timed = false;
                return self.fails(number, &Failure::unreachable(&format!("no thread: {e}")));
            }
        }
        (self.out)(number, Does::Send(send));
    }

    /// Ends what took too long, for as long as anything is asked that has a time. A
    /// live answer has its own ([`Live::is_silent`]).
    fn times(&self) {
        let mut s = lock(&self.state);
        loop {
            let waits = s.asked.iter().filter(|(_, a)| a.flow.is_none());
            let Some((due, number)) = waits.map(|(n, a)| (a.moved + self.silence, *n)).min() else {
                s.timed = false;
                return;
            };
            let now = Instant::now();
            if now < due {
                s = self.moves.wait_timeout(s, due - now).unwrap_or_else(PoisonError::into_inner).0;
                continue;
            }
            drop(s);
            self.fails(number, &silent());
            s = lock(&self.state);
        }
    }

    fn takes(&self, number: u64) -> Option<Asked> {
        let asked = lock(&self.state).asked.remove(&number);
        self.moves.notify_all();
        asked
    }

    /// Ends a request that the app still has.
    fn fails(&self, number: u64, f: &Failure) {
        if let Some(asked) = self.takes(number) {
            asked.ends(Some(f.clone()));
            (self.out)(number, Does::Over);
        }
    }

    /// Ends those of `link`; with `live` only the live answers.
    pub(super) fn cuts(&self, link: &Link, f: &Failure, live: bool) {
        let of = |a: &Asked| std::ptr::eq(a.link.as_ptr(), link) && (!live || a.flow.is_some());
        let all: Vec<u64> = lock(&self.state).asked.iter().filter(|(_, a)| of(a)).map(|(n, _)| *n).collect();
        all.into_iter().for_each(|n| self.fails(n, f));
    }

    /// Whether the app has a request of `link`.
    pub(super) fn has(&self, link: &Link) -> bool {
        lock(&self.state).asked.values().any(|a| std::ptr::eq(a.link.as_ptr(), link))
    }

    /// The app reached a server for this request and asks whether it is the right one,
    /// before anything goes there. With another one the request is over.
    pub fn server(&self, number: u64, certificates: &[Vec<u8>]) -> Result<(), Failure> {
        let link = lock(&self.state).asked.get(&number).and_then(|a| a.link.upgrade());
        let Some(link) = link else { return Err(Failure::stopped()) };
        let is = trust::is_server(link.address(), certificates).map_err(|e| Failure::another(&e.for_log()));
        match &is {
            Ok(()) => {
                let mut s = lock(&self.state);
                if !s.proven.contains(link.address()) {
                    s.proven.push(link.address().clone());
                }
            }
            Err(f) => {
                self.takes(number).into_iter().for_each(|a| a.ends(Some(f.clone())));
                link.lost();
            }
        }
        is
    }

    /// A request went on. False when nobody waits for it any more.
    pub fn answer(self: &Arc<Self>, number: u64, says: Says) -> bool {
        let link = {
            let mut s = lock(&self.state);
            let Some(a) = s.asked.get_mut(&number) else { return false };
            a.moved = Instant::now();
            a.link.upgrade()
        };
        let Some(link) = link else {
            self.takes(number);
            return false;
        };
        match says {
            Says::Sent => true,
            Says::Head(head) => self.head(&link, number, head),
            Says::Bytes(b) => self.bytes(number, b),
            Says::End(f) => {
                if f.is_some() {
                    link.lost();
                }
                self.takes(number).into_iter().for_each(|a| a.ends(f.clone()));
                true
            }
        }
    }

    fn head(self: &Arc<Self>, link: &Arc<Link>, number: u64, head: Head) -> bool {
        if !lock(&self.state).proven.contains(link.address()) {
            self.takes(number).into_iter().for_each(|a| a.ends(Some(Failure::another("nobody looked who it is"))));
            return false;
        }
        link.answers();
        let lives = {
            let mut s = lock(&self.state);
            let Some(a) = s.asked.get_mut(&number) else { return false };
            let took = a.moved.saturating_duration_since(a.began);
            let live = |q: &mut Question| head.done() && matches!(q.wants, Wants::Live(..));
            match a.question.take_if(live).map(|q| q.wants) {
                Some(Wants::Live(wake, done)) => {
                    let flow = Arc::new(Flow::new(wake));
                    a.flow = Some(flow.clone());
                    Some((done, flow))
                }
                _ => {
                    a.head = Some((head, took));
                    None
                }
            }
        };
        if let Some((done, flow)) = lives {
            self.moves.notify_all();
            done(Ok(Live::new(Arc::new(Of(self.clone())), number, flow)));
        }
        true
    }

    fn bytes(&self, number: u64, b: Vec<u8>) -> bool {
        let until = Instant::now() + ROOM;
        let mut s = lock(&self.state);
        let flow = loop {
            let Some(a) = s.asked.get_mut(&number) else { return false };
            let Some(flow) = a.flow.clone() else {
                a.body.extend_from_slice(&b);
                let over = a.body.len() > SMALL;
                drop(s);
                if over {
                    self.fails(number, &Failure::unread(&format!("an answer over {SMALL} bytes")));
                }
                return !over;
            };
            if flow.waits() < MAX_CAME {
                break flow;
            }
            let now = Instant::now();
            if now >= until {
                drop(s);
                self.fails(number, &Failure::cut("nobody takes what came"));
                return false;
            }
            s = self.moves.wait_timeout(s, until - now).unwrap_or_else(PoisonError::into_inner).0;
        };
        drop(s);
        flow.brings(&b);
        true
    }
}

/// What a live answer over the app goes on with.
struct Of(Arc<App>);

impl Source for Of {
    fn took(&self, _: u64, _: usize) {
        // Whoever waits for room holds the lock until it waits.
        drop(lock(&self.0.state));
        self.0.moves.notify_all();
    }

    fn is_silent(&self, number: u64) {
        self.0.fails(number, &silent());
    }

    fn goes(&self, number: u64) {
        self.0.fails(number, &Failure::stopped());
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, channel};

    use cbb_core::certs::{Cert, new_key, self_signed, signing_key};
    use cbb_core::mailbox::ask::Ask;

    use super::*;

    /// Longer than a wait that a test expects to end.
    const LONG: Duration = Duration::from_secs(30);

    /// An engine whose app is the test.
    struct Asks {
        app: Arc<App>,
        link: Arc<Link>,
        told: Receiver<(u64, Does)>,
        certificate: Vec<u8>,
    }

    fn certificate() -> (Vec<u8>, [u8; 32]) {
        let own = self_signed("a server", &signing_key(&new_key().unwrap()).unwrap()).unwrap();
        let key = Cert::parse(&own).unwrap().key_hash();
        (own, key)
    }

    impl Asks {
        fn new(silence: Duration) -> Asks {
            let (tell, told) = channel();
            let app = App::with(Box::new(move |n, does| drop(tell.send((n, does)))), silence);
            let (certificate, key) = certificate();
            let to = Address { key: Some(key), ..Address::typed("one.example:443").unwrap() };
            Asks { link: Link::new(to, Some(app.clone())), app, told, certificate }
        }

        fn asks(&self, opens: bool) -> Receiver<Result<Answer, Failure>> {
            let (tell, told) = channel();
            let wants = Wants::Whole(Box::new(move |r| drop(tell.send(r))));
            self.link.ask(Question { ask: Ask::about(), body: Vec::new(), wants, opens, tried: 0, since: None });
            told
        }

        fn sent(&self) -> (u64, Send) {
            let (n, Does::Send(s)) = self.told.recv_timeout(LONG).unwrap() else { panic!("it is over") };
            (n, s)
        }

        /// The app hears that nobody waits for this one.
        fn over(&self, number: u64) {
            let (n, Does::Over) = self.told.recv_timeout(LONG).unwrap() else { panic!("another request") };
            assert_eq!(n, number);
            assert!(!self.app.answer(number, Says::Sent));
        }

        fn proven(&self, number: u64) {
            self.app.server(number, std::slice::from_ref(&self.certificate)).unwrap();
        }

        fn head(&self, number: u64) -> bool {
            self.app.answer(number, Says::Head(Head::of(200, |_| None)))
        }

        /// A live answer that began.
        fn lives(&self) -> (u64, Live) {
            let (tell, told) = channel();
            let wants = Wants::Live(Box::new(|| ()), Box::new(move |r| drop(tell.send(r))));
            self.link.ask(Question { ask: Ask::about(), body: Vec::new(), wants, opens: true, tried: 0, since: None });
            let (n, _) = self.sent();
            self.proven(n);
            assert!(self.head(n));
            (n, told.recv_timeout(LONG).unwrap().unwrap())
        }
    }

    fn why(told: &Receiver<Result<Answer, Failure>>) -> Failure {
        told.recv_timeout(LONG).unwrap().unwrap_err()
    }

    #[test]
    fn an_answer_comes_in_pieces() {
        let a = Asks::new(LONG);
        let told = a.asks(true);
        let (n, s) = a.sent();
        assert_eq!((s.url.as_str(), s.method), ("https://one.example/cbb/1/server", "GET"));
        a.proven(n);
        assert!(a.head(n));
        for part in [b"on".to_vec(), b"e".to_vec()] {
            assert!(a.app.answer(n, Says::Bytes(part)));
        }
        assert!(a.app.answer(n, Says::End(None)));
        assert_eq!(told.recv_timeout(LONG).unwrap().unwrap().body, b"one");
        assert!(!a.app.answer(n, Says::End(None)), "it had its end");
    }

    /// Nothing counts of a server that nobody looked at, and nothing goes to one with
    /// another key.
    #[test]
    fn another_server_is_found_out() {
        let a = Asks::new(LONG);
        let told = a.asks(true);
        let (n, _) = a.sent();
        assert!(!a.head(n));
        assert_eq!(why(&told).code, "server/another");
        let (other, _) = certificate();
        for wrong in [vec![other.clone(), a.certificate.clone()], vec![other], Vec::new()] {
            let told = a.asks(true);
            let (n, _) = a.sent();
            assert_eq!(a.app.server(n, &wrong).unwrap_err().code, "server/another");
            assert_eq!(why(&told).code, "server/another");
            assert!(!a.head(n));
        }
    }

    /// The app may forget a request, or its system never say a word. A word about it
    /// gives it more time.
    #[test]
    fn a_request_ends_when_nothing_is_heard_of_it() {
        let a = Asks::new(Duration::from_millis(300));
        let (told, began) = (a.asks(true), Instant::now());
        let (n, _) = a.sent();
        for _ in 0..4 {
            std::thread::sleep(Duration::from_millis(100));
            assert!(a.app.answer(n, Says::Sent));
        }
        assert_eq!(why(&told).details, "the server is silent");
        assert!(began.elapsed() >= Duration::from_millis(600));
        a.over(n);
        // A live answer has times of its own.
        let (n, live) = a.lives();
        std::thread::sleep(Duration::from_millis(500));
        assert!(a.app.answer(n, Says::Bytes(b"x".to_vec())) && live.take().bytes == b"x");
        live.is_silent();
        a.over(n);
        assert!(live.take().end.is_some());
    }

    #[test]
    fn an_answer_that_is_too_long_ends() {
        let a = Asks::new(LONG);
        let told = a.asks(true);
        let (n, _) = a.sent();
        a.proven(n);
        assert!(a.head(n) && a.app.answer(n, Says::Bytes(vec![0; SMALL])));
        assert!(!a.app.answer(n, Says::Bytes(vec![0])));
        assert_eq!(why(&told).code, "server/unread");
        a.over(n);
    }

    /// The app waits with the next piece until somebody read the last ones.
    #[test]
    fn what_nobody_reads_waits_at_the_app() {
        let a = Asks::new(LONG);
        let (n, live) = a.lives();
        assert!(a.app.answer(n, Says::Bytes(vec![1; MAX_CAME])));
        let (app, began) = (a.app.clone(), Instant::now());
        let next = std::thread::spawn(move || (app.answer(n, Says::Bytes(vec![2])), began.elapsed()));
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(live.take().bytes.len(), MAX_CAME);
        let (taken, after) = next.join().unwrap();
        assert!(taken && after >= Duration::from_millis(200) && after < ROOM, "{after:?}");
        assert_eq!(live.take().bytes, [2]);
        drop(live);
        a.over(n);
    }

    /// What can wait for a connection does not go while the server does not answer, and
    /// its first answer counts as a new connection.
    #[test]
    fn the_first_answer_after_a_failure_is_a_connection() {
        let a = Asks::new(LONG);
        assert_eq!(why(&a.asks(false)).details, "there is no connection");
        for opened in [1, 2] {
            let (n, live) = a.lives();
            assert_eq!(a.link.opened(), opened);
            let waits = a.asks(false);
            let (m, _) = a.sent();
            assert!(a.head(m) && a.app.answer(m, Says::End(None)) && waits.recv_timeout(LONG).unwrap().is_ok());
            assert_eq!(a.link.opened(), opened, "the same connection");
            assert!(a.app.answer(n, Says::End(Some(Failure::cut("gone")))));
            assert_eq!(live.take().end.unwrap().details, "gone");
            assert_eq!(why(&a.asks(false)).details, "there is no connection");
        }
    }

    /// Another network ends the live answer alone, and a cut everything.
    #[test]
    fn a_change_and_a_cut_end_what_is_under_way() {
        let a = Asks::new(LONG);
        let (n, live) = a.lives();
        let told = a.asks(true);
        let (m, _) = a.sent();
        a.link.changed();
        a.over(n);
        assert_eq!(live.take().end.unwrap().details, "the network changed");
        assert!(a.app.answer(m, Says::Sent));
        a.link.cut(&Failure::stopped());
        a.over(m);
        assert_eq!(why(&told).code, "server/stopped");
        assert!(!a.app.has(&a.link));
    }
}
