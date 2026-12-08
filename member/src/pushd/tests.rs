// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The push service against a fake platform: a member with its face's
//! credentials gets its bodies through once each, within the budgets; a
//! token's key is confirmed by the challenge the platform carried, and then
//! only that key sends, with a seq per slot no lower than the highest seen,
//! across a restart too; a member the credentials leave out, an older
//! credential or another period key is refused; a body on its way is never
//! made a repeat. And the HTTP/2 client against a fake server.

use std::sync::Mutex;

use cbb_core::blind::alias;
use cbb_core::blind::credential::{self, TYPE_HUBS, TYPE_MEMBERS};
use cbb_core::format::sig::LABEL_CREDENTIAL;
use p256::ecdsa::SigningKey;

use super::*;
use crate::push::{Client, ServerKey};
use crate::relayd::keys::Keys;
use cbb_core::format::Value;

/// What the fake platform was handed.
#[derive(Clone, Debug)]
struct Got {
    env: u64,
    token: Vec<u8>,
    /// The body's length; None for a challenge alone.
    body: Option<usize>,
    challenge: Option<Challenge>,
    expires_s: u64,
}

/// A platform that keeps what it was given.
#[derive(Default)]
struct Fake {
    got: Mutex<Vec<Got>>,
    answer: Mutex<Option<Outcome>>,
    /// How long it takes to answer: for the tests of a wall clock's
    /// second, whose rule is about the time itself.
    delay: Mutex<Duration>,
    /// Sends held with the platform until the test lets them go: a send
    /// that is "on its way" for as long as the test needs, told by an
    /// event rather than by a time.
    gate: Mutex<Gate>,
    gate_changed: std::sync::Condvar,
    /// Its send panics, as a platform's code might.
    panics: std::sync::atomic::AtomicBool,
}

/// What the fake platform's gate holds.
#[derive(Default)]
struct Gate {
    /// The sends that reached the platform so far.
    entered: usize,
    /// How many of the next sends to hold.
    hold: usize,
    /// Tickets of the sends held so far, and how many were let go.
    held: usize,
    released: usize,
}

impl Platform for Fake {
    fn send(&self, d: &Delivery<'_>) -> Outcome {
        {
            let mut g = self.gate.lock().unwrap();
            g.entered += 1;
            if g.hold > 0 {
                g.hold -= 1;
                let ticket = g.held;
                g.held += 1;
                self.gate_changed.notify_all();
                while g.released <= ticket {
                    g = self.gate_changed.wait(g).unwrap();
                }
            } else {
                self.gate_changed.notify_all();
            }
        }
        let delay = *self.delay.lock().unwrap();
        std::thread::sleep(delay);
        assert!(!self.panics.load(Ordering::SeqCst), "the platform's send failed");
        self.got.lock().unwrap().push(Got {
            env: d.env,
            token: d.token.to_vec(),
            body: d.body.map(<[u8]>::len),
            challenge: d.challenge,
            expires_s: d.expires_s,
        });
        self.answer.lock().unwrap().clone().unwrap_or(Outcome::Sent)
    }
}

impl Fake {
    /// Holds the next n sends with the platform until release lets each
    /// go; returns how many sends had reached it before them.
    fn hold(&self, n: usize) -> usize {
        let mut g = self.gate.lock().unwrap();
        g.hold += n;
        g.entered
    }

    /// Waits until the platform has been reached by n sends in all: the
    /// event that a send is on its way.
    fn wait_entered(&self, n: usize) {
        let mut g = self.gate.lock().unwrap();
        while g.entered < n {
            g = self.gate_changed.wait(g).unwrap();
        }
    }

    /// Lets every held send go on.
    fn release(&self) {
        let mut g = self.gate.lock().unwrap();
        g.released = g.held;
        self.gate_changed.notify_all();
    }

    /// The bodies it was handed (challenges alone left out).
    fn bodies(&self) -> usize {
        self.got.lock().unwrap().iter().filter(|g| g.body.is_some()).count()
    }

    /// The last challenge it carried to token.
    fn challenge(&self, token: &[u8]) -> Option<[u8; 16]> {
        self.got.lock().unwrap().iter().rev().find(|g| g.token == token).and_then(|g| g.challenge).map(|c| c.value)
    }
}

fn period(name: &str) -> SigningKey {
    SigningKey::from_slice(&cbb_core::bytes::sha256(name.as_bytes())).unwrap()
}

fn point(k: &SigningKey) -> Vec<u8> {
    k.verifying_key().to_sec1_point(false).as_bytes().to_vec()
}

fn cred(by: &SigningKey, kind: u64, tag: [u8; 16], version: u64, list: &[[u8; 32]]) -> Vec<u8> {
    use cbb_core::format::Value;
    let pk = point(by);
    let expires = now_ms() + 3_600_000;
    let mut m = vec![
        (1, Value::Uint(kind)),
        (2, Value::Bytes(&tag)),
        (3, Value::Array(vec![Value::Uint(1), Value::Bytes(&pk)])),
        (4, Value::Uint(version)),
        (7, Value::Uint(expires)),
    ];
    let hubs = credential::pad(list, credential::LENGTHS_HUBS).unwrap();
    let admins = credential::pad(&[], credential::LENGTHS_ADMINS).unwrap();
    let members = credential::pad(list, credential::LENGTHS_MEMBERS).unwrap();
    if kind == TYPE_HUBS {
        m.push((12, Value::Array(hubs.iter().map(|h| Value::Bytes(h)).collect())));
        m.push((13, Value::Array(admins.iter().map(|h| Value::Bytes(h)).collect())));
    } else {
        m.push((14, Value::Array(members.iter().map(|h| Value::Bytes(h)).collect())));
    }
    let body = Value::Map(m).encode();
    cbb_core::format::envelope::sign(by, LABEL_CREDENTIAL, &body)
}

struct World {
    service: Service,
    fake: Arc<Fake>,
    pin: [u8; 32],
}

fn world(budgets: Budgets) -> World {
    world_at(budgets, None)
}

fn world_at(budgets: Budgets, state: Option<PathBuf>) -> World {
    let keys = Keys::new().unwrap();
    let pin = cbb_core::certs::Cert::parse(&keys.cert).unwrap().key_hash();
    let fake = Arc::new(Fake::default());
    let mut platforms: HashMap<u64, Arc<dyn Platform>> = HashMap::new();
    platforms.insert(push::ENV_APNS, fake.clone());
    let service = Service::start(Config {
        listen: "127.0.0.1:0".parse().unwrap(),
        cert: keys.cert.clone(),
        key: keys.key.clone(),
        platforms,
        budgets,
        new_state: state.as_ref().is_some_and(|p| !p.exists()),
        state,
        log: Arc::new(|_| {}),
    })
    .unwrap();
    World { service, fake, pin }
}

/// A member of a group's face: its server key and the credentials.
fn member(tag: [u8; 16], secret: u8, period_name: &str, version: u64, listed: bool) -> (Arc<ServerKey>, Vec<Vec<u8>>) {
    let (d, p) = alias::server_key(&[secret; 32], &tag);
    let key = Arc::new(ServerKey::from_scalar(&d).unwrap());
    let hash = Key::new(Alg::Es256, &p).hash().0;
    let other = Key::new(Alg::Es256, &alias::server_key(&[99; 32], &tag).1).hash().0;
    let pk = period(period_name);
    let list = if listed { vec![hash] } else { vec![other] };
    (key, vec![cred(&pk, TYPE_HUBS, tag, version, &list), cred(&pk, TYPE_MEMBERS, tag, version, &list)])
}

fn refs(c: &[Vec<u8>]) -> Vec<&[u8]> {
    c.iter().map(Vec::as_slice).collect()
}

/// A phone's send key, from a byte.
fn send_key(b: u8) -> ServerKey {
    ServerKey::from_scalar(&[b; 32]).unwrap()
}

/// The slot of the phone's registration in the tests' group.
const SLOT: [u8; 16] = [1; 16];

/// The send key's half of a registration: the key and its signature over
/// (env, token, slot, face, seq[, challenge]).
fn signed_by(
    k: &ServerKey,
    env: u64,
    token: &[u8],
    slot: [u8; 16],
    face: [u8; 16],
    seq: u64,
    challenge: Option<[u8; 16]>,
) -> (cbb_core::records::key::Key, Vec<u8>) {
    let s = push::Signed { env, token, slot: &slot, face: &face, seq, challenge: challenge.as_ref() };
    let sig = push::sign_send(k, &s).unwrap();
    (cbb_core::records::key::Key::es256(cbb_core::identity::ExternalKey::public(k)), sig.to_vec())
}

fn signed(k: &ServerKey, env: u64, token: &[u8], face: [u8; 16], seq: u64) -> (cbb_core::records::key::Key, Vec<u8>) {
    signed_by(k, env, token, SLOT, face, seq, None)
}

/// One send as a member makes it from a registration.
struct S<'a> {
    k: &'a ServerKey,
    env: u64,
    token: &'a [u8],
    slot: [u8; 16],
    seq: u64,
    challenge: Option<[u8; 16]>,
    ttl: Option<u64>,
    /// The face the registration names; None for the connection's own.
    face: Option<[u8; 16]>,
    silent: bool,
}

impl S<'_> {
    fn send(&self, c: &mut Client, body: &[u8]) -> push::Sent {
        let face = self.face.unwrap_or(c.face);
        let (key, sig) = signed_by(self.k, self.env, self.token, self.slot, face, self.seq, self.challenge);
        c.send(push::Send {
            n: 0,
            token: self.token,
            env: self.env,
            body,
            ttl: self.ttl,
            key,
            sig: &sig,
            seq: self.seq,
            slot: self.slot,
            challenge: self.challenge,
            silent: self.silent,
        })
        .unwrap()
    }
}

fn s<'a>(k: &'a ServerKey, env: u64, token: &'a [u8], seq: u64) -> S<'a> {
    S { k, env, token, slot: SLOT, seq, challenge: None, ttl: None, face: None, silent: false }
}

/// Sends body to token of env under the phone's send key `k` and seq.
fn send(c: &mut Client, k: &ServerKey, env: u64, token: &[u8], seq: u64, body: &[u8]) -> push::Sent {
    s(k, env, token, seq).send(c, body)
}

/// The phone confirms its key for token: it sends over the challenge the
/// platform carried with its last body.
fn confirm(w: &World, c: &mut Client, k: &ServerKey, token: &[u8], seq: u64, b: u8) -> push::Sent {
    let ch = w.fake.challenge(token).expect("no challenge reached the token");
    S { challenge: Some(ch), ..s(k, push::ENV_APNS, token, seq) }.send(c, &body(b))
}

/// seq as a clock, as the phone numbers its registrations.
fn now_seq(plus: u64) -> u64 {
    now_ms() + plus
}

/// A body of the platform's size, its bytes from b.
fn body(b: u8) -> Vec<u8> {
    vec![b; push::MAX_BODY]
}

