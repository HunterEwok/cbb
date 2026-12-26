// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The recovery secret on a fake YubiKey 5: sealed into the first empty
//! retired slot from 95 down and opened by the group's tag, with each kind
//! of management key, and every stop before the card is written.

use super::fake::*;
use super::*;

/// A wrong management key: the factory key with one byte changed.
fn wrong_key(n: u8) -> Vec<u8> {
    let mut k = super::super::factory_management_key().to_vec();
    k[0] ^= n;
    k
}

const PIN: &str = "123456";
const TAG: &str = "0123456789abcdef";
const TAG_B: &str = "fedcba9876543210";

fn cert_object(slot: u8) -> [u8; 3] {
    super::super::cert_object(slot)
}

impl Yubi {
    /// Another tool's key in slot, with or without a certificate.
    fn foreign(&mut self, slot: u8, cert: bool) {
        self.slots.insert(slot, Slot { key: scalar(200 - slot), policy: (1, 1), origin: 2 });
        if cert {
            self.objects.insert(cert_object(slot), tlv(0x70, &[0x30, 3, 1, 2, 3]));
        }
    }
}

type Y = std::sync::Arc<std::sync::Mutex<Yubi>>;

struct Shared(Y);

impl Card for Shared {
    fn transmit(&mut self, apdu: &[u8]) -> crate::error::Result<Vec<u8>> {
        Ok(self.0.lock().unwrap().handle(apdu))
    }
}

fn card(y: Yubi) -> (Shared, Y) {
    let a = std::sync::Arc::new(std::sync::Mutex::new(y));
    (Shared(a.clone()), a)
}

fn secret() -> [u8; 32] {
    core::array::from_fn(|i| i as u8 ^ 0xa5)
}

fn secret_b() -> [u8; 32] {
    core::array::from_fn(|i| i as u8 ^ 0x5a)
}

fn never(_: u8) -> Option<Zeroizing<Vec<u8>>> {
    panic!("the default or protected key needs nobody to type it")
}

/// A new connection, as a later signing has.
fn fresh(y: &Y) {
    let mut g = y.lock().unwrap();
    (g.verified, g.authed) = (false, false);
}

/// Opens with a new connection, as a later signing does.
fn reopen(y: &Y) -> Result<Zeroizing<[u8; 32]>> {
    reopen_for(y, Some(TAG))
}

fn reopen_for(y: &Y, tag: Option<&str>) -> Result<Zeroizing<[u8; 32]>> {
    reopen_which(y, Which { tag, ..Which::default() })
}

fn reopen_which(y: &Y, which: Which<'_>) -> Result<Zeroizing<[u8; 32]>> {
    fresh(y);
    open(&mut Shared(y.clone()), PIN, which).map(|o| o.secret)
}

/// Erases what is at place on a new connection, when it is the secret s.
fn erase_on(y: &Y, place: &Place, s: &[u8; 32]) -> Result<()> {
    fresh(y);
    y.lock().unwrap().lets_erase(place.slot);
    erase(&mut Shared(y.clone()), PIN, place, &|opened| opened == s, &mut never)
}

/// The slots with their keys, and the objects.
type Holds = (Vec<(u8, Vec<u8>)>, std::collections::BTreeMap<[u8; 3], Vec<u8>>);

/// All that a card holds.
fn all(y: &Y) -> Holds {
    let g = y.lock().unwrap();
    let mut keys: Vec<_> = g.slots.iter().map(|(n, s)| (*n, point(&s.key))).collect();
    keys.sort_unstable();
    (keys, g.objects.clone().into_iter().collect())
}

/// What sealing says that made the key in slot.
fn sealed_in(y: &Y, slot: u8, default_key: bool) -> Sealed {
    let key = sha256(&point(&y.lock().unwrap().slots[&slot].key));
    Sealed { place: Place { serial: SERIAL, slot, key }, default_key }
}

fn seal_on(y: &Y, s: &[u8; 32], tag: &str) -> Result<Sealed> {
    fresh(y);
    seal(&mut Shared(y.clone()), PIN, s, tag, &mut never)
}

