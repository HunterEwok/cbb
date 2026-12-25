// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use serde::Deserialize;

use super::*;

/// The return secret of the first host, and of the one after a move.
const HOST_RETURNS: u8 = 0x50;
const MOVED_RETURNS: u8 = 0x51;
const DEVICE: DeviceId = DeviceId([0x0D; 32]);
/// The devices the host waits for: one of each kind that slept.
const SLEPT: [DeviceId; 3] = [DEVICE, DeviceId([0x0E; 32]), DeviceId([0x0F; 32])];
/// The first host.
const FIRST: DeviceId = DeviceId([0x10; 32]);
const PLACE: Place = Place { name: [1, 2, 3, 4, 5, 6, 7, 8], port: 8764 };
const STEP: u64 = 2_944_104;

fn secret(n: u8) -> Secret {
    Zeroizing::new([n; 32])
}

fn exported(n: u8) -> Exported {
    Zeroizing::new([n; 32])
}

fn unhex<const N: usize>(h: &str) -> [u8; N] {
    let bytes: Vec<u8> = (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap()).collect();
    bytes.try_into().unwrap()
}

/// The keys, marks and proofs another program made (testdata/bus/README.md).
#[test]
fn the_shared_examples_hold() {
    #[derive(Deserialize)]
    struct Pair {
        what: String,
        secret: String,
        mark_key: String,
        proof_key: String,
    }
    #[derive(Deserialize)]
    struct Return {
        return_secret: String,
        device: String,
        return_key: String,
    }
    #[derive(Deserialize)]
    struct Recovery {
        recovery: String,
        return_secret: String,
    }
    #[derive(Deserialize)]
    struct Marked {
        name: String,
        port: u16,
        unix: u64,
        step: u64,
        marks: [String; 3],
        text: String,
    }
    #[derive(Deserialize)]
    struct Proof {
        exported: String,
        dial: String,
        answers: [String; 3],
    }
    #[derive(Deserialize)]
    struct Refused {
        what: String,
        text: String,
    }
    #[derive(Deserialize)]
    struct All {
        keys: [Pair; 3],
        r#return: Return,
        return_secrets: [Recovery; 2],
        marks: Vec<Marked>,
        proofs: Vec<Proof>,
        refused_marks: Vec<Refused>,
    }
    let all: All = serde_json::from_str(include_str!("../../../../testdata/bus/recognition.json")).unwrap();
    for k in &all.keys {
        let s = Zeroizing::new(unhex(&k.secret));
        assert_eq!(*derived(&s, &[b"cbb local mark v1"]), unhex(&k.mark_key), "{}", k.what);
        assert_eq!(*derived(&s, &[b"cbb local proof v1"]), unhex(&k.proof_key), "{}", k.what);
    }
    for r in &all.return_secrets {
        assert_eq!(*return_secret(&unhex(&r.recovery)), unhex(&r.return_secret));
    }
    let r = &all.r#return;
    let own = return_key(&Zeroizing::new(unhex(&r.return_secret)), DeviceId(unhex(&r.device)));
    assert_eq!(*own, unhex(&r.return_key));
    let mut device = Recognition::default();
    let [current, before] = [0, 1].map(|i| Zeroizing::new(unhex(&all.keys[i].secret)));
    device.know(Some(&current), Some(&before), Some(&own));
    for m in &all.marks {
        assert_eq!(step(m.unix), m.step);
        let place = Place::of(&m.name, m.port).unwrap();
        let made = device.marks(&place, m.step);
        assert_eq!(made, Marks(m.marks.each_ref().map(|h| unhex(h))), "{}", m.name);
        assert_eq!(made.text(), m.text);
        assert_eq!(Marks::read(&m.text), Some(made));
    }
    for p in &all.proofs {
        let e = Zeroizing::new(unhex(&p.exported));
        assert_eq!(device.dial(&e, None), unhex(&p.dial));
        for (keys, want) in [&device.current, &device.before, &device.own].into_iter().zip(&p.answers) {
            assert_eq!(keys.as_ref().unwrap().answer(&e), unhex(want));
        }
    }
    for t in &all.refused_marks {
        assert_eq!(Marks::read(&t.text), None, "{}", t.what);
    }
}