/// A stranger that sends its TLS handshake a byte at a time holds its
/// connection no longer than the hello's wait in all: the wait is one
/// deadline, not a timeout per read.
#[test]
fn a_trickled_handshake_is_cut_at_the_hello_deadline() {
    use std::io::{Read, Write};
    let w = world(Budgets { hello_wait: Duration::from_millis(300), ..Budgets::default() });
    let mut t = std::net::TcpStream::connect(w.service.addr()).unwrap();
    t.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
    // A handshake record of 200 bytes, sent one byte every 50 ms (10 s in
    // all if it were taken).
    let mut closed = false;
    let start = std::time::Instant::now();
    t.write_all(&[0x16, 0x03, 0x01, 0x00, 0xc8]).unwrap();
    for _ in 0..200 {
        if t.write_all(&[0]).is_err() {
            closed = true;
            break;
        }
        let mut b = [0u8; 64];
        match t.read(&mut b) {
            Ok(0) => {
                closed = true;
                break;
            }
            Err(e) if e.kind() != std::io::ErrorKind::WouldBlock && e.kind() != std::io::ErrorKind::TimedOut => {
                closed = true;
                break;
            }
            _ => {}
        }
    }
    assert!(closed, "the service waited for the whole trickle");
    assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
}

#[test]
fn a_listed_member_gets_each_copy_through_once() {
    let w = world(Budgets::default());
    let (key, creds) = member([1; 16], 1, "period", 5, true);
    let mut c = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
    assert!(c.left > 0);
    let phone = send_key(3);
    let token = [7u8; 32];
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, 1, &body(0)).status, push::SENT);
    // A second member of the group sends the same body: a repeat.
    let (key2, creds2) = member([1; 16], 2, "period", 5, true);
    let mut c2 = Client::connect(w.service.addr(), w.pin, key2, &refs(&creds2)).unwrap();
    assert_eq!(send(&mut c2, &phone, push::ENV_APNS, &token, 1, &body(0)).status, push::SENT_REPEAT);
    assert_eq!(w.fake.bodies(), 1);
    // The same body to another token is no repeat.
    assert_eq!(send(&mut c2, &send_key(4), push::ENV_APNS, &[8; 32], 1, &body(0)).status, push::SENT);
    // A body not of its env's size, and an env the service has no way to.
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, 1, &body(9)[..100]).status, push::SENT_FAILED);
    assert_eq!(send(&mut c, &phone, push::ENV_FCM, &token, 1, &body(9)).status, push::SENT_FAILED);
    // A dead token is said so.
    *w.fake.answer.lock().unwrap() = Some(Outcome::Gone);
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, 1, &body(10)).status, push::SENT_GONE);
    // A platform that says later: not counted as sent, so another may try.
    *w.fake.answer.lock().unwrap() = Some(Outcome::Later(Duration::from_secs(30)));
    let r = send(&mut c, &phone, push::ENV_APNS, &token, 1, &body(11));
    assert_eq!((r.status, r.retry_ms), (push::SENT_FAILED, Some(30_000)));
    *w.fake.answer.lock().unwrap() = None;
    assert_eq!(send(&mut c2, &phone, push::ENV_APNS, &token, 1, &body(11)).status, push::SENT);
    let (tags, tokens, sent) = w.service.stats();
    assert_eq!((tags, tokens, sent), (1, 2, 3));
    w.service.stop();
}

#[test]
fn a_key_is_confirmed_by_its_challenge_and_then_only_it_sends() {
    let w = world(Budgets::default());
    let (key, creds) = member([5; 16], 1, "period", 1, true);
    let mut c = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
    let (phone, stranger) = (send_key(3), send_key(4));
    let token = [7u8; 32];
    let t0 = now_seq(0);
    // A stranger who knows the token sends first, under its own key: it
    // passes (nothing is confirmed), with a challenge for its key, which
    // only the token's holder sees.
    assert_eq!(send(&mut c, &stranger, push::ENV_APNS, &token, t0, &body(1)).status, push::SENT);
    let for_stranger = w.fake.challenge(&token).unwrap();
    // The phone's own key is never refused before it confirms.
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(2)).status, push::SENT);
    let for_phone = w.fake.challenge(&token).unwrap();
    assert_ne!(for_stranger, for_phone);
    // The stranger's challenge confirms nothing for the phone's key, nor
    // a made-up one.
    let wrong = S { challenge: Some(for_stranger), ..s(&phone, push::ENV_APNS, &token, t0) };
    assert_eq!(wrong.send(&mut c, &body(3)).status, push::SENT);
    assert_eq!(
        w.service
            .inner
            .lock()
            .bindings
            .get(&w.service.inner.keyed(b"token", &push::ENV_APNS.to_be_bytes(), &token))
            .map(Binding::confirmed),
        Some(false)
    );
    // The phone registers again over its challenge: confirmed.
    assert_eq!(confirm(&w, &mut c, &phone, &token, t0 + 1, 4).status, push::SENT);
    // From now the stranger is refused, whatever its seq, and the platform
    // carries a challenge for its key alone (no body); the phone's sends
    // pass.
    let bodies = w.fake.bodies();
    assert_eq!(send(&mut c, &stranger, push::ENV_APNS, &token, t0 + 2, &body(5)).status, push::SENT_STALE);
    assert_eq!(w.fake.bodies(), bodies);
    assert!(w.fake.got.lock().unwrap().last().is_some_and(|g| g.body.is_none() && g.challenge.is_some()));
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0 + 1, &body(6)).status, push::SENT);
    // seq per slot: the phone registered again with a higher seq; the old
    // one is stale after that, never before.
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0 + 5, &body(7)).status, push::SENT);
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0 + 1, &body(8)).status, push::SENT_STALE);
    // A seq more than a day ahead of the service's clock: refused.
    let ahead = t0 + push::MAX_SEQ_AHEAD_MS + 60_000;
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, ahead, &body(9)).status, push::SENT_AHEAD);
    w.service.stop();
}

#[test]
fn a_phone_in_two_groups_gets_push_from_both() {
    let w = world(Budgets::default());
    let (ka, ca) = member([20; 16], 1, "period a", 1, true);
    let (kb, cb) = member([21; 16], 1, "period b", 1, true);
    let mut a = Client::connect(w.service.addr(), w.pin, ka, &refs(&ca)).unwrap();
    let mut b = Client::connect(w.service.addr(), w.pin, kb, &refs(&cb)).unwrap();
    let phone = send_key(3);
    let token = [7u8; 32];
    let (slot_a, slot_b) = ([1u8; 16], [2u8; 16]);
    let t0 = now_seq(0);
    let in_a = |seq, ch| S { slot: slot_a, challenge: ch, ..s(&phone, push::ENV_APNS, &token, seq) };
    let in_b = |seq| S { slot: slot_b, ..s(&phone, push::ENV_APNS, &token, seq) };
    assert_eq!(in_a(t0, None).send(&mut a, &body(1)).status, push::SENT);
    let ch = w.fake.challenge(&token);
    assert_eq!(in_a(t0 + 1, ch).send(&mut a, &body(2)).status, push::SENT);
    // Group B's registration is five minutes newer; A's sends still pass,
    // as many times as they come.
    assert_eq!(in_b(t0 + 300_000).send(&mut b, &body(3)).status, push::SENT);
    for i in 0..3 {
        assert_eq!(in_a(t0 + 1, ch).send(&mut a, &body(10 + i)).status, push::SENT, "A's copy {i}");
        assert_eq!(in_b(t0 + 300_000).send(&mut b, &body(20 + i)).status, push::SENT, "B's copy {i}");
    }
    // A registers again: A's old registration is stale, B untouched.
    assert_eq!(in_a(t0 + 600_000, None).send(&mut a, &body(30)).status, push::SENT);
    assert_eq!(in_a(t0 + 1, ch).send(&mut a, &body(31)).status, push::SENT_STALE);
    assert_eq!(in_b(t0 + 300_000).send(&mut b, &body(32)).status, push::SENT);
    w.service.stop();
}

#[test]
fn a_send_that_does_not_hold_is_refused_and_too_many_close_the_connection() {
    let w = world(Budgets::default());
    let (key, creds) = member([5; 16], 1, "period", 1, true);
    let mut c = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
    let phone = send_key(3);
    let token = [7u8; 32];
    // A signature over another seq, slot, token or env than the send's.
    let t0 = now_seq(0);
    for (env, slot, seq) in
        [(push::ENV_APNS, SLOT, t0 + 1), (push::ENV_APNS, [9; 16], t0), (push::ENV_APNS_SANDBOX, SLOT, t0)]
    {
        let (k, sig) = signed_by(&phone, env, &token, slot, c.face, seq, None);
        let r = c.send(push::Send {
            n: 0,
            token: &token,
            env: push::ENV_APNS,
            body: &body(7),
            ttl: None,
            key: k,
            sig: &sig,
            seq: t0,
            slot: SLOT,
            challenge: None,
            silent: false,
        });
        assert_eq!(r.unwrap().status, push::SENT_STALE);
    }
    // A send key of an algorithm the service does not take.
    let unknown = cbb_core::records::key::Key::new(77, vec![1; 40]);
    let r = c.send(push::Send {
        n: 0,
        token: &[9; 32],
        env: push::ENV_APNS,
        body: &body(8),
        ttl: None,
        key: unknown,
        sig: &[2; 64],
        seq: 1,
        slot: SLOT,
        challenge: None,
        silent: false,
    });
    assert_eq!(r.unwrap().status, push::SENT_KEY);
    assert_eq!(w.fake.bodies(), 0);
    // The eighth refusal is answered, and then the service closes the
    // connection.
    for _ in 0..4 {
        assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(9)[..100]).status, push::SENT_FAILED);
    }
    let (k, sig) = signed(&phone, push::ENV_APNS, &token, c.face, 1);
    let r = c.send(push::Send {
        n: 0,
        token: &token,
        env: push::ENV_APNS,
        body: &body(1),
        ttl: None,
        key: k,
        sig: &sig,
        seq: 2,
        slot: SLOT,
        challenge: None,
        silent: false,
    });
    assert!(r.is_err(), "the connection stayed open: {r:?}");
    w.service.stop();
}

#[test]
fn a_body_on_its_way_is_never_made_a_repeat() {
    // Every connection is of one payer here (the loopback address).
    let w = world(Budgets {
        unconfirmed: (3600.0, 100.0),
        unconfirmed_token: (3600.0, 100.0),
        at_platform: 2,
        ..Budgets::default()
    });
    let phone = send_key(3);
    let token = [7u8; 32];
    let t0 = now_seq(0);
    let (k1, c1) = member([5; 16], 1, "period", 1, true);
    let (k2, c2) = member([5; 16], 2, "period", 1, true);
    let addr = w.service.addr();
    let pin = w.pin;
    let before = w.fake.hold(1);
    let first = std::thread::spawn(move || {
        let mut c = Client::connect(addr, pin, k1, &refs(&c1)).unwrap();
        send(&mut c, &send_key(3), push::ENV_APNS, &[7u8; 32], t0, &body(1))
    });
    w.fake.wait_entered(before + 1);
    let mut c = Client::connect(addr, pin, k2, &refs(&c2)).unwrap();
    // While the first is with the platform: try again shortly.
    let r = send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(1));
    assert_eq!((r.status, r.retry_ms), (push::SENT_FAILED, Some(IN_FLIGHT_WAIT_MS)));
    w.fake.release();
    assert_eq!(first.join().unwrap().status, push::SENT);
    // Taken: now it is a repeat.
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(1)).status, push::SENT_REPEAT);
    // A platform that said later: the next try is sent, not a repeat.
    *w.fake.answer.lock().unwrap() = Some(Outcome::Later(Duration::from_secs(1)));
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(2)).status, push::SENT_FAILED);
    *w.fake.answer.lock().unwrap() = None;
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(2)).status, push::SENT);
    // A later expiry passes once; then it is a repeat.
    let short = S { ttl: Some(1), ..s(&phone, push::ENV_APNS, &token, t0) };
    let long = S { ttl: Some(4), ..s(&phone, push::ENV_APNS, &token, t0) };
    assert_eq!(short.send(&mut c, &body(3)).status, push::SENT);
    assert_eq!(long.send(&mut c, &body(3)).status, push::SENT);
    assert_eq!(long.send(&mut c, &body(3)).status, push::SENT_REPEAT);
    assert_eq!(short.send(&mut c, &body(3)).status, push::SENT_REPEAT);
    let got = w.fake.got.lock().unwrap();
    let last = got.iter().rev().take(2).map(|g| g.expires_s).collect::<Vec<_>>();
    assert!(last[0] > last[1] + 80_000, "{last:?}");
    drop(got);
    w.service.stop();
}