#[test]
fn seals_and_opens_with_the_default_key() {
    for v in [[5, 4, 3], [5, 7, 2]] {
        let (mut c, y) = card(Yubi::new(v));
        assert_eq!(seal(&mut c, PIN, &secret(), TAG, &mut never).unwrap(), sealed_in(&y, 0x95, true));
        {
            let g = y.lock().unwrap();
            assert_eq!(g.writes, vec![GENERATE, PUT_DATA], "{v:?}");
            assert_eq!(g.put, vec![cert_object(0x95)], "{v:?}");
            assert_eq!(g.mgmt, (g.mgmt.0, super::super::factory_management_key().to_vec(), true), "the key changed");
            let (der, _) = read_tlv(&g.objects[&cert_object(0x95)], 0x70).unwrap();
            let c = yk::read_container(der).unwrap();
            assert_eq!((c.tag.as_str(), c.object.len()), (TAG, yk::LEN));
        }
        assert_eq!(*reopen(&y).unwrap(), secret(), "{v:?}");
        assert_eq!(y.lock().unwrap().touches, 1);
    }
}

#[test]
fn seals_with_a_pin_protected_key() {
    let key: Vec<u8> = (1..=24).collect();
    let mut y = Yubi::new([5, 7, 2]);
    y.mgmt = (ALG_AES192, key.clone(), false);
    y.objects.insert(ADMIN_DATA, tlv(0x80, &tlv(0x81, &[0x02])));
    y.objects.insert(PRINTED, tlv(0x88, &tlv(0x89, &key)));
    let (mut c, y) = card(y);
    assert_eq!(seal(&mut c, PIN, &secret(), TAG, &mut never).unwrap(), sealed_in(&y, 0x95, false));
    assert_eq!(*reopen(&y).unwrap(), secret());
}

#[test]
fn asks_for_a_changed_key_three_times_at_most() {
    let key: Vec<u8> = (9..33).collect();
    let mut y = Yubi::new([5, 4, 3]);
    y.mgmt = (ALG_3DES, key.clone(), false);
    let (mut c, y) = card(y);
    let mut asked = Vec::new();
    let mut ask = |n: u8| {
        asked.push(n);
        Some(Zeroizing::new(if n == 3 { key.clone() } else { wrong_key(7) }))
    };
    assert_eq!(seal(&mut c, PIN, &secret(), TAG, &mut ask).unwrap(), sealed_in(&y, 0x95, false));
    assert_eq!(asked, vec![1, 2, 3]);
    assert_eq!(*reopen(&y).unwrap(), secret());
}

/// The owner's card: release keys in slots 82 and 83, with their
/// certificates. cbb takes 95 and leaves both as they were.
#[test]
fn slots_in_use_are_never_touched() {
    let mut y = Yubi::new([5, 7, 2]);
    y.foreign(0x82, true);
    y.foreign(0x83, true);
    let before = (y.objects.clone(), point(&y.slots[&0x82].key), point(&y.slots[&0x83].key));
    let (_, y) = card(y);
    assert_eq!(seal_on(&y, &secret(), TAG).unwrap().place.slot, 0x95);
    let g = y.lock().unwrap();
    assert_eq!(g.objects[&cert_object(0x82)], before.0[&cert_object(0x82)]);
    assert_eq!(g.objects[&cert_object(0x83)], before.0[&cert_object(0x83)]);
    assert_eq!((point(&g.slots[&0x82].key), point(&g.slots[&0x83].key)), (before.1, before.2));
    drop(g);
    // From 95 down: a key without a certificate (95), a certificate
    // without a key (94) and both (93) keep their slots; 92 is the first
    // empty one.
    let mut y = Yubi::new([5, 7, 2]);
    y.foreign(0x95, false);
    y.objects.insert(cert_object(0x94), tlv(0x70, &[0x30, 0]));
    y.foreign(0x93, true);
    let (_, y) = card(y);
    assert_eq!(seal_on(&y, &secret(), TAG).unwrap().place.slot, 0x92);
    assert_eq!(y.lock().unwrap().generated, vec![0x92]);
    assert_eq!(*reopen(&y).unwrap(), secret());
}

/// GET METADATA of an empty slot: 6A88 on the real firmware, 6A82 on some
/// cards; both mean empty.
#[test]
fn an_empty_slot_is_6a88_or_6a82() {
    for empty in [0x6a88, 0x6a82] {
        let mut y = Yubi::new([5, 7, 2]);
        y.empty_sw = empty;
        let (_, y) = card(y);
        assert_eq!(seal_on(&y, &secret(), TAG).unwrap().place.slot, 0x95, "{empty:04x}");
        assert_eq!(*reopen(&y).unwrap(), secret(), "{empty:04x}");
    }
}

