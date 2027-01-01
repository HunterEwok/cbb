// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A phone whose chip makes the owner key: what goes over the C functions, with an
//! answer from another thread, one that comes twice, and one after its end.

use std::sync::Condvar;

use cbb_core::bus::node::Signer as _;
use cbb_core::bus::owner::OwnerKey;

use super::*;
use crate::cbb_chip_signed;

/// The app's chip, with real keys: the bus checks what they sign.
#[derive(Default)]
pub struct Fake(Mutex<Inside>, Condvar);

#[derive(Default)]
struct Inside {
    keys: Vec<(Vec<u8>, OwnerKey)>,
    made: u8,
    /// The outcome of the next keys and signatures.
    makes: i32,
    says: i32,
    /// The person thinks.
    waits: bool,
    /// The requests and their purposes.
    asked: Vec<(u64, i32)>,
    cancelled: usize,
}

const WHY: &[u8] = b"KeyMint 4";

impl Fake {
    fn at<'a>(ctx: *mut core::ffi::c_void) -> &'a Fake {
        // SAFETY: ctx is the Phone of the test, which outlives its engine.
        &unsafe { &*ctx.cast::<Phone>() }.chip
    }

    fn set(&self, f: impl FnOnce(&mut Inside)) {
        f(&mut self.0.lock().unwrap());
    }

    fn purposes(&self) -> Vec<i32> {
        self.0.lock().unwrap().asked.drain(..).map(|(_, p)| p).collect()
    }

    fn keys(&self) -> usize {
        self.0.lock().unwrap().keys.len()
    }

    /// Waits until the person sees a question; its request, or None without one.
    fn asks(&self) -> Option<u64> {
        let inside = self.0.lock().unwrap();
        let seen = self.1.wait_timeout_while(inside, PATIENCE, |i| i.asked.is_empty()).unwrap();
        seen.0.asked.first().map(|(request, _)| *request)
    }
}

unsafe extern "C" fn make(ctx: *mut core::ffi::c_void, out: *mut u8, out_len: *mut usize, public: *mut u8) -> i32 {
    let mut inside = Fake::at(ctx).0.lock().unwrap();
    let key = OwnerKey::random().unwrap();
    let reference = vec![inside.made + 1; 2960];
    let (outcome, said) = if inside.makes == 0 { (0, reference.as_slice()) } else { (inside.makes, WHY) };
    // SAFETY: the engine gives room for 16384 bytes and for 2592.
    unsafe {
        core::ptr::copy_nonoverlapping(said.as_ptr(), out, said.len());
        *out_len = said.len();
        core::ptr::copy_nonoverlapping(key.public_key().as_ptr(), public, key.public_key().len());
    }
    if outcome == 0 {
        inside.made += 1;
        inside.keys.push((reference, key));
    }
    outcome
}

unsafe extern "C" fn sign(
    ctx: *mut core::ffi::c_void,
    request: u64,
    purpose: i32,
    reference: *const u8,
    reference_len: usize,
    bytes: *const u8,
    len: usize,
) {
    let fake = Fake::at(ctx);
    // SAFETY: the engine gives both with their lengths.
    let (reference, bytes) =
        unsafe { (core::slice::from_raw_parts(reference, reference_len), core::slice::from_raw_parts(bytes, len)) };
    let mut inside = fake.0.lock().unwrap();
    inside.asked.push((request, purpose));
    fake.1.notify_all();
    if inside.waits {
        return;
    }
    let says = inside.says;
    let (_, key) = inside.keys.iter_mut().find(|(r, _)| r == reference).expect("a key of this chip");
    key.begin(1, "a test", bytes);
    let signature = key.ready().unwrap().1.unwrap();
    std::thread::spawn(move || {
        let said = if says == 0 { signature.as_slice() } else { WHY };
        for outcome in [says, 0] {
            // SAFETY: said is readable. The second answer goes nowhere.
            unsafe { cbb_chip_signed(request, outcome, said.as_ptr(), said.len()) };
        }
    });
}

unsafe extern "C" fn cancel(ctx: *mut core::ffi::c_void) {
    Fake::at(ctx).set(|i| i.cancelled += 1);
}

unsafe extern "C" fn keep_only(
    ctx: *mut core::ffi::c_void,
    references: *const *const u8,
    lens: *const usize,
    count: usize,
) {
    // SAFETY: the engine gives count references with their lengths.
    let of = |i| unsafe { core::slice::from_raw_parts(*references.add(i), *lens.add(i)) };
    let kept: Vec<&[u8]> = (0..count).map(of).collect();
    Fake::at(ctx).set(|i| i.keys.retain(|(r, _)| kept.contains(&r.as_slice())));
}