#[test]
fn a_gone_token_leaves_nothing_behind() {
    let w = world(Budgets::default());
    *w.fake.answer.lock().unwrap() = Some(Outcome::Gone);
    let (key, creds) = member([5; 16], 1, "period", 1, true);
    let mut c = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
    for i in 0..20u8 {
        assert_eq!(send(&mut c, &send_key(3), push::ENV_APNS, &[i; 32], now_seq(0), &body(i)).status, push::SENT_GONE);
    }
    let st = w.service.inner.lock();
    assert_eq!((st.bindings.len(), st.repeats.len()), (0, 0));
    drop(st);
    w.service.stop();
}

#[test]
fn an_ipv4_client_pays_as_its_own_address() {
    let a: IpAddr = "::ffff:198.51.100.7".parse().unwrap();
    let b: IpAddr = "::ffff:203.0.113.9".parse().unwrap();
    assert_eq!(payer_addr(a), "198.51.100.7".parse::<IpAddr>().unwrap());
    assert_ne!(payer_addr(a), payer_addr(b));
    assert_eq!(payer_addr("2001:db8:1:2:3:4:5:6".parse().unwrap()), "2001:db8:1:2::".parse::<IpAddr>().unwrap());
    // On a dual-stack listener the kernel hands an IPv4 client over as
    // ::ffff:a.b.c.d; its payer is the IPv4 address. Where the machine has
    // no IPv6 socket, there is nothing to check, unless CBB_TEST_IPV6=1
    // says the machine has one (CI and the bench).
    let skip = |why: &str| {
        assert!(std::env::var("CBB_TEST_IPV6").as_deref() != Ok("1"), "CBB_TEST_IPV6=1 is set, but {why}");
        eprintln!("an_ipv4_client_pays_as_its_own_address: skipped, {why}");
    };
    let Ok(l) = TcpListener::bind("[::]:0") else { return skip("no IPv6 socket") };
    let port = l.local_addr().unwrap().port();
    let Ok(_c) = TcpStream::connect(("127.0.0.1", port)) else { return skip("the IPv6 socket takes no IPv4 client") };
    let (_, from) = l.accept().unwrap();
    assert_eq!(payer_addr(from.ip()), "127.0.0.1".parse::<IpAddr>().unwrap(), "seen as {from}");
}

#[test]
fn the_bindings_outlive_a_restart() {
    let dir = std::env::temp_dir().join(format!("cbb-push-state-{}", cbb_core::certs::random_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let state = dir.join("push.state");
    let phone = send_key(3);
    let token = [7u8; 32];
    {
        let w = world_at(Budgets::default(), Some(state.clone()));
        let (key, creds) = member([6; 16], 1, "period", 1, true);
        let mut c = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
        let t0 = now_seq(0);
        assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(1)).status, push::SENT);
        assert_eq!(confirm(&w, &mut c, &phone, &token, t0 + 20, 2).status, push::SENT);
        // Journaled before it was answered: the files read it back now,
        // without a stop (a crash right after the answer keeps it).
        let l = saved::load(&state, false).unwrap();
        let b = &l.bindings.values().next().unwrap().0;
        assert!(b.confirmed() && b.slots[0].seq == t0 + 20, "{b:?}");
        w.service.stop();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&state).unwrap().permissions().mode() & 0o777, 0o600);
    }
    let w = world_at(Budgets::default(), Some(state.clone()));
    assert_eq!(w.service.bindings(), 1);
    let (key, creds) = member([6; 16], 1, "period", 1, true);
    let mut c = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
    let seq = saved::load(&state, false).unwrap().bindings.values().next().unwrap().0.slots[0].seq;
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, seq - 1, &body(3)).status, push::SENT_STALE);
    assert_eq!(send(&mut c, &send_key(4), push::ENV_APNS, &token, seq + 10, &body(4)).status, push::SENT_STALE);
    assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, seq, &body(5)).status, push::SENT);
    w.service.stop();
    let start = |state: &PathBuf, new_state: bool| {
        let keys = Keys::new().unwrap();
        Service::start(Config {
            listen: "127.0.0.1:0".parse().unwrap(),
            cert: keys.cert.clone(),
            key: keys.key.clone(),
            platforms: HashMap::new(),
            budgets: Budgets::default(),
            state: Some(state.clone()),
            new_state,
            log: Arc::new(|_| {}),
        })
    };
    // A state file that does not read stops the service from starting.
    std::fs::write(&state, b"something else").unwrap();
    assert!(start(&state, false).is_err());
    // A missing one too, unless this is the first start.
    std::fs::remove_file(&state).unwrap();
    let e = start(&state, false).err().unwrap();
    assert!(e.to_string().contains("-new-state"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_member_the_credentials_leave_out_or_an_old_or_other_period_is_refused() {
    let w = world(Budgets::default());
    let (key, creds) = member([2; 16], 1, "period", 5, false);
    let e = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).err().unwrap();
    assert!(e.to_string().contains("does not list this device"), "{e}");
    let (key, creds) = member([2; 16], 1, "period", 5, true);
    assert!(Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).is_ok());
    let (key, creds) = member([2; 16], 1, "period", 4, true);
    let e = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).err().unwrap();
    assert!(e.to_string().contains("older"), "{e}");
    let (key, creds) = member([2; 16], 1, "another period", 6, true);
    let e = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).err().unwrap();
    assert!(e.to_string().contains("another period key"), "{e}");
    // Only the hubs' credential: refused.
    let (key, creds) = member([3; 16], 1, "period", 1, true);
    let e = Client::connect(w.service.addr(), w.pin, key, &refs(&creds[..1])).err().unwrap();
    assert!(e.to_string().contains("needed"), "{e}");
    // A wrong pin: the TLS fails.
    let (key, creds) = member([3; 16], 1, "period", 1, true);
    assert!(Client::connect(w.service.addr(), [0; 32], key, &refs(&creds)).is_err());
    w.service.stop();
}

#[test]
fn the_budgets_hold_per_token_and_per_tag() {
    // The token's key is not confirmed: the group's unconfirmed budget.
    let w = world(Budgets {
        unconfirmed: (3600.0, 2.0),
        unconfirmed_token: (3600.0, 100.0),
        per_tag: (3600.0, 4.0),
        ..Budgets::default()
    });
    let (key, creds) = member([4; 16], 1, "period", 1, true);
    let mut c = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
    let phone = send_key(3);
    let t0 = now_seq(0);
    let status = |c: &mut Client, token: u8, b: u8| send(c, &phone, push::ENV_APNS, &[token; 32], t0, &body(b));
    assert_eq!(status(&mut c, 1, 1).status, push::SENT);
    assert_eq!(status(&mut c, 1, 2).status, push::SENT);
    let r = status(&mut c, 1, 3);
    assert_eq!(r.status, push::SENT_BUDGET);
    assert!(r.retry_ms.is_some());
    assert_eq!(status(&mut c, 2, 4).status, push::SENT);
    // The tag's burst of 4 is spent (the refused send took one).
    assert_eq!(status(&mut c, 3, 5).status, push::SENT_BUDGET);
    w.service.stop();
}

#[test]
fn one_address_brings_a_bounded_number_of_new_groups() {
    let w = world(Budgets::default());
    for i in 0..16u8 {
        let (key, creds) = member([100 + i; 16], 1, &format!("period {i}"), 1, true);
        Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap();
    }
    let (key, creds) = member([200; 16], 1, "period x", 1, true);
    let e = Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).err().unwrap();
    assert!(e.to_string().contains("too many groups"), "{e}");
    // A group already seen still says hello.
    let (key, creds) = member([100; 16], 1, "period 0", 1, true);
    assert!(Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).is_ok());
    assert_eq!(w.service.stats().0, 16);
    w.service.stop();
}

/// A fake HTTP/2 server for one request: reads the preface, the settings,
/// a request, and answers with `status` (indexed when 200, else a literal)
/// and the body.
fn fake_h2(status: u16, body: &'static [u8]) -> (SocketAddr, std::thread::JoinHandle<Vec<u8>>) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    let t = std::thread::spawn(move || {
        let (mut s, _) = l.accept().unwrap();
        let mut pre = [0u8; 24];
        s.read_exact(&mut pre).unwrap();
        // Our settings first, then read theirs and the request.
        s.write_all(&[0, 0, 0, 4, 0, 0, 0, 0, 0]).unwrap();
        let mut got = Vec::new();
        loop {
            let mut h = [0u8; 9];
            s.read_exact(&mut h).unwrap();
            let len = u32::from_be_bytes([0, h[0], h[1], h[2]]) as usize;
            let mut p = vec![0u8; len];
            s.read_exact(&mut p).unwrap();
            if h[3] == 1 {
                got.extend_from_slice(&p);
            }
            if h[3] == 0 && h[4] & 1 != 0 {
                break;
            }
        }
        let block: Vec<u8> = if status == 200 {
            vec![0x88]
        } else {
            let mut b = vec![0x08, 3];
            b.extend_from_slice(status.to_string().as_bytes());
            b
        };
        let end = if body.is_empty() { 0x5 } else { 0x4 };
        let mut out = vec![0, 0, block.len() as u8, 1, end, 0, 0, 0, 1];
        out.extend_from_slice(&block);
        if !body.is_empty() {
            out.extend_from_slice(&[0, 0, body.len() as u8, 0, 1, 0, 0, 0, 1]);
            out.extend_from_slice(body);
        }
        s.write_all(&out).unwrap();
        // Keep the socket open until the client reads the answer.
        let mut rest = [0u8; 64];
        let _ = s.read(&mut rest);
        got
    });
    (addr, t)
}