#[test]
fn two_groups_share_a_card_in_two_slots() {
    let (_, y) = card(Yubi::new([5, 7, 2]));
    assert_eq!(seal_on(&y, &secret(), TAG).unwrap().place.slot, 0x95);
    assert_eq!(seal_on(&y, &secret_b(), TAG_B).unwrap().place.slot, 0x94);
    assert_eq!(*reopen_for(&y, Some(TAG)).unwrap(), secret());
    assert_eq!(*reopen_for(&y, Some(TAG_B)).unwrap(), secret_b());
    // Without the group, cbb does not choose.
    let which = reopen_for(&y, None).unwrap_err().to_string();
    assert!(which.contains("several recovery keys, in the slots 95, 94"), "{which}");
    let slot = |slot| Which { slot: Some(slot), ..Which::default() };
    assert_eq!(*reopen_which(&y, slot(0x94)).unwrap(), secret_b());
    assert_eq!(reopen_which(&y, slot(0x93)).unwrap_err().to_string(), NONE);
    assert_eq!(*reopen_which(&y, Which { not: &[TAG_B.into()], ..Which::default() }).unwrap(), secret());
    // A group that is not there.
    assert_eq!(reopen_for(&y, Some("00000000000000aa")).unwrap_err().to_string(), NONE);
}

#[test]
fn two_slots_for_one_group_open_neither() {
    let (_, y) = card(Yubi::new([5, 7, 2]));
    seal_on(&y, &secret(), TAG).unwrap();
    {
        let mut g = y.lock().unwrap();
        let (s, o) = (g.slots[&0x95].clone(), g.objects[&cert_object(0x95)].clone());
        g.slots.insert(0x90, s);
        g.objects.insert(cert_object(0x90), o);
    }
    assert_eq!(reopen(&y).unwrap_err().to_string(), TWO_SLOTS);
    // Without the group named too: both name the same group.
    assert_eq!(reopen_for(&y, None).unwrap_err().to_string(), TWO_SLOTS);
    assert_eq!(y.lock().unwrap().touches, 0);
    assert!(!y.lock().unwrap().verified, "asked for the PIN");
}

/// A seal that stops between GENERATE and the container (the card refuses
/// PUT DATA) leaves a key without cbb's certificate: that slot is taken
/// for good, nothing opens there, and the next seal goes one slot down.
#[test]
fn a_seal_that_stops_before_the_certificate_leaves_its_slot_taken() {
    let mut y = Yubi::new([5, 7, 2]);
    y.fail_put = true;
    let (_, y) = card(y);
    assert!(seal_on(&y, &secret(), TAG).is_err());
    {
        let g = y.lock().unwrap();
        assert!(g.slots.contains_key(&0x95), "no key made");
        assert!(!g.objects.contains_key(&cert_object(0x95)), "a certificate written");
    }
    assert_eq!(reopen(&y).unwrap_err().to_string(), NONE);
    y.lock().unwrap().fail_put = false;
    assert_eq!(seal_on(&y, &secret(), TAG).unwrap().place.slot, 0x94);
    assert_eq!(y.lock().unwrap().generated, vec![0x95, 0x94]);
    assert_eq!(*reopen(&y).unwrap(), secret());
}