#[test]
fn a_name_of_another_form_is_no_place() {
    let digits = "0102030405060708";
    assert_eq!(Place::of(digits, 8764), Some(PLACE));
    assert_eq!(Place::of(&(digits.to_owned() + "._cbb._tcp.local."), 8764), Some(PLACE));
    for name in ["", "0102", "010203040506070G", "010203040506070A", "01020304050607080", ".0102030405060708"] {
        assert_eq!(Place::of(name, 1), None, "{name}");
    }
}

/// What a device of the group may be to another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// Has the present secret and the one before.
    UpToDate,
    /// Has the present secret, and the one before is gone or was never there.
    New,
    /// Slept through one change: its present secret is the one before.
    Behind,
    /// Slept through it too, and took part in the change before that.
    LongBehind,
    /// Slept so long that no secret of the others fits; the host waits.
    Away,
    /// The host, the same once the secret before is gone, and one that is
    /// the host since a move; all wait for the device that slept.
    Host,
    HostLater,
    Moved,
    /// Was the host before the move, and slept through it for long.
    LostHost,
    /// Was removed: has the secret before, and a return key nobody waits
    /// for.
    Removed,
    Stranger,
}

const ALL: [Who; 11] = [
    Who::UpToDate,
    Who::New,
    Who::Behind,
    Who::LongBehind,
    Who::Away,
    Who::Host,
    Who::HostLater,
    Who::Moved,
    Who::LostHost,
    Who::Removed,
    Who::Stranger,
];

impl Who {
    /// It is the first host, now or at another time.
    fn is_first(self) -> bool {
        matches!(self, Who::Host | Who::HostLater | Who::LostHost)
    }

    /// The devices it waits for.
    fn waits(self) -> Vec<DeviceId> {
        match self {
            Who::Host | Who::HostLater => SLEPT.to_vec(),
            Who::Moved => [&SLEPT[..], &[FIRST]].concat(),
            _ => Vec::new(),
        }
    }

    /// The secrets it knows: the present one, the one before, its return key.
    fn secrets(self) -> [Option<Secret>; 3] {
        let own = |d| Some(return_key(&secret(HOST_RETURNS), d));
        let [first, second, third] = SLEPT;
        let (new, old, older) = (Some(secret(3)), Some(secret(2)), Some(secret(1)));
        match self {
            Who::UpToDate => [new, old, own(DeviceId([0x0A; 32]))],
            Who::New => [new, None, own(DeviceId([0x0B; 32]))],
            Who::Behind => [old, None, own(second)],
            Who::LongBehind => [old, older, own(third)],
            Who::Away => [older, None, own(first)],
            Who::Host => [new, old, own(FIRST)],
            Who::HostLater => [new, None, own(FIRST)],
            Who::Moved => [new, old, Some(return_key(&secret(MOVED_RETURNS), DeviceId([0x11; 32])))],
            Who::LostHost => [Some(secret(0)), None, own(FIRST)],
            Who::Removed => [old, older, own(DeviceId([0xEE; 32]))],
            Who::Stranger => [Some(secret(9)), Some(secret(8)), Some(secret(7))],
        }
    }

    fn state(self) -> Recognition {
        let [current, before, own] = self.secrets();
        let mut r = Recognition::default();
        r.know(current.as_ref(), before.as_ref(), own.as_ref());
        let returns = match self {
            Who::Host | Who::HostLater => HOST_RETURNS,
            Who::Moved => MOVED_RETURNS,
            _ => return r,
        };
        r.wait_for(self.waits().into_iter().map(|d| (d, return_key(&secret(returns), d))));
        r
    }
}

/// The device whose third mark the host finds at a place.
fn found(r: &Recognition, marks: &Marks, step: u64) -> Option<Waited> {
    r.away.iter().find(|(_, k)| k.calls(&PLACE, marks, step)).map(|(d, _)| *d)
}

/// Runs the start of a connection both ways: who goes first at each end, or
/// None where that end closes.
fn meet(caller: &Recognition, callee: &Recognition, returns: Option<Waited>) -> [Option<First>; 2] {
    let e = exported(0x77);
    let dial = caller.dial(&e, returns);
    let answered = callee.answer(&dial, &e).or_else(|| {
        let answer = callee.away.keys().find_map(|d| callee.finds(&dial, &e, *d))?;
        Some((answer, First::Other))
    });
    let Some((answer, callee_says)) = answered else { return [None, None] };
    [caller.answered(&answer, &e, returns), Some(callee_says)]
}