#[test]
fn the_http2_client_posts_and_reads_the_status_and_the_body() {
    for (status, body) in [(200u16, &b""[..]), (410, &br#"{"reason":"Unregistered"}"#[..])] {
        let (addr, t) = fake_h2(status, body);
        let s = TcpStream::connect(addr).unwrap();
        let mut c = h2::Conn::start(s).unwrap();
        let a = c.post("api.push.apple.com", "/3/device/00ff", &[("apns-topic", "tools.cbb")], b"{}").unwrap();
        assert_eq!(a.status, Some(status));
        assert_eq!(a.body, body);
        let block = t.join().unwrap();
        assert_eq!(block, h2::header_block("api.push.apple.com", "/3/device/00ff", &[("apns-topic", "tools.cbb")]));
        assert_eq!(apns::outcome(&a), if status == 200 { Outcome::Sent } else { Outcome::Gone });
    }
}

/// Against Apple's sandbox, without a provider token: Apple answers 403
/// with its reason, which shows the HTTP/2 client, its TLS and the
/// reading of an answer on the real server. Run by hand:
/// `CBB_PUSH_LIVE_ROOTS=/etc/ssl/certs/ca-certificates.crt cargo test -p cbb-member pushd::tests::live -- --ignored`.
#[test]
#[ignore = "reaches Apple's sandbox"]
fn live_apple_sandbox_answers_without_a_token() {
    use rustls::pki_types::pem::PemObject;
    let roots = std::env::var("CBB_PUSH_LIVE_ROOTS").unwrap_or("/etc/ssl/certs/ca-certificates.crt".into());
    let mut store = rustls::RootCertStore::empty();
    store.add_parsable_certificates(
        rustls::pki_types::CertificateDer::pem_file_iter(roots).unwrap().filter_map(|c| c.ok()),
    );
    let mut cfg = rustls::ClientConfig::builder_with_provider(Arc::new(cbb_core::tls::web::provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(store)
        .with_no_client_auth();
    cfg.alpn_protocols = vec![b"h2".to_vec()];
    let host = apns::SANDBOX;
    let tcp = std::net::ToSocketAddrs::to_socket_addrs(&(host, 443))
        .unwrap()
        .next()
        .map(TcpStream::connect)
        .unwrap()
        .unwrap();
    let conn =
        rustls::ClientConnection::new(Arc::new(cfg), rustls::pki_types::ServerName::try_from(host).unwrap()).unwrap();
    let mut tls = StreamOwned::new(conn, tcp);
    while tls.conn.is_handshaking() {
        tls.conn.complete_io(&mut tls.sock).unwrap();
    }
    assert_eq!(tls.conn.alpn_protocol(), Some(&b"h2"[..]));
    let mut c = h2::Conn::start(tls).unwrap();
    let path = format!("/3/device/{}", "00".repeat(32));
    let a = c
        .post(
            host,
            &path,
            &[("apns-topic", apns::TOPIC), ("apns-push-type", "alert")],
            apns::payload(&[0; 16], None).as_bytes(),
        )
        .unwrap();
    std::eprintln!("status {:?} body {}", a.status, String::from_utf8_lossy(&a.body));
    assert!(String::from_utf8_lossy(&a.body).contains("reason"));
    // A second request on the same connection.
    let a = c.post(host, &path, &[("apns-topic", apns::TOPIC)], b"{}").unwrap();
    assert!(String::from_utf8_lossy(&a.body).contains("reason"));
}

/// The test tool for a real phone (never in a release): it says hello to
/// a running cbb-push as a group of its own, seals an event or a "copy
/// waits" body to the phone's registration and sends it, so APNs, the
/// notification extension and `push_open` are tried on the device before
/// the member's sync sends real ones. The registration is the frame the
/// app's test row copies (Settings, with the launch argument
/// `-PushTestTools YES`). Run by hand:
/// `CBB_PUSH_LIVE_ADDR=host:8767 CBB_PUSH_LIVE_PIN=<base64> CBB_PUSH_LIVE_REG=<base64 frame>
/// [CBB_PUSH_LIVE_KIND=event|waits] cargo test -p cbb-member pushd::tests::live_push -- --ignored --nocapture`.
#[test]
#[ignore = "sends to a real phone through a running cbb-push"]
fn live_push_to_a_phone() {
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("set {k}"));
    let addr = std::net::ToSocketAddrs::to_socket_addrs(&env("CBB_PUSH_LIVE_ADDR")).unwrap().next().unwrap();
    let pin: [u8; 32] = STANDARD.decode(env("CBB_PUSH_LIVE_PIN")).unwrap().try_into().unwrap();
    let frame = STANDARD.decode(env("CBB_PUSH_LIVE_REG")).unwrap();
    let r = push::Registration::read(&frame::read(&frame, 1 << 16).unwrap().map).unwrap();
    let on = r.on.as_ref().expect("the registration has push off");
    let id: [u8; 16] = cbb_core::bytes::random_bytes();
    let body = match std::env::var("CBB_PUSH_LIVE_KIND").as_deref() {
        Ok("waits") => push::Body::Waits { id, origin: [1; 16] },
        _ => push::Body::Event { id, event: push::EVENT_JOINED, device: None, time_ms: Some(now_ms()) },
    };
    let sealed = push::seal(&on.key, r.seq, on.env, &body).unwrap();
    // The face the phone signed for (a debug build draws one per group).
    let tag = on.face;
    let (key, creds) = member(tag, 1, &format!("live {}", STANDARD.encode(tag)), 1, true);
    let mut c = Client::connect(addr, pin, key, &refs(&creds)).unwrap();
    let sent = c
        .send(push::Send {
            n: 0,
            token: &on.token,
            env: on.env,
            body: &sealed,
            ttl: Some(2),
            key: on.send_key.clone(),
            sig: &on.send_sig,
            seq: r.seq,
            slot: on.slot,
            challenge: on.challenge,
            silent: false,
        })
        .unwrap();
    std::eprintln!("status {} retry {:?}", sent.status, sent.retry_ms);
    assert_eq!(sent.status, push::SENT);
}

// ------------------------------------------------------------ the sender

use crate::pusher::{self, Face, Faces, Role, Saved};
use cbb_core::records::key::{DeviceId, GroupId};

struct OneFace {
    addr: SocketAddr,
    pin: [u8; 32],
    tag: [u8; 16],
}

impl Faces for OneFace {
    fn faces(&self, _: &GroupId) -> Vec<Face> {
        let (key, credentials) = member(self.tag, 1, "period", 1, true);
        vec![Face { addr: self.addr, pin: self.pin, key, credentials, tag: self.tag, expires_ms: u64::MAX }]
    }
}

#[derive(Default)]
struct Kept(Mutex<Vec<(DeviceId, bool)>>);

impl Saved for Kept {
    fn save(&self, _: &GroupId, d: &DeviceId, r: Option<&push::Registration>) {
        self.0.lock().unwrap().push((*d, r.is_some()));
    }
}

/// The phone's registration frame under the face `[face; 16]`, signed
/// with its send key `send_key(1)`.
fn registration(face: u8, seq: u64, kinds: u64, key: [u8; 32]) -> Vec<u8> {
    registration_in(SLOT, [face; 16], seq, kinds, key)
}

fn registration_in(slot: [u8; 16], face: [u8; 16], seq: u64, kinds: u64, key: [u8; 32]) -> Vec<u8> {
    let token = vec![5; 32];
    let (send_key, send_sig) = signed_by(&send_key(1), push::ENV_APNS, &token, slot, face, seq, None);
    push::Registration {
        seq,
        kinds,
        on: (kinds != 0).then(|| push::On {
            token,
            env: push::ENV_APNS,
            key: zeroize::Zeroizing::new(key),
            send_key,
            send_sig,
            slot,
            face,
            challenge: None,
        }),
    }
    .write()
    .unwrap()
}

fn read_reg(f: &[u8]) -> Value<'_> {
    frame::read(f, 1 << 16).unwrap().map
}

fn wait_for(what: impl Fn() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until {
        if what() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn sender(w: &World, tag: u8) -> (pusher::Sender, Arc<Kept>) {
    let kept = Arc::new(Kept::default());
    let faces = Arc::new(OneFace { addr: w.service.addr(), pin: w.pin, tag: [tag; 16] });
    (pusher::Sender::start(faces, kept.clone(), Vec::new(), Arc::new(|_| {})), kept)
}

const PHONE: u64 = cbb_core::records::body::ROLE_PHONE;

#[test]
fn the_sender_wakes_a_phone_once_and_never_one_that_is_connected() {
    let w = world(Budgets::default());
    let (s, kept) = sender(&w, 50);
    let (g, phone, laptop) = (DeviceId([1; 16]), DeviceId([2; 16]), DeviceId([3; 16]));
    let pk = [8u8; 32];
    let t0 = now_seq(0);
    let f = registration(50, t0, push::KIND_COPIES | push::KIND_EVENTS, pk);
    s.registration(&g, &phone, PHONE, &read_reg(&f));
    assert_eq!(s.held(), 1);
    assert_eq!(kept.0.lock().unwrap().as_slice(), &[(phone, true)]);
    // A copy this laptop made: the phone gets the hint that it waits; the
    // laptop, a reader without a registration, nothing.
    let id = [9u8; 16];
    let waits = |_: &DeviceId| Some(push::Body::Waits { id, origin: [3; 16] });
    s.copy(&g, Role::Origin, &[phone, laptop], None, &waits);
    assert!(wait_for(|| w.fake.bodies() == 1), "nothing sent");
    let g0 = w.fake.got.lock().unwrap()[0].clone();
    assert_eq!((g0.env, g0.token, g0.body), (push::ENV_APNS, vec![5; 32], Some(push::MAX_BODY)));
    // A hub received the same copy and made the same body: the service
    // drops the repeat (its answer read, nothing reached the platform).
    let done = s.handled();
    s.copy(&g, Role::Hub, &[phone], None, &waits);
    s.wait_handled(done + 1);
    assert_eq!(w.fake.bodies(), 1);
    // The phone's app is open: nothing goes, and a body queued before it
    // connected is dropped.
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    s.connected(&phone);
    assert_eq!(s.waiting(), 0);
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    assert_eq!(s.waiting(), 0);
    s.left(&phone);
    // Neither origin nor hub: nothing. A copy not sealed to the phone:
    // nothing either.
    s.copy(&g, Role::Neither, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    s.copy(&g, Role::Origin, &[phone], None, &|_| None);
    assert_eq!(s.waiting(), 0);
    // An event: the phone hears of a removal.
    s.event(&g, None, &[13; 16], push::EVENT_REMOVED, Some(laptop), true, Some(1));
    assert!(wait_for(|| w.fake.bodies() == 2));
    // A device that does not send events sends none.
    s.event(&g, None, &[14; 16], push::EVENT_REMOVED, Some(laptop), false, Some(1));
    assert_eq!(s.waiting(), 0);
    // An older registration changes nothing; push off drops it.
    s.registration(&g, &phone, PHONE, &read_reg(&registration(50, t0, 0, pk)));
    assert_eq!(s.held(), 1);
    s.registration(&g, &phone, PHONE, &read_reg(&registration(50, t0 + 1, 0, pk)));
    assert_eq!(s.held(), 0);
    assert_eq!(kept.0.lock().unwrap().last(), Some(&(phone, false)));
    s.stop();
    w.service.stop();
}

#[test]
fn every_device_but_a_light_one_registers_and_only_for_the_kinds_it_asks() {
    use cbb_core::records::body::{ROLE_LEAF, ROLE_MEMBER};
    let w = world(Budgets::default());
    let (s, _) = sender(&w, 52);
    let (g, phone) = (DeviceId([1; 16]), DeviceId([2; 16]));
    let f = registration(52, 1, push::KIND_EVENTS, [8; 32]);
    s.registration(&g, &phone, ROLE_LEAF, &read_reg(&f));
    assert_eq!(s.held(), 0, "a light device registered");
    s.registration(&g, &phone, ROLE_MEMBER, &read_reg(&f));
    assert_eq!(s.held(), 1);
    // It asked for events only: a copy wakes nothing, an event does.
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    assert_eq!(s.waiting(), 0);
    s.event(&g, None, &[1; 16], push::EVENT_JOINED, None, true, Some(5));
    assert_eq!(s.waiting(), 1);
    // A newer registration drops what waited under the older one.
    s.registration(&g, &phone, ROLE_MEMBER, &read_reg(&registration(52, 2, push::KIND_COPIES, [9; 32])));
    assert_eq!(s.waiting(), 0);
    s.event(&g, None, &[2; 16], push::EVENT_JOINED, None, true, Some(5));
    assert_eq!(s.waiting(), 0);
    // A message that is not a registration changes nothing.
    s.registration(&g, &phone, ROLE_MEMBER, &Value::Map(vec![]));
    assert_eq!(s.held(), 1);
    s.stop();
    w.service.stop();
}

#[test]
fn a_removed_or_frozen_device_is_forgotten() {
    let w = world(Budgets::default());
    let (s, kept) = sender(&w, 53);
    let (g, other, phone) = (DeviceId([1; 16]), DeviceId([9; 16]), DeviceId([2; 16]));
    s.registration(&g, &phone, PHONE, &read_reg(&registration(53, 1, push::KIND_COPIES, [8; 32])));
    s.registration(&other, &phone, PHONE, &read_reg(&registration(53, 1, push::KIND_COPIES, [8; 32])));
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    assert_eq!((s.held(), s.waiting()), (2, 1));
    s.forget(&g, &phone);
    assert_eq!((s.held(), s.waiting()), (1, 0), "only the group's registration goes");
    assert_eq!(kept.0.lock().unwrap().last(), Some(&(phone, false)));
    s.stop();
    w.service.stop();
}

#[test]
fn the_sender_drops_a_send_the_service_finds_stale() {
    let w = world(Budgets::default());
    let (s, _) = sender(&w, 54);
    let (g, phone) = (DeviceId([1; 16]), DeviceId([2; 16]));
    // A registration whose signature is over another seq than its own.
    let token = vec![5; 32];
    let (send_key, send_sig) = signed(&send_key(1), push::ENV_APNS, &token, [54; 16], 2);
    let r = push::Registration {
        seq: 3,
        kinds: push::KIND_COPIES,
        on: Some(push::On {
            token,
            env: push::ENV_APNS,
            key: zeroize::Zeroizing::new([8; 32]),
            send_key,
            send_sig,
            slot: SLOT,
            face: [54; 16],
            challenge: None,
        }),
    };
    s.registration(&g, &phone, PHONE, &read_reg(&r.write().unwrap()));
    let done = s.handled();
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    assert_eq!(s.waiting(), 1);
    // The service answered (its tag is held) and the job did not come back.
    s.wait_handled(done + 1);
    assert_eq!(w.service.stats().0, 1);
    assert_eq!(s.waiting(), 0);
    assert!(w.fake.got.lock().unwrap().is_empty());
    assert_eq!(s.held(), 1, "the registration is kept");
    // The phone is asked to register again, once, when it next connects.
    let renew = s.renewals(&phone);
    assert_eq!(renew.len(), 1);
    assert_eq!(renew[0].0, g);
    let m = frame::read(&renew[0].1, 1 << 16).unwrap();
    assert_eq!(push::read_renew(&m.map), Ok((SLOT, false)));
    assert!(s.renewals(&phone).is_empty());
    s.stop();
    w.service.stop();
}

#[test]
fn the_sender_drops_a_token_the_platform_says_is_gone() {
    let w = world(Budgets::default());
    *w.fake.answer.lock().unwrap() = Some(Outcome::Gone);
    let kept = Arc::new(Kept::default());
    let faces = Arc::new(OneFace { addr: w.service.addr(), pin: w.pin, tag: [51; 16] });
    let (g, phone) = (DeviceId([1; 16]), DeviceId([2; 16]));
    let loaded = push::Registration::read(&read_reg(&registration(51, now_seq(0), 1, [7; 32]))).unwrap();
    let s = pusher::Sender::start(faces, kept.clone(), vec![(g, phone, loaded)], Arc::new(|_| {}));
    assert_eq!(s.held(), 1, "the saved registration is back after a restart");
    s.copy(&g, Role::Origin, &[phone], Some(1), &|_| Some(push::Body::Unknown(9)));
    assert!(wait_for(|| s.held() == 0), "the gone token is still held");
    assert_eq!(kept.0.lock().unwrap().last(), Some(&(phone, false)));
    s.stop();
    w.service.stop();
}

fn conn(w: &World, tag: u8, secret: u8) -> Client {
    let (key, creds) = member([tag; 16], secret, &format!("period {tag}"), 1, true);
    Client::connect(w.service.addr(), w.pin, key, &refs(&creds)).unwrap()
}

/// The first 8 bytes of the hash of k's encoding: the hint a challenge
/// for k carries.
fn hint_of(k: &ServerKey) -> [u8; 8] {
    let key = cbb_core::records::key::Key::es256(cbb_core::identity::ExternalKey::public(k));
    key.hash().0[..8].try_into().unwrap()
}

/// The last challenge the platform carried to token for the key of h.
fn challenge_for(w: &World, token: &[u8], h: [u8; 8]) -> Option<[u8; 16]> {
    let got = w.fake.got.lock().unwrap();
    got.iter().rev().filter(|g| g.token == token).filter_map(|g| g.challenge).find(|c| c.key == h).map(|c| c.value)
}

fn confirmed(w: &World, token: &[u8]) -> Option<bool> {
    let tok = w.service.inner.keyed(b"token", &push::ENV_APNS.to_be_bytes(), token);
    w.service.inner.lock().bindings.get(&tok).map(Binding::confirmed)
}

/// Whoever knows a token and holds a group of its own cannot hold the
/// phone's confirmation off: challenges are not kept, so no number of
/// other keys pushes the phone's out, and its sends spend its own group's
/// budget toward the token, not the phone's.
#[test]
fn other_keys_never_hold_off_the_phones_confirmation() {
    let w = world(Budgets::default());
    let mut home = conn(&w, 1, 1);
    let mut other = conn(&w, 2, 2);
    let (phone, token) = (send_key(3), [7u8; 32]);
    let t0 = now_seq(0);
    assert_eq!(send(&mut home, &phone, push::ENV_APNS, &token, t0, &body(1)).status, push::SENT);
    let ch = challenge_for(&w, &token, hint_of(&phone)).unwrap();
    // Twenty sends under twenty keys of the other's own, from its group.
    let mut passed = 0;
    for i in 0..20u8 {
        let r = send(&mut other, &send_key(100 + i), push::ENV_APNS, &token, t0, &body(50 + i));
        passed += usize::from(r.status == push::SENT);
    }
    // Its group's own small rate toward an unconfirmed token: the burst.
    assert_eq!(passed, Budgets::default().unconfirmed.1 as usize);
    let r = S { challenge: Some(ch), ..s(&phone, push::ENV_APNS, &token, t0 + 1) }.send(&mut home, &body(2));
    assert_eq!(r.status, push::SENT);
    assert_eq!(confirmed(&w, &token), Some(true));
    // From now the other's keys get stale, and the phone's group sends.
    assert_eq!(send(&mut other, &send_key(99), push::ENV_APNS, &token, t0, &body(90)).status, push::SENT_STALE);
    assert_eq!(send(&mut home, &phone, push::ENV_APNS, &token, t0 + 1, &body(3)).status, push::SENT);
    w.service.stop();
}

/// While no key is confirmed, every group together may send the token a
/// bounded number of bodies. Past that a group that sent nothing lately
/// (the phone's, which sends seldom) still sends one body; a group that
/// keeps sending gets its challenge alone, so the phone still confirms.
#[test]
fn one_ceiling_for_every_unconfirmed_group_and_the_challenge_still_goes() {
    let w = world(Budgets { unconfirmed_token: (1.0, 3.0), ..Budgets::default() });
    let token = [7u8; 32];
    let t0 = now_seq(0);
    let mut others: Vec<Client> = (0..3u8).map(|g| conn(&w, 10 + g, 10 + g)).collect();
    for (g, c) in others.iter_mut().enumerate() {
        let g = g as u8;
        assert_eq!(send(c, &send_key(40 + g), push::ENV_APNS, &token, t0, &body(g)).status, push::SENT);
    }
    // The ceiling is spent: those groups' next sends find it so.
    let r = send(&mut others[0], &send_key(40), push::ENV_APNS, &token, t0, &body(20));
    assert_eq!(r.status, push::SENT_BUDGET);
    // A fourth group, the phone's, sent nothing lately: its body goes.
    let mut home = conn(&w, 1, 1);
    let phone = send_key(3);
    let bodies = w.fake.bodies();
    assert_eq!(send(&mut home, &phone, push::ENV_APNS, &token, t0, &body(9)).status, push::SENT);
    assert_eq!(w.fake.bodies(), bodies + 1, "the quiet group's body reached the phone");
    // Its next, at once: no body, its challenge alone.
    let r = send(&mut home, &phone, push::ENV_APNS, &token, t0, &body(10));
    assert_eq!(r.status, push::SENT_BUDGET);
    assert!(r.retry_ms.is_some());
    let last = w.fake.got.lock().unwrap().last().cloned().unwrap();
    assert!(last.body.is_none() && last.challenge.is_some_and(|c| c.key == hint_of(&phone)));
    // The phone answers it: confirmed, and its group's send goes.
    let ch = challenge_for(&w, &token, hint_of(&phone)).unwrap();
    let r = S { challenge: Some(ch), ..s(&phone, push::ENV_APNS, &token, t0 + 1) }.send(&mut home, &body(11));
    assert_eq!(r.status, push::SENT);
    assert_eq!(confirmed(&w, &token), Some(true));
    w.service.stop();
}

/// A registration's signature names its group's face: the same bytes sent
/// from a group of someone else's making do not hold, however many such
/// groups there are.
#[test]
fn a_registration_holds_only_on_its_own_groups_connection() {
    let w = world(Budgets::default());
    let mut home = conn(&w, 1, 1);
    let (phone, token) = (send_key(3), [7u8; 32]);
    let t0 = now_seq(0);
    send(&mut home, &phone, push::ENV_APNS, &token, t0, &body(1));
    assert_eq!(confirm(&w, &mut home, &phone, &token, t0 + 1, 2).status, push::SENT);
    let bodies = w.fake.bodies();
    // The phone's registration (signed for the home group's face) from
    // eight groups of a holder's own making: each send is refused.
    for g in 0..8u8 {
        let mut made_up = conn(&w, 100 + g, 100 + g);
        let r =
            S { face: Some([1; 16]), ..s(&phone, push::ENV_APNS, &token, t0 + 1) }.send(&mut made_up, &body(50 + g));
        assert_eq!(r.status, push::SENT_STALE, "group {g}");
    }
    assert_eq!(w.fake.bodies(), bodies, "nothing reached the phone from them");
    // On the local network it still goes.
    assert_eq!(send(&mut home, &phone, push::ENV_APNS, &token, t0 + 1, &body(3)).status, push::SENT);
    w.service.stop();
}

/// Under the confirmed key each group has its rate, and every group
/// together one ceiling toward the token.
#[test]
fn one_ceiling_for_every_group_under_the_confirmed_key() {
    let w = world(Budgets { per_token: (3600.0, 30.0), per_token_all: (1.0, 6.0), ..Budgets::default() });
    let (phone, token) = (send_key(3), [7u8; 32]);
    let t0 = now_seq(0);
    let mut groups: Vec<Client> = (1..=3u8).map(|g| conn(&w, g, g)).collect();
    send(&mut groups[0], &phone, push::ENV_APNS, &token, t0, &body(1));
    confirm(&w, &mut groups[0], &phone, &token, t0 + 1, 2);
    // The phone in three groups, a slot each; five more bodies each.
    let mut sent = 0;
    for (i, c) in groups.iter_mut().enumerate() {
        for b in 0..5u8 {
            let r = S { slot: [10 + i as u8; 16], ..s(&phone, push::ENV_APNS, &token, t0 + 2) }
                .send(c, &body(10 * (i as u8 + 1) + b));
            sent += usize::from(r.status == push::SENT);
        }
    }
    // Six in the burst, the confirming one among them.
    assert_eq!(sent, 5);
    w.service.stop();
}

/// The platform says gone once: the binding is dropped, and a registration
/// of the token's earlier key over a challenge of its first life confirms
/// nothing in the binding made again.
#[test]
fn a_binding_made_again_takes_no_challenge_of_its_first_life() {
    let w = world(Budgets::default());
    let mut home = conn(&w, 1, 1);
    let (old, phone, token) = (send_key(2), send_key(3), [7u8; 32]);
    let t0 = now_seq(0);
    send(&mut home, &old, push::ENV_APNS, &token, t0, &body(1));
    let first = challenge_for(&w, &token, hint_of(&old)).unwrap();
    assert_eq!(
        S { challenge: Some(first), ..s(&old, push::ENV_APNS, &token, t0 + 1) }.send(&mut home, &body(2)).status,
        push::SENT
    );
    // The phone reinstalls: its new key takes the binding.
    assert_eq!(send(&mut home, &phone, push::ENV_APNS, &token, t0 + 2, &body(3)).status, push::SENT_STALE);
    confirm(&w, &mut home, &phone, &token, t0 + 3, 4);
    // Wait a second, so the clock moves past the first life's generations.
    std::thread::sleep(Duration::from_millis(1100));
    *w.fake.answer.lock().unwrap() = Some(Outcome::Gone);
    assert_eq!(send(&mut home, &phone, push::ENV_APNS, &token, t0 + 3, &body(5)).status, push::SENT_GONE);
    *w.fake.answer.lock().unwrap() = None;
    assert_eq!(confirmed(&w, &token), None);
    // The old key's registration over its first challenge: it passes as any
    // unconfirmed send does, and confirms nothing.
    let r = S { challenge: Some(first), ..s(&old, push::ENV_APNS, &token, t0 + 4) }.send(&mut home, &body(6));
    assert_eq!(r.status, push::SENT);
    assert_eq!(confirmed(&w, &token), Some(false));
    w.service.stop();
}

/// Once a key is confirmed, a stranger's asks spend its own group's
/// budget for challenges: the phone's new key for the same token still
/// gets its challenge.
#[test]
fn a_strangers_asks_do_not_spend_the_phones_challenges() {
    let w = world(Budgets::default());
    let mut home = conn(&w, 1, 1);
    let mut other = conn(&w, 2, 2);
    let (phone, token) = (send_key(3), [7u8; 32]);
    let t0 = now_seq(0);
    send(&mut home, &phone, push::ENV_APNS, &token, t0, &body(1));
    confirm(&w, &mut home, &phone, &token, t0 + 1, 2);
    // Six asks (a connection is closed after eight refusals): past its
    // group's burst of challenges, the rest find its budget spent.
    for i in 0..6u8 {
        assert_eq!(
            send(&mut other, &send_key(100 + i), push::ENV_APNS, &token, t0, &body(50 + i)).status,
            push::SENT_STALE
        );
    }
    let new = send_key(4);
    assert_eq!(send(&mut home, &new, push::ENV_APNS, &token, t0 + 2, &body(3)).status, push::SENT_STALE);
    let ch = challenge_for(&w, &token, hint_of(&new)).expect("the phone's new key got its challenge");
    let r = S { challenge: Some(ch), ..s(&new, push::ENV_APNS, &token, t0 + 3) }.send(&mut home, &body(4));
    assert_eq!(r.status, push::SENT);
    w.service.stop();
}

/// Two sends to one token at once: each is judged again over the binding
/// as it is when the platform answered, so the higher number stays and an
/// older registration stays stale.
#[test]
fn two_sends_at_once_keep_the_higher_number() {
    let w = world(Budgets { at_platform: 2, ..Budgets::default() });
    let mut a = conn(&w, 1, 1);
    let mut b = conn(&w, 1, 2);
    let (phone, token) = (send_key(3), [7u8; 32]);
    let (slot_a, slot_b) = ([1u8; 16], [2u8; 16]);
    let t0 = now_seq(0);
    send(&mut a, &phone, push::ENV_APNS, &token, t0, &body(1));
    confirm(&w, &mut a, &phone, &token, t0 + 1, 2);
    // Both with the platform at once: a first, then b while a is held.
    let before = w.fake.hold(2);
    let (ra, rb) = std::thread::scope(|sc| {
        let ha = sc.spawn(|| S { slot: slot_a, ..s(&phone, push::ENV_APNS, &token, t0 + 10) }.send(&mut a, &body(3)));
        w.fake.wait_entered(before + 1);
        let hb = sc.spawn(|| S { slot: slot_b, ..s(&phone, push::ENV_APNS, &token, t0 + 20) }.send(&mut b, &body(4)));
        w.fake.wait_entered(before + 2);
        w.fake.release();
        (ha.join().unwrap(), hb.join().unwrap())
    });
    assert_eq!((ra.status, rb.status), (push::SENT, push::SENT));
    let tok = w.service.inner.keyed(b"token", &push::ENV_APNS.to_be_bytes(), &token);
    let mut seqs: Vec<(u8, u64)> =
        w.service.inner.lock().bindings.get(&tok).unwrap().slots.iter().map(|s| (s.slot[0], s.seq - t0)).collect();
    seqs.sort();
    assert_eq!(seqs, [(1, 10), (2, 20)]);
    let r = S { slot: slot_a, ..s(&phone, push::ENV_APNS, &token, t0 + 1) }.send(&mut a, &body(5));
    assert_eq!(r.status, push::SENT_STALE);
    w.service.stop();
}

/// A payer has one send with the platform at a time: another of its sends
/// meanwhile, to any token from any group, is told to wait, and passes once
/// the first is back.
#[test]
fn a_payer_has_one_send_with_the_platform_at_a_time() {
    let w = world(Budgets::default());
    let mut a = conn(&w, 1, 1);
    let mut b = conn(&w, 2, 2);
    let t0 = now_seq(0);
    let before = w.fake.hold(1);
    std::thread::scope(|sc| {
        let held = sc.spawn(|| send(&mut a, &send_key(3), push::ENV_APNS, &[7u8; 32], t0, &body(1)).status);
        w.fake.wait_entered(before + 1);
        let r = send(&mut b, &send_key(4), push::ENV_APNS, &[8u8; 32], t0, &body(2));
        assert_eq!((r.status, r.retry_ms), (push::SENT_BUDGET, Some(IN_FLIGHT_WAIT_MS)));
        w.fake.release();
        assert_eq!(held.join().unwrap(), push::SENT);
    });
    assert_eq!(send(&mut b, &send_key(4), push::ENV_APNS, &[8u8; 32], t0, &body(2)).status, push::SENT);
    assert!(w.service.inner.lock().sending.is_empty(), "the payer's turn was let go");
    w.service.stop();
}

/// A journal write that fails part-way: the send is answered `failed`
/// with a wait, never `sent`; the file is cut back, so the changes after
/// it read back at the next start, and the snapshot keeps the one that
/// failed.
#[test]
fn a_journal_write_that_fails_is_not_answered_sent() {
    let dir = std::env::temp_dir().join(format!("cbb-push-torn-{}", cbb_core::certs::random_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let state = dir.join("push.state");
    let w = world_at(Budgets::default(), Some(state.clone()));
    let mut c = conn(&w, 1, 1);
    let t0 = now_seq(0);
    assert_eq!(send(&mut c, &send_key(3), push::ENV_APNS, &[1; 32], t0, &body(1)).status, push::SENT);
    w.service.inner.lock().journal.as_mut().unwrap().tear_at = Some(30);
    let r = send(&mut c, &send_key(3), push::ENV_APNS, &[2; 32], t0, &body(2));
    assert_eq!((r.status, r.retry_ms), (push::SENT_FAILED, Some(JOURNAL_WAIT_MS)));
    w.service.inner.lock().journal.as_mut().unwrap().tear_at = None;
    assert_eq!(send(&mut c, &send_key(3), push::ENV_APNS, &[3; 32], t0, &body(3)).status, push::SENT);
    // A crash now: the journal reads, with every change answered `sent`.
    let l = saved::load(&state, false).unwrap();
    assert_eq!(l.bindings.len(), 2);
    // A stop writes the snapshot, which keeps the one whose journal write
    // failed too.
    w.service.stop();
    assert_eq!(saved::load(&state, false).unwrap().bindings.len(), 3);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Rule S-1 at a member: the service answers a number more than a day
/// past its clock `ahead`; the sender asks the phone with `push-renew`'s
/// `ahead`, and takes the phone's next registration in that group whatever
/// its number, once, and only from that phone.
#[test]
fn after_ahead_the_sender_takes_the_phones_next_registration_once() {
    let w = world(Budgets::default());
    let (s, _) = sender(&w, 55);
    let (g, phone, other) = (DeviceId([1; 16]), DeviceId([2; 16]), DeviceId([3; 16]));
    let t0 = now_seq(0);
    let ahead = t0 + 3 * push::MAX_SEQ_AHEAD_MS;
    s.registration(&g, &phone, PHONE, &read_reg(&registration(55, ahead, push::KIND_COPIES, [8; 32])));
    s.registration(&g, &other, PHONE, &read_reg(&registration(55, ahead, push::KIND_COPIES, [8; 32])));
    let done = s.handled();
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    // The answer is read after the job leaves the queue: done with it.
    s.wait_handled(done + 1);
    assert_eq!((w.service.stats().0, s.waiting()), (1, 0));
    assert!(w.fake.got.lock().unwrap().is_empty());
    // Before the renewal is given, a lower number is not taken.
    s.registration(&g, &phone, PHONE, &read_reg(&registration(55, t0, push::KIND_COPIES, [9; 32])));
    assert!(s.needs_face(&g, &[55; 16]));
    let renew = s.renewals(&phone);
    assert_eq!(renew.len(), 1);
    let m = frame::read(&renew[0].1, 1 << 16).unwrap();
    assert_eq!(push::read_renew(&m.map), Ok((SLOT, true)));
    // Another phone's lower registration is still not taken.
    s.registration(&g, &other, PHONE, &read_reg(&registration(55, t0, push::KIND_COPIES, [9; 32])));
    // The phone's next, numbered by its clock: taken, and it sends.
    s.registration(&g, &phone, PHONE, &read_reg(&registration(55, t0, push::KIND_COPIES, [10; 32])));
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(10)));
    assert!(wait_for(|| w.fake.bodies() == 1), "the registration after ahead was not taken");
    // Once: a lower one after it is not taken.
    s.registration(&g, &phone, PHONE, &read_reg(&registration(55, t0 - 10, push::KIND_COPIES, [11; 32])));
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(11)));
    assert!(wait_for(|| w.fake.bodies() == 2), "the held registration stopped sending");
    let last = w.fake.got.lock().unwrap().last().cloned().unwrap();
    assert_eq!(last.body, Some(push::MAX_BODY));
    s.stop();
    w.service.stop();
}

/// The current face and the previous one, whose expiry a test moves.
struct TwoFaces {
    addr: SocketAddr,
    pin: [u8; 32],
    current: [u8; 16],
    previous: [u8; 16],
    previous_expires: Mutex<u64>,
}

impl Faces for TwoFaces {
    fn faces(&self, _: &GroupId) -> Vec<Face> {
        let face = |tag: [u8; 16], expires_ms| {
            let (key, credentials) = member(tag, 1, &format!("period {}", tag[0]), 1, true);
            Face { addr: self.addr, pin: self.pin, key, credentials, tag, expires_ms }
        };
        vec![face(self.current, u64::MAX), face(self.previous, *self.previous_expires.lock().unwrap())]
    }
}

/// A removal starts a new period. A member keeps the previous face for
/// push only: a send to a remaining phone under it wakes the phone, which
/// registers under the new face; the removed device's registration is
/// dropped and nothing goes to it; once the previous face expires, nothing
/// goes under it and the phone is asked to register again.
#[test]
fn the_previous_face_serves_push_only_until_the_phone_registers_again() {
    let w = world(Budgets::default());
    let faces = Arc::new(TwoFaces {
        addr: w.service.addr(),
        pin: w.pin,
        current: [61; 16],
        previous: [60; 16],
        previous_expires: Mutex::new(u64::MAX),
    });
    let kept = Arc::new(Kept::default());
    let s = pusher::Sender::start(faces.clone(), kept, Vec::new(), Arc::new(|_| {}));
    let (g, phone, removed) = (DeviceId([1; 16]), DeviceId([2; 16]), DeviceId([3; 16]));
    let t0 = now_seq(0);
    // Both registered in the previous period.
    s.registration(&g, &phone, PHONE, &read_reg(&registration(60, t0, push::KIND_EVENTS, [8; 32])));
    s.registration(&g, &removed, PHONE, &read_reg(&registration_in([2; 16], [60; 16], t0, push::KIND_EVENTS, [7; 32])));
    // The removal: its registration goes, and the event wakes the phone
    // under the previous face.
    s.forget(&g, &removed);
    s.event(&g, None, &[1; 16], push::EVENT_REMOVED, Some(removed), true, Some(5));
    assert!(wait_for(|| w.fake.bodies() == 1), "the remaining phone was not woken");
    assert_eq!(w.fake.got.lock().unwrap().len(), 1, "something went to the removed device");
    assert!(s.needs_face(&g, &[60; 16]));
    // The phone registers under the new face: the previous one is needed
    // no more, and sends go under the new one.
    s.registration(&g, &phone, PHONE, &read_reg(&registration(61, t0 + 1, push::KIND_EVENTS, [9; 32])));
    assert!(!s.needs_face(&g, &[60; 16]));
    s.event(&g, None, &[2; 16], push::EVENT_JOINED, None, true, Some(6));
    assert!(wait_for(|| w.fake.bodies() == 2));
    // A phone still on the previous face once it expired: nothing goes,
    // and it is asked to register again.
    let late = DeviceId([4; 16]);
    s.registration(&g, &late, PHONE, &read_reg(&registration_in([3; 16], [60; 16], t0, push::KIND_EVENTS, [6; 32])));
    *faces.previous_expires.lock().unwrap() = 1;
    let done = s.handled();
    s.event(&g, None, &[3; 16], push::EVENT_JOINED, None, true, Some(7));
    // A body for each phone: the one on the current face sent, the late
    // one's dropped for its face.
    s.wait_handled(done + 2);
    assert_eq!(s.waiting(), 0);
    assert_eq!(w.fake.bodies(), 3, "only the phone on the current face got the event");
    let renew = s.renewals(&late);
    assert_eq!(renew.len(), 1);
    s.stop();
    w.service.stop();
}

/// A challenge and the binding filed for it are of one generation, however
/// long the platform takes: the phone's first registration over its first
/// challenge confirms its key even when a second passed in between.
#[test]
fn the_first_challenge_confirms_however_slow_the_platform() {
    let w = world(Budgets::default());
    let mut c = conn(&w, 1, 1);
    let phone = send_key(3);
    let t0 = now_seq(0);
    for i in 0..3u8 {
        let token = [60 + i; 32];
        // Answer after a second boundary, whenever the send began.
        *w.fake.delay.lock().unwrap() = Duration::from_millis(1100);
        assert_eq!(send(&mut c, &phone, push::ENV_APNS, &token, t0, &body(i)).status, push::SENT);
        *w.fake.delay.lock().unwrap() = Duration::ZERO;
        let ch = challenge_for(&w, &token, hint_of(&phone)).expect("a challenge went with the body");
        let r = S { challenge: Some(ch), ..s(&phone, push::ENV_APNS, &token, t0 + 1) }.send(&mut c, &body(10 + i));
        assert_eq!(r.status, push::SENT);
        assert_eq!(confirmed(&w, &token), Some(true), "token {i}: the first challenge confirmed nothing");
    }
    w.service.stop();
}

/// Two first sends to one new token, from two groups of the phone under its
/// one send key, begun on two sides of a second boundary and both on their
/// way at once: both challenges are of the generation the binding gets, so
/// the one the phone kept last confirms.
#[test]
fn two_first_sends_in_flight_together_carry_one_generation() {
    let w = world(Budgets { at_platform: 2, ..Budgets::default() });
    let phone = send_key(3);
    let t0 = now_seq(0);
    let token = [70u8; 32];
    *w.fake.delay.lock().unwrap() = Duration::from_millis(1500);
    // Begin the first just after a second boundary, the second just after
    // the next one, while the first is still on its way.
    let wait_boundary = || {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_millis();
        std::thread::sleep(Duration::from_millis(u64::from(1000 - ms) + 20));
    };
    wait_boundary();
    let a = {
        let mut c = conn(&w, 1, 1);
        let k = send_key(3);
        std::thread::spawn(move || send(&mut c, &k, push::ENV_APNS, &token, t0, &body(1)).status)
    };
    wait_boundary();
    let mut c2 = conn(&w, 2, 2);
    assert_eq!(send(&mut c2, &phone, push::ENV_APNS, &token, t0, &body(2)).status, push::SENT);
    assert_eq!(a.join().unwrap(), push::SENT);
    *w.fake.delay.lock().unwrap() = Duration::ZERO;
    let got: Vec<[u8; 16]> = {
        let g = w.fake.got.lock().unwrap();
        g.iter().filter(|g| g.token == token).filter_map(|g| g.challenge).map(|c| c.value).collect()
    };
    assert_eq!(got.len(), 2);
    assert_eq!(got[0], got[1], "the two first sends carried challenges of two generations");
    let ch = challenge_for(&w, &token, hint_of(&phone)).unwrap();
    let r = S { challenge: Some(ch), ..s(&phone, push::ENV_APNS, &token, t0 + 1) }.send(&mut c2, &body(3));
    assert_eq!(r.status, push::SENT);
    assert_eq!(confirmed(&w, &token), Some(true), "the challenge the phone got last confirmed nothing");
    w.service.stop();
}

/// A first send still on its way while its token's binding is filed by
/// another, confirmed and dropped: the binding made again afterwards starts
/// past the dropped one, so no challenge of the earlier life matches it.
#[test]
fn a_binding_made_again_while_a_first_send_is_away_takes_no_challenge_of_its_earlier_life() {
    let w = world(Budgets { at_platform: 2, ..Budgets::default() });
    let (phone, token) = (send_key(3), [71u8; 32]);
    let t0 = now_seq(0);
    let mut b = conn(&w, 2, 2);
    // The first send stays with the platform until the end.
    let before = w.fake.hold(1);
    let held = {
        let mut a = conn(&w, 1, 1);
        let k = send_key(3);
        std::thread::spawn(move || send(&mut a, &k, push::ENV_APNS, &token, t0, &body(1)).status)
    };
    w.fake.wait_entered(before + 1);
    let other = [2u8; 16];
    // Another first send files the binding; the phone confirms over its challenge.
    assert_eq!(S { slot: other, ..s(&phone, push::ENV_APNS, &token, t0) }.send(&mut b, &body(2)).status, push::SENT);
    let spent = challenge_for(&w, &token, hint_of(&phone)).unwrap();
    let r =
        S { slot: other, challenge: Some(spent), ..s(&phone, push::ENV_APNS, &token, t0 + 1) }.send(&mut b, &body(3));
    assert_eq!(r.status, push::SENT);
    assert_eq!(confirmed(&w, &token), Some(true));
    // The platform says gone once: the binding is dropped.
    *w.fake.answer.lock().unwrap() = Some(Outcome::Gone);
    let _ = S { slot: other, ..s(&phone, push::ENV_APNS, &token, t0 + 2) }.send(&mut b, &body(4));
    *w.fake.answer.lock().unwrap() = None;
    assert_eq!(confirmed(&w, &token), None);
    std::thread::sleep(Duration::from_millis(1500));
    // The token's next life, the first send of the earlier one still away.
    let _ = S { slot: other, ..s(&phone, push::ENV_APNS, &token, t0 + 3) }.send(&mut b, &body(5));
    assert_ne!(challenge_for(&w, &token, hint_of(&phone)), Some(spent), "the new life's challenge is the spent one");
    let _ =
        S { slot: other, challenge: Some(spent), ..s(&phone, push::ENV_APNS, &token, t0 + 4) }.send(&mut b, &body(6));
    assert_ne!(confirmed(&w, &token), Some(true), "a challenge of the earlier life confirmed the binding made again");
    w.fake.release();
    let _ = held.join().unwrap();
    assert!(w.service.inner.lock().first_born.is_empty());
    w.service.stop();
}

/// A platform's send that panics still lets its first send's hold on the
/// token's generation go.
#[test]
fn a_first_send_whose_platform_panics_holds_no_generation() {
    let w = world(Budgets::default());
    let (phone, token) = (send_key(3), [72u8; 32]);
    w.fake.panics.store(true, Ordering::SeqCst);
    let mut c = conn(&w, 1, 1);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        s(&phone, push::ENV_APNS, &token, now_seq(0)).send(&mut c, &body(1))
    }));
    assert!(r.is_err(), "the connection's send failed with the platform");
    assert!(wait_for(|| w.service.inner.lock().first_born.is_empty()), "the hold outlived the send");
    w.fake.panics.store(false, Ordering::SeqCst);
    w.service.stop();
}