/// Every stop of sealing comes before the first write: each card would let
/// the default management key write, so a path that wrote first and checked
/// after would show here.
#[test]
fn every_stop_comes_before_any_write() {
    let sealed_one = {
        let (_, y) = card(Yubi::new([5, 4, 3]));
        seal_on(&y, &secret(), TAG).unwrap();
        let g = y.lock().unwrap();
        (g.objects[&cert_object(0x95)].clone(), g.slots[&0x95].clone())
    };
    type Setup = Box<dyn Fn(&mut Yubi)>;
    let cases: Vec<(&str, Setup, &str)> = vec![
        (
            "a card that holds this group's recovery key",
            Box::new({
                let (o, s) = sealed_one.clone();
                move |y| {
                    y.objects.insert(cert_object(0x91), o.clone());
                    y.slots.insert(0x91, s.clone());
                }
            }),
            HOLDS_ONE,
        ),
        (
            "every retired slot in use",
            Box::new(|y| {
                for slot in 0x82..=0x95 {
                    y.foreign(slot, slot % 2 == 0);
                }
            }),
            super::super::NO_FREE_SLOT,
        ),
        ("firmware 5.2.7", Box::new(|y| y.version = Some([5, 2, 7])), FIRMWARE),
        ("firmware 4.3.7", Box::new(|y| y.version = Some([4, 3, 7])), FIRMWARE),
        ("another PIV card, without GET VERSION", Box::new(|y| y.version = None), FIRMWARE),
        (
            "a PIN-derived management key",
            Box::new(|y| {
                y.mgmt = (ALG_3DES, wrong_key(5), false);
                y.objects.insert(ADMIN_DATA, tlv(0x80, &[tlv(0x81, &[0x00]), tlv(0x82, &[9; 16])].concat()));
            }),
            PIN_DERIVED,
        ),
        ("three wrong management keys", Box::new(|y| y.mgmt = (ALG_3DES, wrong_key(5), false)), KEY_TRIES),
    ];
    for (name, setup, want) in cases {
        let mut y = Yubi::new([5, 4, 3]);
        setup(&mut y);
        let before = (y.slots.keys().copied().collect::<std::collections::BTreeSet<_>>(), y.objects.clone());
        let (mut c, y) = card(y);
        let mut wrong = |_: u8| Some(Zeroizing::new(wrong_key(6)));
        let err = seal(&mut c, PIN, &secret(), TAG, &mut wrong).unwrap_err().to_string();
        assert_eq!(err, want, "{name}");
        let g = y.lock().unwrap();
        assert!(g.writes.is_empty(), "{name}: {:?}", g.writes);
        assert_eq!((g.slots.keys().copied().collect(), g.objects.clone()), before, "{name}");
    }
    // A wrong PIN and a tag that is not one stop too.
    let (mut c, y) = card(Yubi::new([5, 4, 3]));
    assert!(seal(&mut c, "654321", &secret(), TAG, &mut never).is_err());
    assert!(seal(&mut c, PIN, &secret(), "0123", &mut never).is_err());
    assert!(y.lock().unwrap().writes.is_empty());
}

#[test]
fn a_key_made_without_the_policies_is_not_written_to() {
    let mut y = Yubi::new([5, 4, 3]);
    y.forced_policy = Some((2, 1));
    let (mut c, y) = card(y);
    assert_eq!(seal(&mut c, PIN, &secret(), TAG, &mut never).unwrap_err().to_string(), NOT_AS_ASKED);
    // GENERATE wrote the key; nothing came after it.
    assert_eq!(y.lock().unwrap().writes, vec![GENERATE]);
    assert!(!y.lock().unwrap().objects.contains_key(&cert_object(0x95)));
    // The key without cbb's certificate keeps the slot taken: a second try
    // goes to 94.
    y.lock().unwrap().forced_policy = None;
    assert_eq!(seal_on(&y, &secret(), TAG).unwrap().place.slot, 0x94);
}

/// A container whose object is changed by f, put back in slot 95.
fn with_object(y: &Y, f: impl Fn(&mut [u8; yk::LEN])) {
    let mut g = y.lock().unwrap();
    let (der, _) = read_tlv(&g.objects[&cert_object(0x95)], 0x70).unwrap();
    let c = yk::read_container(der).unwrap();
    let mut o: [u8; yk::LEN] = c.object.try_into().unwrap();
    f(&mut o);
    let cert = yk::container(&c.tag, &c.point, &o).unwrap();
    g.objects.insert(cert_object(0x95), tlv(0x70, &cert));
}

#[test]
fn opening_refuses_what_is_not_ours_before_the_touch() {
    let sealed_by = |made: u8| {
        let mut y = Yubi::new([5, 4, 3]);
        y.made = made;
        let (_, y) = card(y);
        seal_on(&y, &secret(), TAG).unwrap();
        y
    };
    let sealed = || sealed_by(1);
    // Nothing there; another tool's certificate is not cbb's.
    let mut empty = Yubi::new([5, 4, 3]);
    empty.foreign(0x95, true);
    let (_, y) = card(empty);
    assert_eq!(reopen(&y).unwrap_err().to_string(), NONE);
    // A later version: nothing else is read and the card is not touched.
    let y = sealed();
    with_object(&y, |o| o[4] = 2);
    assert_eq!(reopen(&y).unwrap_err().to_string(), "this YubiKey needs a newer cbb");
    assert_eq!(y.lock().unwrap().touches, 0);
    // A key in the slot that cbb did not ask for.
    let y = sealed();
    y.lock().unwrap().slots.get_mut(&0x95).unwrap().policy = (1, 1);
    assert_eq!(reopen(&y).unwrap_err().to_string(), NOT_AS_ASKED);
    assert_eq!(y.lock().unwrap().touches, 0);
    // A container that names another key than the slot's.
    let y = sealed();
    y.lock().unwrap().slots.get_mut(&0x95).unwrap().key = scalar(99);
    assert_eq!(reopen(&y).unwrap_err().to_string(), NOT_AS_ASKED);
    // An object sealed to another card's key.
    let y = sealed();
    let other = sealed_by(50);
    let o = other.lock().unwrap().objects[&cert_object(0x95)].clone();
    let (der, _) = read_tlv(&o, 0x70).unwrap();
    let theirs: [u8; yk::LEN] = yk::read_container(der).unwrap().object.try_into().unwrap();
    with_object(&y, |o| *o = theirs);
    assert_eq!(reopen(&y).unwrap_err().to_string(), "this YubiKey holds another recovery key");
    // Old firmware.
    let y = sealed();
    y.lock().unwrap().version = Some([5, 2, 7]);
    assert_eq!(reopen(&y).unwrap_err().to_string(), FIRMWARE);
}