fn host(phone: &Phone) -> Host {
    Host {
        chip_make: Some(make),
        chip_sign: Some(sign),
        chip_cancel: Some(cancel),
        chip_keep_only: Some(keep_only),
        ..phone.host()
    }
}

fn open(phone: &Phone, cfg: &api::EngineConfig) -> Calls {
    let (e, a) = Engine::open(&cfg.encode_to_vec(), host(phone));
    assert!(matches!(response(&a), R::Done(_)));
    Calls { e: e.unwrap(), id: 0 }
}

fn owner_key(c: &mut Calls) -> String {
    let R::GroupSnapshot(s) = c.ok(Op::GroupSnapshot(Default::default())) else { panic!() };
    s.owner_key
}

fn saved(c: &mut Calls, process: String) {
    c.ok(answer(&process, api::process_answer::Answer::Saved(true)));
    c.ok(Op::ProcessClose(api::ProcessClose { process }));
}

fn change(minutes: u64) -> Op {
    Op::GroupLifetimes(api::GroupLifetimes { copy_ms: Some(minutes * 60_000), ..Default::default() })
}

fn new(tag: &str) -> (Phone, api::EngineConfig, String) {
    let d = dir(tag);
    (Phone::default(), api::EngineConfig { no_mdns: true, ..config(&d) }, d)
}

#[test]
fn a_key_of_the_chip_without_a_group_goes() {
    let (phone, cfg, d) = new("chip-refused");
    let mut c = open(&phone, &cfg);
    for (makes, says, code, why) in [
        (4, 0, "owner/chip", "KeyMint 4"),
        (0, 1, "owner/declined", ""),
        (0, 2, "records/key_lost", "KeyMint 4"),
        (0, -7, "owner/chip", "KeyMint 4"),
    ] {
        phone.chip.set(|i| (i.makes, i.says) = (makes, says));
        let e = create(&mut c).unwrap_err();
        assert!(e.code == code && e.details.contains(why), "{e:?}");
        assert_eq!(phone.chip.keys(), 0, "{code}");
    }
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_key_is_born_in_the_chip_and_signs_there() {
    let (phone, cfg, d) = new("chip");
    let mut c = open(&phone, &cfg);
    let (process, _) = create(&mut c).unwrap();
    assert_eq!(phone.chip.purposes(), [0]);
    saved(&mut c, process);
    assert_eq!(owner_key(&mut c), "chip");
    c.ok(change(3));
    assert_eq!(phone.chip.purposes(), [2]);
    // It says only now that it cannot: an error, and the group stays as it was.
    phone.chip.set(|i| i.says = 3);
    let e = c.call(change(4)).unwrap_err();
    assert!(e.code == "owner/chip" && e.details.contains("KeyMint 4"), "{e:?}");
    phone.chip.set(|i| i.says = 0);
    c.done();
    let mut c = open(&phone, &cfg);
    assert_eq!((owner_key(&mut c).as_str(), phone.chip.keys()), ("chip", 1));
    c.ok(change(5));
    c.done();
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_chip_that_makes_no_such_keys_leaves_the_key_sealed() {
    for (tag, makes, says) in [("chip-old", 3, 0), ("chip-no", 0, 3)] {
        let (phone, cfg, d) = new(tag);
        phone.chip.set(|i| (i.makes, i.says) = (makes, says));
        let mut c = open(&phone, &cfg);
        let (process, _) = create(&mut c).unwrap();
        saved(&mut c, process);
        assert_eq!((owner_key(&mut c).as_str(), phone.chip.keys()), ("sealed", 0));
        c.done();
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[test]
fn the_question_goes_with_the_engine() {
    let (phone, cfg, d) = new("chip-close");
    let mut c = open(&phone, &cfg);
    let (process, _) = create(&mut c).unwrap();
    saved(&mut c, process);
    phone.chip.purposes();
    phone.chip.set(|i| i.waits = true);
    let c = &c;
    let request = std::thread::scope(|s| {
        let req = api::Request { api: cbb_engine::API, id: 1, op: Some(change(3)), ..Default::default() };
        let asks = s.spawn(move || response(&c.e.call(&req.encode_to_vec())));
        let request = phone.chip.asks();
        // First of all: without it the thread above waits for ever.
        c.e.close();
        let request = request.expect("a question");
        let R::Error(e) = asks.join().unwrap() else { panic!("a change without its signature") };
        assert!(["owner/declined", "engine/closed"].contains(&e.code.as_str()), "{e:?}");
        request
    });
    phone.chip.set(|i| assert_eq!(i.cancelled, 1));
    // SAFETY: nothing is read. The person confirmed too late.
    unsafe { cbb_chip_signed(request, 0, core::ptr::null(), 0) };
    let _ = std::fs::remove_dir_all(&d);
}