/// Past the unconfirmed ceiling a quiet group still sends one body, and
/// the quiet passes of every group one payer brings to one token share a
/// single bucket of the group's size: groups of one maker's making add
/// nothing.
#[test]
fn the_quiet_pass_is_one_bucket_for_each_payer_and_token() {
    let b = Budgets { unconfirmed_token: (0.001, 1.0), unconfirmed: (12.0, 2.0), ..Budgets::default() };
    let w = world(b);
    let token = [8u8; 32];
    let t0 = now_seq(0);
    // One group spends the ceiling.
    let mut first = conn(&w, 10, 10);
    assert_eq!(send(&mut first, &send_key(40), push::ENV_APNS, &token, t0, &body(1)).status, push::SENT);
    let before = w.fake.bodies();
    // Eight more groups from the same address, each quiet.
    for g in 0..8u8 {
        let mut c = conn(&w, 20 + g, 20 + g);
        let _ = send(&mut c, &send_key(50 + g), push::ENV_APNS, &token, t0, &body(2 + g));
    }
    assert_eq!(w.fake.bodies() - before, 2, "quiet bodies past the ceiling: one bucket of burst 2");
    w.service.stop();
}

/// A push service that never gives a send its own answer, however much
/// else it sends, holds the sender only until the answer's deadline: the
/// connection is given up, a try is counted, and the next body goes.
#[test]
fn a_service_that_never_answers_holds_the_sender_only_until_the_deadline() {
    let keys = Keys::new().unwrap();
    let pin = cbb_core::certs::Cert::parse(&keys.cert).unwrap().key_hash();
    let clock: cbb_core::tls::Clock = Arc::new(crate::forward::SystemClock);
    let tls = Arc::new(cbb_core::tls::registration_server(&keys.cert, &keys.key, push::ALPN, &clock).unwrap());
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = tcp.local_addr().unwrap();
    let sends = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = sends.clone();
    std::thread::spawn(move || {
        for c in tcp.incoming() {
            let Ok(c) = c else { continue };
            let (tls, seen) = (tls.clone(), seen.clone());
            std::thread::spawn(move || {
                let Ok(conn) = ServerConnection::new(tls) else { return };
                let mut s = StreamOwned::new(conn, c);
                while s.conn.is_handshaking() {
                    if s.conn.complete_io(&mut s.sock).is_err() {
                        return;
                    }
                }
                if read_frame(&mut s).is_err() || write_frame(&mut s, &push::ready(100)).is_err() {
                    return;
                }
                let Ok(f) = read_frame(&mut s) else { return };
                let Ok(m) = frame::read(&f, 1 << 16) else { return };
                let n = m.map.get(2).and_then(Value::as_uint).unwrap_or(0);
                seen.fetch_add(1, Ordering::SeqCst);
                // Another send's answer every half second, never this one's.
                while write_frame(&mut s, &push::sent(n + 1000, push::SENT, None)).is_ok() {
                    std::thread::sleep(Duration::from_millis(500));
                }
            });
        }
    });
    let faces = Arc::new(OneFace { addr, pin, tag: [50; 16] });
    let s = pusher::Sender::start(faces, Arc::new(Kept::default()), Vec::new(), Arc::new(|_| {}));
    let (g, phone, phone2) = (DeviceId([1; 16]), DeviceId([2; 16]), DeviceId([3; 16]));
    let t0 = now_seq(0);
    s.registration(&g, &phone, PHONE, &read_reg(&registration(50, t0, push::KIND_COPIES, [8; 32])));
    s.registration(&g, &phone2, PHONE, &read_reg(&registration_in([2; 16], [50; 16], t0, push::KIND_COPIES, [7; 32])));
    s.copy(&g, Role::Origin, &[phone], None, &|_| Some(push::Body::Unknown(9)));
    assert!(wait_for(|| sends.load(Ordering::SeqCst) == 1));
    s.copy(&g, Role::Origin, &[phone2], None, &|_| Some(push::Body::Unknown(10)));
    // The deadline is short in tests (crate::push::ANSWER_WITHIN): the
    // second phone's body reaches the service on a new connection.
    let until = Instant::now() + crate::push::ANSWER_WITHIN * 3 + pusher::WAIT;
    while sends.load(Ordering::SeqCst) < 2 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(sends.load(Ordering::SeqCst) >= 2, "the sender stayed held by one send");
    s.stop();
}