#[test]
fn the_management_key_ciphers_are_the_standard_ones() {
    // FIPS 46-3 (Triple DES with three equal keys is single DES) and
    // FIPS 197 (AES-192), appendix C.2.
    let des = cipher(
        ALG_3DES,
        &[[0x13, 0x34, 0x57, 0x79, 0x9b, 0xbc, 0xdf, 0xf1]; 3].concat(),
        &[0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef],
        true,
    );
    assert_eq!(des.unwrap(), [0x85, 0xe8, 0x13, 0x54, 0x0f, 0x0a, 0xb4, 0x05]);
    let key: Vec<u8> = (0..24).collect();
    let plain: Vec<u8> = (0..16).map(|i| i * 0x11).collect();
    let aes = cipher(ALG_AES192, &key, &plain, true).unwrap();
    assert_eq!(aes, [0xdd, 0xa9, 0x7c, 0xa4, 0x86, 0x4c, 0xdf, 0xe0, 0x6e, 0xaf, 0x70, 0xa0, 0xec, 0x0d, 0x71, 0x91]);
    assert_eq!(cipher(ALG_AES192, &key, &aes, false).unwrap(), plain);
    assert!(cipher(ALG_3DES, &key[..16], &plain[..8], true).is_none());
    // FIPS 197, appendix C.1 (AES-128) and C.3 (AES-256).
    let k128: Vec<u8> = (0..16).collect();
    let aes = cipher(ALG_AES128, &k128, &plain, true).unwrap();
    assert_eq!(aes, [0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4, 0xc5, 0x5a]);
    let k256: Vec<u8> = (0..32).collect();
    let aes = cipher(ALG_AES256, &k256, &plain, true).unwrap();
    assert_eq!(aes, [0x8e, 0xa2, 0xb7, 0xca, 0x51, 0x67, 0x45, 0xbf, 0xea, 0xfc, 0x49, 0x90, 0x4b, 0x49, 0x60, 0x89]);
    assert_eq!(cipher(ALG_AES256, &k256, &aes, false).unwrap(), plain);
    assert!(cipher(0x07, &k128, &plain, true).is_none(), "no cipher of that number");
}

/// A card that gives the answers it was given, in order.
struct Script(std::collections::VecDeque<Vec<u8>>);

impl Card for Script {
    fn transmit(&mut self, _: &[u8]) -> Result<Vec<u8>> {
        Ok(self.0.pop_front().unwrap_or_else(|| sw(0x6d00)))
    }
}

fn script(answers: Vec<Vec<u8>>) -> Script {
    Script(answers.into())
}