/// Every pair of states, each calling the other: exactly one end names itself
/// first, and only to an end that knows its present secret or its return key.
#[test]
fn nobody_says_who_it_is_before_the_other_end_proved_it_may_know() {
    let all = ALL.into_iter().flat_map(|a| ALL.map(|b| (a, b)));
    // Nobody meets itself.
    for (a, b) in all.filter(|(a, b)| !(a.is_first() && b.is_first())) {
        let (caller, callee) = (a.state(), b.state());
        let marks = callee.marks(&PLACE, STEP);
        let returns = found(&caller, &marks, STEP);
        let [here, there] = meet(&caller, &callee, returns);
        assert_eq!(here.is_some(), there.is_some(), "{a:?} calls {b:?}: one end alone goes on");
        let (Some(here), Some(there)) = (here, there) else { continue };
        assert_ne!(here, there, "{a:?} calls {b:?}: both or neither go first");
        let (first, other) = if here == First::This { (a, b) } else { (b, a) };
        let [present, _, own] = first.secrets();
        let knows = other.secrets();
        let returns = if other == Who::Moved { MOVED_RETURNS } else { HOST_RETURNS };
        let waited = |d: &DeviceId| own.as_ref() == Some(&return_key(&secret(returns), *d));
        let waits = other.waits().iter().any(waited);
        let may = waits || present.is_some_and(|p| knows.contains(&Some(p)));
        assert!(may, "{a:?} calls {b:?}: {first:?} names itself to {other:?}");
    }
}

/// Who of the group meets whom. A mark that fits leads to a proof that does.
#[test]
fn the_group_meets_and_the_others_do_not() {
    use Who::*;
    let meets = |a: Who, b: Who| {
        let (caller, callee) = (a.state(), b.state());
        let marks = callee.marks(&PLACE, STEP);
        let returns = found(&caller, &marks, STEP);
        let sees = returns.is_some() || caller.fits(&PLACE, &marks, STEP);
        let connects = meet(&caller, &callee, returns)[0].is_some();
        assert!(connects || !sees, "{a:?} sees {b:?} and does not connect");
        sees
    };
    for d in [UpToDate, New, Behind, LongBehind, Away] {
        for host in [Host, HostLater] {
            assert!(meets(host, d), "{host:?} calls {d:?}");
        }
        assert_eq!(meets(Moved, d), d != Away, "{d:?}");
    }
    // The host since a move has no return secret of the one before: whoever
    // slept through the secret from before the move too is new to it.
    for d in [Away, LostHost] {
        assert!(!meets(Moved, d) && !meets(d, Moved), "{d:?}");
    }
    for (a, b) in [(UpToDate, New), (UpToDate, Behind), (UpToDate, LongBehind), (UpToDate, Host)] {
        assert!(meets(a, b) && meets(b, a), "{a:?} and {b:?}");
    }
    // Without the secret before nobody but the host knows who slept, and
    // nobody at all who was removed.
    for (a, b) in [(New, Behind), (New, Away), (UpToDate, Away), (New, Removed), (HostLater, Removed)] {
        assert!(!meets(a, b) && !meets(b, a), "{a:?} and {b:?}");
    }
    for a in ALL {
        assert_eq!((meets(a, Stranger), meets(Stranger, a)), (a == Stranger, a == Stranger), "{a:?}");
    }
    // Who slept and has the address of the host reaches it.
    assert_eq!(meet(&Away.state(), &HostLater.state(), None), [Some(First::This), Some(First::Other)]);
    assert_eq!(meet(&Behind.state(), &Moved.state(), None), [Some(First::This), Some(First::Other)]);
    assert_eq!(meet(&Removed.state(), &HostLater.state(), None), [None, None]);
}