/// A fake push service on a pinned key that says ready and then gives each
/// send its own answer one byte a second.
fn a_service_that_answers_a_byte_a_second() -> (SocketAddr, [u8; 32]) {
    let keys = Keys::new().unwrap();
    let pin = cbb_core::certs::Cert::parse(&keys.cert).unwrap().key_hash();
    let clock: cbb_core::tls::Clock = Arc::new(crate::forward::SystemClock);
    let tls = Arc::new(cbb_core::tls::registration_server(&keys.cert, &keys.key, push::ALPN, &clock).unwrap());
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = tcp.local_addr().unwrap();
    std::thread::spawn(move || {
        for c in tcp.incoming() {
            let Ok(c) = c else { continue };
            let tls = tls.clone();
            std::thread::spawn(move || {
                let Ok(conn) = ServerConnection::new(tls) else { return };
                let mut s = StreamOwned::new(conn, c);
                while s.conn.is_handshaking() {
                    if s.conn.complete_io(&mut s.sock).is_err() {
                        return;
                    }
                }
                if read_frame(&mut s).is_err() || write_frame(&mut s, &push::ready(100)).is_err() {
                    return;
                }
                let Ok(f) = read_frame(&mut s) else { return };
                let Ok(m) = frame::read(&f, 1 << 16) else { return };
                let n = m.map.get(2).and_then(Value::as_uint).unwrap_or(0);
                for b in push::sent(n, push::SENT, None) {
                    std::thread::sleep(Duration::from_secs(1));
                    if s.write_all(&[b]).and_then(|()| s.flush()).is_err() {
                        return;
                    }
                }
            });
        }
    });
    (addr, pin)
}