/// What the card says of its keys and objects, read as Yubico's PIV
/// extensions give it: tags a later firmware adds are passed over; a status
/// word a command does not expect, or a value that does not parse, is
/// refused with what it was.
#[test]
fn metadata_and_objects_are_read_as_the_card_gives_them() {
    let e = |r: Result<()>| r.unwrap_err().to_string();
    let m = metadata(&mut script(vec![ok([tlv(0x01, &[ALG_P256]), tlv(0x06, &[9])].concat())]), 0x95).unwrap();
    assert_eq!(m.unwrap().algorithm, ALG_P256, "a tag it does not know is passed over");
    assert!(e(metadata(&mut script(vec![sw(0x6a80)]), 0x95).map(|_| ())).contains("status 6a80"));
    assert!(e(metadata(&mut script(vec![ok(vec![0x01, 5])]), 0x95).map(|_| ())).contains("metadata does not parse"));

    assert!(e(get_data(&mut script(vec![sw(0x6982)]), &PRINTED).map(|_| ())).contains("PIN first"));
    assert!(e(get_data(&mut script(vec![sw(0x6a80)]), &PRINTED).map(|_| ())).contains("status 6a80"));
    assert!(e(get_data(&mut script(vec![ok(vec![1, 2])]), &PRINTED).map(|_| ())).contains("does not parse"));
    assert!(e(protected_key(&mut script(vec![sw(0x6a82)])).map(|_| ())).contains("protected management key"));

    // ADMIN DATA with a tag it does not know, and one that does not parse.
    let changed = |admin: Vec<u8>| {
        let meta = ok(tlv(0x01, &[ALG_AES192]));
        management(&mut script(vec![meta, ok(tlv(0x53, &admin))]))
    };
    assert!(matches!(changed(tlv(0x80, &tlv(0x83, &[1]))).unwrap(), Management::Changed(ALG_AES192)));
    assert!(e(changed(vec![0x80, 5]).map(|_| ())).contains("admin data does not parse"));
    assert!(e(changed(tlv(0x80, &[0x81, 5])).map(|_| ())).contains("admin data does not parse"));
    assert!(e(management(&mut script(vec![sw(0x6a88)])).map(|_| ())).contains("no management key"));
}

/// Mutual authentication with the management key (Yubico's PIV
/// extensions, GENERAL AUTHENTICATE on 9B): a kind it does not know, a
/// card that refuses, a witness of the wrong size or that does not parse,
/// and an answer that does not parse are refused; a card that turns the
/// key down is a wrong key, not an error.
#[test]
fn the_management_key_authentication_refuses_what_is_not_as_said() {
    let key = super::super::factory_management_key();
    let auth = |answers: Vec<Vec<u8>>, alg: u8| authenticate(&mut script(answers), alg, &key);
    assert!(auth(vec![], 0x07).unwrap_err().to_string().contains("unknown kind"));
    assert!(auth(vec![sw(0x6a80)], ALG_AES192).unwrap_err().to_string().contains("status 6a80"));
    assert!(auth(vec![ok(vec![1])], ALG_AES192).unwrap_err().to_string().contains("challenge does not parse"));
    let short = ok(tlv(0x7c, &tlv(0x80, &[0; 8])));
    assert!(auth(vec![short], ALG_AES192).unwrap_err().to_string().contains("challenge does not parse"));
    let witness = || ok(tlv(0x7c, &tlv(0x80, &[0; 16])));
    assert!(!auth(vec![witness(), sw(0x6982)], ALG_AES192).unwrap(), "turned down");
    assert!(auth(vec![witness(), sw(0x6f00)], ALG_AES192).unwrap_err().to_string().contains("status 6f00"));
    assert!(auth(vec![witness(), ok(vec![1])], ALG_AES192).unwrap_err().to_string().contains("does not parse"));
    assert!(!auth(vec![witness(), ok(tlv(0x7c, &tlv(0x82, &[0; 16])))], ALG_AES192).unwrap(), "another key's");
    let wrong_size = authenticate(&mut script(vec![witness()]), ALG_AES192, &key[..16]);
    assert!(!wrong_size.unwrap(), "a key of another size opens nothing");
}

#[test]
fn the_texts_for_the_caller_name_what_they_warn_of() {
    assert!(DUPLICATES.contains("YubiKey") && DUPLICATES.contains("sheet"));
    assert!(TWO_SLOTS.contains("two") && OTHER_CARD.contains("another"));
    assert!(super::super::NO_FREE_SLOT.contains("slot"));
}

#[test]
fn the_factory_management_key_is_yubicos() {
    let hex: String = super::super::factory_management_key().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "0102030405060708".repeat(3));
}