#[test]
fn a_mark_is_of_one_place_and_one_time() {
    let (a, b) = (Who::New.state(), Who::New.state());
    let marks = a.marks(&PLACE, STEP);
    for (at, fits) in [(STEP - 2, false), (STEP - 1, true), (STEP, true), (STEP + 1, true), (STEP + 2, false)] {
        assert_eq!(b.fits(&PLACE, &marks, at), fits, "{at}");
    }
    assert!(!b.fits(&Place { port: 8765, ..PLACE }, &marks, STEP), "another port");
    assert!(!b.fits(&Place { name: [1, 2, 3, 4, 5, 6, 7, 9], ..PLACE }, &marks, STEP), "another name");
    let mut turned = marks.clone();
    turned.0[0][15] ^= 1;
    assert!(!b.fits(&PLACE, &turned, STEP), "another bit");
    // Where a secret is missing the marks are new each time.
    let again = a.marks(&PLACE, STEP);
    assert_eq!(marks.0[0], again.0[0]);
    assert_ne!(marks.0[1], again.0[1]);
    // The beginning and the end of time.
    for at in [0, u64::MAX] {
        assert!(b.fits(&PLACE, &a.marks(&PLACE, at), at));
        assert_eq!(b.clock_off(&PLACE, &Who::Stranger.state().marks(&PLACE, at), at), None);
    }
}

#[test]
fn a_clock_that_is_off_is_seen_up_to_a_day() {
    let (a, b) = (Who::New.state(), Who::New.state());
    for (off, minutes) in [(2, Some(20)), (-2, Some(-20)), (144, Some(1440)), (-144, Some(-1440)), (145, None)] {
        let marks = a.marks(&PLACE, STEP.checked_add_signed(off).unwrap());
        assert_eq!(b.clock_off(&PLACE, &marks, STEP), minutes);
    }
    assert_eq!(b.clock_off(&PLACE, &Who::Stranger.state().marks(&PLACE, STEP), STEP), None);
}

/// A proof fits its own connection, its own direction and nothing else.
#[test]
fn a_proof_is_of_one_connection() {
    let (a, b) = (Who::New.state(), Who::New.state());
    let (here, there) = (exported(1), exported(2));
    let dial = a.dial(&here, None);
    let (answer, _) = b.answer(&dial, &here).unwrap();
    assert_eq!(a.answered(&answer, &here, None), Some(First::This));
    assert_eq!(b.answer(&dial, &there), None, "passed on to another connection");
    assert_eq!(a.answered(&answer, &there, None), None, "from another connection");
    let sent_back = *dial.first_chunk::<PROOF>().unwrap();
    assert_eq!(a.answered(&sent_back, &here, None), None, "its own words sent back");
    let mut as_dial = [0; DIAL];
    as_dial[..PROOF].copy_from_slice(&answer);
    assert_eq!(b.answer(&as_dial, &here), None, "an answer in the place of the first message");
    assert_eq!(b.answer(&[0; DIAL], &here), None);
}

#[test]
fn a_device_that_came_back_is_waited_for_no_more() {
    let mut host = Who::Host.state();
    let other = SLEPT[1];
    let key = |d| (d, return_key(&secret(HOST_RETURNS), d));
    host.wait_for([key(DEVICE), key(other)].into_iter());
    assert_eq!(host.away(), 2);
    // The search goes around.
    let mut seen = Vec::new();
    let mut last = None;
    for _ in 0..3 {
        last = host.next_away(last).map(|(d, _)| d);
        seen.extend(last);
    }
    assert_eq!(seen, [(DEVICE, 0), (other, 0), (DEVICE, 0)]);
    host.is_back(DEVICE);
    assert_eq!(host.next_away(Some((DEVICE, 0))).map(|(d, _)| d), Some((other, 0)));
    let e = exported(1);
    let dial = Who::Away.state().dial(&e, None);
    assert_eq!(host.finds(&dial, &e, (DEVICE, 0)), None);
    assert_eq!(Recognition::default().next_away(None).map(|(d, _)| d), None);
}

#[test]
fn txt_records() {
    for (record, want) in [
        (&b""[..], None),
        (b"\x03v=2", Some("2")),
        (b"\x03a=1\x03V=3\x03v=2", Some("3")),
        (b"\x01v\x03v=2", Some("")),
        (b"\x05v=2", None),
        (b"\x00\x03v=1", Some("1")),
        (b"\x03v=\xff\x03v=1", None),
    ] {
        assert_eq!(txt(record, "v"), want, "{record:?}");
    }
}