#[test]
fn an_answer_that_comes_a_byte_at_a_time_holds_a_send_only_until_the_deadline() {
    let (addr, pin) = a_service_that_answers_a_byte_a_second();
    let (key, creds) = member([50; 16], 1, "period", 1, true);
    let mut c = Client::connect(addr, pin, key, &refs(&creds)).unwrap();
    let (phone, token, t0) = (send_key(1), [5u8; 32], now_seq(0));
    let (k, sig) = signed_by(&phone, push::ENV_APNS, &token, SLOT, c.face, t0, None);
    let start = Instant::now();
    let r = c.send(push::Send {
        n: 0,
        token: &token,
        env: push::ENV_APNS,
        body: &body(7),
        ttl: None,
        key: k,
        sig: &sig,
        seq: t0,
        slot: SLOT,
        challenge: None,
        silent: false,
    });
    let took = start.elapsed();
    assert!(r.is_err(), "a send whose answer trickles in past the deadline is given up");
    assert!(took < crate::push::ANSWER_WITHIN + Duration::from_secs(2), "the send was held {took:?}");
}

#[test]
fn a_service_that_never_says_ready_holds_a_connect_only_until_the_deadline() {
    // It takes the connection and never answers, not even the handshake.
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = tcp.local_addr().unwrap();
    std::thread::spawn(move || {
        let held: Vec<_> = tcp.incoming().take(1).collect();
        std::thread::sleep(Duration::from_secs(60));
        drop(held);
    });
    let (key, creds) = member([50; 16], 1, "period", 1, true);
    let start = Instant::now();
    assert!(Client::connect(addr, [0; 32], key, &refs(&creds)).is_err());
    let took = start.elapsed();
    assert!(took < crate::push::ANSWER_WITHIN + Duration::from_secs(2), "the connect was held {took:?}");
}