#[test]
fn the_recovery_opens_the_one_card_with_a_key_in_slot_95() {
    let sealed = |tag: &str| {
        let (_, y) = card(Yubi::new([5, 4, 3]));
        seal_on(&y, &secret(), tag).unwrap();
        let mut g = y.lock().unwrap();
        (g.verified, g.authed, g.touches) = (false, false, 0);
        drop(g);
        y
    };
    let boxed = |y: &Y| -> Box<dyn Card> { Box::new(Shared(y.clone())) };
    // Another card beside it is not asked for the PIN.
    let (other, empty) = (sealed(TAG), card(Yubi::new([5, 7, 2])).1);
    let got = open_among(vec![boxed(&empty), boxed(&other)], PIN, Which::default()).unwrap();
    assert_eq!((*got.secret, got.place), (secret(), sealed_in(&other, 0x95, true).place));
    assert!(!empty.lock().unwrap().verified, "the card without cbb's key was asked for the PIN");
    assert_eq!(other.lock().unwrap().touches, 1);
    // Two cards with a key there: neither is opened.
    let (a, b) = (sealed(TAG), sealed(TAG));
    assert_eq!(
        open_among(vec![boxed(&a), boxed(&b)], PIN, Which::default()).err().unwrap().to_string(),
        super::super::TWO_CARDS
    );
    assert!(!a.lock().unwrap().verified && !b.lock().unwrap().verified);
    // With the group named, the other group's card is passed over.
    let (a, b) = (sealed(TAG), sealed(TAG_B));
    assert_eq!(
        *open_among(vec![boxed(&a), boxed(&b)], PIN, Which { tag: Some(TAG_B), ..Which::default() }).unwrap().secret,
        secret()
    );
    assert!(!a.lock().unwrap().verified, "the other group's card was asked for the PIN");
    // A card without it, and no card at all.
    assert_eq!(open_among(vec![boxed(&empty)], PIN, Which::default()).err().unwrap().to_string(), NONE);
    assert_eq!(open_among(Vec::new(), PIN, Which::default()).err().unwrap().to_string(), super::super::NO_CARD);
}

/// The former recovery key goes from its slot, and nothing else of the card:
/// not the new one, not another group's, not the person's own keys, with a
/// certificate or without one.
#[test]
fn the_former_recovery_key_is_erased_and_nothing_else() {
    for v in [[5, 4, 3], [5, 7, 2]] {
        let mut y = Yubi::new(v);
        y.foreign(0x82, true);
        y.foreign(0x95, false);
        let (_, y) = card(y);
        let before = all(&y);
        let old = seal_on(&y, &secret(), TAG).unwrap().place;
        assert_eq!(old.slot, 0x94, "a key without a certificate keeps its slot");
        let new = seal_on(&y, &secret_b(), TAG_B).unwrap().place;
        let touches = y.lock().unwrap().touches;
        erase_on(&y, &old, &secret()).unwrap();

        assert_eq!(y.lock().unwrap().touches, touches + 1, "the person touches it");
        assert_eq!(reopen(&y).unwrap_err().to_string(), NONE);
        assert_eq!(*reopen_for(&y, Some(TAG_B)).unwrap(), secret_b());
        let after = all(&y);
        assert!(before.0.iter().all(|k| after.0.contains(k)) && before.1.iter().all(|(n, o)| after.1[n] == *o));
        assert!(after.0.iter().any(|(slot, p)| (*slot, sha256(p)) == (new.slot, new.key)));
        assert!(!after.0.iter().any(|(_, p)| sha256(p) == old.key), "{v:?}: the card's key is there still");
        // From 5.7 on the slot is free again; before that a key keeps it taken.
        assert_eq!(y.lock().unwrap().is_empty(old.slot), v >= [5, 7, 0]);
        // It can be said again, and costs nothing more.
        let writes = y.lock().unwrap().writes.len();
        erase_on(&y, &old, &secret()).unwrap();
        assert_eq!(y.lock().unwrap().writes.len(), writes);
    }
}

/// Whatever differs from what cbb noted, nothing is written.
#[test]
fn only_what_cbb_put_there_is_erased() {
    type Setup = Box<dyn Fn(&mut Yubi, &mut Place)>;
    let slot = 0x95;
    let cases: Vec<(&str, Setup, &str)> = vec![
        ("another YubiKey", Box::new(|y, _| y.serial += 1), OTHER_CARD),
        ("another slot, of a foreign key", Box::new(|y, at| (y.foreign(0x90, false), at.slot = 0x90).0), NOT_THAT_KEY),
        ("a foreign key and certificate", Box::new(|y, at| (y.foreign(0x90, true), at.slot = 0x90).0), NOT_THAT_KEY),
        ("a slot of a new recovery key", Box::new(|_, at| at.slot = 0x94), NOT_THAT_KEY),
        ("a key put there since", Box::new(move |y, _| y.foreign(slot, false)), NOT_THAT_KEY),
        (
            "a certificate put there since",
            Box::new(move |y, _| {
                y.objects.insert(cert_object(slot), tlv(0x70, &[0x30, 3, 1, 2, 3]));
            }),
            NOT_THAT_KEY,
        ),
        (
            "the certificate of another recovery key",
            Box::new(move |y, _| {
                let other = y.objects[&cert_object(0x94)].clone();
                y.objects.insert(cert_object(slot), other);
            }),
            NOT_THAT_KEY,
        ),
        (
            "only the certificate of another recovery key",
            Box::new(move |y, _| {
                let other = y.objects[&cert_object(0x94)].clone();
                y.objects.insert(cert_object(slot), other);
                y.slots.remove(&slot);
            }),
            NOT_THAT_KEY,
        ),
        (
            "another key that cbb asked for",
            Box::new(move |y, _| y.slots.get_mut(&slot).unwrap().key = scalar(0x77)),
            NOT_THAT_KEY,
        ),
        ("a noted key that is another", Box::new(|_, at| at.key[0] ^= 1), NOT_THAT_KEY),
        (
            "a key with other policies",
            Box::new(move |y, _| y.slots.get_mut(&slot).unwrap().policy = (1, 1)),
            NOT_THAT_KEY,
        ),
        ("firmware 5.2.7", Box::new(|y, _| y.version = Some([5, 2, 7])), FIRMWARE),
    ];
    for (name, setup, want) in cases {
        let (_, y) = card(Yubi::new([5, 7, 2]));
        let mut at = seal_on(&y, &secret(), TAG).unwrap().place;
        seal_on(&y, &secret_b(), TAG_B).unwrap();
        setup(&mut y.lock().unwrap(), &mut at);
        let (before, writes) = (all(&y), y.lock().unwrap().writes.len());
        fresh(&y);
        let e = erase(&mut Shared(y.clone()), PIN, &at, &|s| *s == secret(), &mut never).unwrap_err();
        assert_eq!(e.to_string(), want, "{name}");
        assert_eq!((all(&y), y.lock().unwrap().writes.len()), (before, writes), "{name}");
        assert!(!y.lock().unwrap().verified, "{name}: asked for the PIN");
    }
    // What the slot opens to is another recovery key, or the PIN is wrong.
    let (mut c, y) = card(Yubi::new([5, 7, 2]));
    let at = seal_on(&y, &secret(), TAG).unwrap().place;
    let (before, writes) = (all(&y), y.lock().unwrap().writes.len());
    assert_eq!(erase_on(&y, &at, &secret_b()).unwrap_err().to_string(), NOT_THAT_KEY);
    fresh(&y);
    assert!(erase(&mut c, "654321", &at, &|_| true, &mut never).is_err());
    assert_eq!((all(&y), y.lock().unwrap().writes.len()), (before, writes));
}

/// The YubiKey is pulled out after each write: what is sealed goes first, so
/// that nothing opens from then on, and the next try ends it.
#[test]
fn an_erasure_that_was_cut_short_goes_on() {
    for v in [[5, 4, 3], [5, 7, 2]] {
        for n in 0..2 {
            let (_, y) = card(Yubi::new(v));
            let at = seal_on(&y, &secret(), TAG).unwrap().place;
            y.lock().unwrap().pulled_after = Some(n);
            assert!(erase_on(&y, &at, &secret()).is_err());
            assert_eq!(reopen(&y).is_ok(), n == 0, "{v:?} {n}");
            y.lock().unwrap().pulled_after = None;
            erase_on(&y, &at, &secret()).unwrap();
            assert!(reopen(&y).is_err());
            assert!(!all(&y).0.iter().any(|(_, p)| sha256(p) == at.key), "{v:?} {n}");
        }
    }
}

/// A slot whose key somebody deleted with another tool has cbb's certificate
/// still, which goes; an empty one is done.
#[test]
fn a_slot_that_was_emptied_already_is_done() {
    let (_, y) = card(Yubi::new([5, 7, 2]));
    let at = seal_on(&y, &secret(), TAG).unwrap().place;
    y.lock().unwrap().slots.clear();
    erase_on(&y, &at, &secret()).unwrap();
    assert!(y.lock().unwrap().is_empty(at.slot));
    let writes = y.lock().unwrap().writes.len();
    erase_on(&y, &at, &secret()).unwrap();
    assert_eq!(y.lock().unwrap().writes.len(), writes);
}