/// One request a fake platform took: its header block and its body.
pub(super) type Taken = Arc<Mutex<Vec<(Vec<u8>, Vec<u8>)>>>;

/// A fake platform's answer to a header block and a body: a status and a
/// body.
type Answers = dyn Fn(&[u8], &[u8]) -> (u16, Vec<u8>);

/// A fake platform host over TLS and HTTP/2, at one address for every host
/// name: each request gets `answer`'s status and body, and a connection is
/// closed after `per_conn` requests. Gives the way to it and the requests
/// it took.
pub(super) fn platform(
    per_conn: usize,
    answer: impl Fn(&[u8], &[u8]) -> (u16, Vec<u8>) + Send + Sync + 'static,
) -> (super::h2::Reach, Taken) {
    let keys = Keys::new().unwrap();
    let clock: cbb_core::tls::Clock = Arc::new(crate::forward::SystemClock);
    let server = Arc::new(cbb_core::tls::registration_server(&keys.cert, &keys.key, b"h2", &clock).unwrap());
    let (mut client, _) = cbb_core::tls::pair_client(&keys.cert, &keys.key, &clock).unwrap();
    client.alpn_protocols = vec![b"h2".to_vec()];
    let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = tcp.local_addr().unwrap();
    let taken: Taken = Arc::default();
    let (seen, answer) = (taken.clone(), Arc::new(answer));
    std::thread::spawn(move || {
        for c in tcp.incoming() {
            let Ok(c) = c else { continue };
            let (server, seen, answer) = (server.clone(), seen.clone(), answer.clone());
            std::thread::spawn(move || {
                let Ok(conn) = ServerConnection::new(server) else { return };
                let mut s = StreamOwned::new(conn, c);
                if h2_serve(&mut s, per_conn, &seen, &*answer).is_err() {
                    return;
                }
                // A graceful close, as a platform's: what the client still
                // sends is read, so no reset throws away its answer.
                s.conn.send_close_notify();
                let _ = s.flush();
                let _ = s.sock.set_read_timeout(Some(Duration::from_secs(2)));
                let mut sink = [0u8; 4096];
                while matches!(s.sock.read(&mut sink), Ok(n) if n > 0) {}
            });
        }
    });
    (super::h2::Reach::at(Arc::new(client), addr), taken)
}

fn h2_frame(kind: u8, flags: u8, stream: u32, p: &[u8]) -> Vec<u8> {
    let len = u32::try_from(p.len()).unwrap().to_be_bytes();
    let mut f = vec![len[1], len[2], len[3], kind, flags];
    f.extend_from_slice(&stream.to_be_bytes());
    f.extend_from_slice(p);
    f
}

fn h2_serve(s: &mut (impl Read + Write), per_conn: usize, seen: &Taken, answer: &Answers) -> std::io::Result<()> {
    let mut preface = [0u8; 24];
    s.read_exact(&mut preface)?;
    s.write_all(&h2_frame(4, 0, 0, &[]))?;
    let (mut block, mut body, mut served) = (Vec::new(), Vec::new(), 0);
    while served < per_conn {
        let mut h = [0u8; 9];
        s.read_exact(&mut h)?;
        let len = u32::from_be_bytes([0, h[0], h[1], h[2]]) as usize;
        let (kind, flags) = (h[3], h[4]);
        let stream = u32::from_be_bytes([h[5], h[6], h[7], h[8]]) & 0x7fff_ffff;
        let mut p = vec![0u8; len];
        s.read_exact(&mut p)?;
        match kind {
            4 if flags & 1 == 0 => s.write_all(&h2_frame(4, 1, 0, &[]))?,
            1 => block.extend_from_slice(&p),
            0 => body.extend_from_slice(&p),
            _ => {}
        }
        if (kind == 0 || kind == 1) && flags & 1 != 0 {
            let (status, reply) = answer(&block, &body);
            seen.lock().unwrap().push((std::mem::take(&mut block), std::mem::take(&mut body)));
            let digits = status.to_string();
            let mut hb = vec![0x08, u8::try_from(digits.len()).unwrap()];
            hb.extend_from_slice(digits.as_bytes());
            let mut out = h2_frame(1, if reply.is_empty() { 5 } else { 4 }, stream, &hb);
            if !reply.is_empty() {
                out.extend(h2_frame(0, 1, stream, &reply));
            }
            served += 1;
            if served == per_conn {
                // GOAWAY: no stream after this one.
                let mut p = stream.to_be_bytes().to_vec();
                p.extend_from_slice(&[0; 4]);
                out.extend(h2_frame(7, 0, 0, &p));
            }
            s.write_all(&out)?;
            s.flush()?;
        }
    }
    Ok(())
}

/// A way to a closed port: every dial fails.
pub(super) fn nowhere() -> super::h2::Reach {
    let keys = Keys::new().unwrap();
    let clock: cbb_core::tls::Clock = Arc::new(crate::forward::SystemClock);
    let (client, _) = cbb_core::tls::pair_client(&keys.cert, &keys.key, &clock).unwrap();
    let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    super::h2::Reach::at(Arc::new(client), addr)
}
