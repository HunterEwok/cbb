// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::path::{Path, PathBuf};

use cbb_core::records::body::{self, ROLE_MEMBER};
use cbb_core::records::{Recovery, key::ALG_SLH_DSA, pq};
use p256::ecdsa::SigningKey;

use super::*;
use crate::own::Which;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cbb-writers-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn own(dir: &Path) -> Own {
    Own::load_with(dir, &|_| Err(Error::msg("no hardware")), &|| None).unwrap()
}

const T: u64 = 1_800_000_000_000;

/// A group whose root this device holds, with itself and two laptops.
fn group(name: &str) -> (Own, RecordSet) {
    let dir = temp(name);
    let mut o = own(&dir);
    let root = o.make(&dir, Which::Root).unwrap();
    let (k1, k2) = pq::recovery_keys(&[1; 32]).unwrap();
    let k1 = SigningKey::from(&k1).verifying_key().to_sec1_point(false).as_bytes().to_vec();
    let mut set = RecordSet::new(
        Key::es256(root.public()),
        Recovery::new(Key::es256(k1), Key::new(ALG_SLH_DSA, k2.public())).unwrap(),
    );
    let mut me = Device::new(o.member_key(), "desk", ROLE_MEMBER);
    me.holds_root = true;
    me.rights = body::RIGHT_READ | body::RIGHT_SEND;
    let st = set.state();
    set.write_record(&st, &*root, Kind::device(me), T).unwrap();
    for (n, seed) in [("laptop", 7u8), ("old laptop", 8)] {
        let k = SigningKey::from_slice(&[seed; 32]).unwrap();
        let mut d = Device::new(Key::es256(k.verifying_key().to_sec1_point(false).as_bytes().to_vec()), n, ROLE_MEMBER);
        d.rights = body::RIGHT_READ | body::RIGHT_SEND | if seed == 7 { body::RIGHT_HUB } else { 0 };
        let st = set.state();
        set.write_record(&st, &*root, Kind::device(d), T + 1).unwrap();
    }
    (o, set)
}

#[test]
fn the_root_signs_and_a_device_without_keys_does_not() {
    let (o, set) = group("signer");
    let st = set.state();
    assert!(signer(&o, &st).is_some());
    let plain = own(&temp("signer-plain"));
    assert!(signer(&plain, &st).is_none());
}

#[test]
fn a_device_is_found_by_name_or_id() {
    let (_, set) = group("find");
    let st = set.state();
    let laptop = find(&st, "laptop").unwrap();
    assert_eq!(find(&st, &hex(&laptop.id.0[..3])).unwrap().id, laptop.id);
    assert!(find(&st, "lap").is_err(), "a prefix of a name is no name");
    assert!(find(&st, "nobody").is_err());
}

#[test]
fn the_root_removes_freezes_thaws_and_renames() {
    let (o, mut set) = group("write");
    let root = o.root.clone().unwrap();
    let (d, recs) = rename(&mut set, &*root, "laptop", "work laptop", T + 10).unwrap();
    assert_eq!(recs.len(), 1);
    assert_eq!(set.state().device(&d.id).unwrap().name, "work laptop");
    assert!(rename(&mut set, &*root, "work laptop", "desk", T + 11).is_err(), "a name another device has");

    freeze(&mut set, &*root, "work laptop", true, T + 12).unwrap();
    assert!(set.state().device(&d.id).unwrap().frozen);
    freeze(&mut set, &*root, "work laptop", false, T + 13).unwrap();
    assert!(!set.state().device(&d.id).unwrap().frozen);

    let (gone, _) = remove(&mut set, &*root, "old laptop", T + 14).unwrap();
    assert!(set.state().device(&gone.id).is_none());
    assert!(remove(&mut set, &*root, "desk", T + 15).is_err(), "the root's own device");
}

#[test]
fn the_root_removes_every_other_device_to_leave() {
    let (o, mut set) = group("all");
    let root = o.root.clone().unwrap();
    let me = set.state().root_device.unwrap();
    let gone = remove_all(&mut set, &*root, T + 10).unwrap();
    let mut names: Vec<&str> = gone.iter().map(|d| d.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["laptop", "old laptop"]);
    let st = set.state();
    assert_eq!(st.devices.iter().map(|d| d.id).collect::<Vec<_>>(), [me], "the root's own device stays");
    assert!(crate::leave::others_of_root(&st, &me).is_empty(), "it leaves alone now");
    let member = o.member.clone();
    assert!(remove_all(&mut set, &*member, T + 11).is_err(), "only the root's key");
}

#[test]
fn the_root_sets_the_lifetimes_hubs_and_settings() {
    let (o, mut set) = group("group");
    let root = o.root.clone().unwrap();
    set_ttl(&mut set, &*root, Some(120_000), None, T + 8).unwrap();
    assert_eq!((set.state().ttl_ms, set.state().secret_ttl_ms), (Some(120_000), None));
    set_ttl(&mut set, &*root, None, Some(30_000), T + 9).unwrap();
    assert_eq!((set.state().ttl_ms, set.state().secret_ttl_ms), (Some(120_000), Some(30_000)), "each keeps the other");
    assert!(set_ttl(&mut set, &*root, None, Some(90_000), T + 10).is_err(), "a secret lives a minute at most");
    set_hubs(&mut set, &*root, &["laptop".to_string()], T + 11).unwrap();
    let st = set.state();
    assert_eq!(st.hubs, vec![find(&st, "laptop").unwrap().id]);
    assert!(set_hubs(&mut set, &*root, &["old laptop".to_string()], T + 12).is_err(), "no right to be a hub");
    assert!(set_settings(&mut set, &*root, |_| {}, T + 12).unwrap().is_empty(), "nothing changed");
    set_settings(&mut set, &*root, |s| s.shared = !s.shared, T + 13).unwrap();
    assert_ne!(set.state().settings.shared, st.settings.shared);
}

/// A member with the cap hub that an admin admitted gets only base rights;
/// the root lets it be a hub when it names it one, and an admin cannot.
#[test]
fn the_root_lets_an_admitted_member_with_the_cap_hub_be_a_hub() {
    let (o, mut set) = group("admitted-hub");
    let root = o.root.clone().unwrap();
    let dir = temp("admitted-hub-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "laptop", &admin.public(), T + 2).unwrap();
    let k = SigningKey::from_slice(&[9; 32]).unwrap();
    let mut pi = Device::new(Key::es256(k.verifying_key().to_sec1_point(false).as_bytes().to_vec()), "pi", ROLE_MEMBER);
    pi.rights = body::RIGHT_READ | body::RIGHT_SEND;
    pi.caps = body::CAP_HUB;
    let st = set.state();
    set.write_record(&st, &*admin, Kind::device(pi), T + 3).unwrap();
    let st = set.state();
    let id = find(&st, "pi").unwrap().id;
    assert_eq!(find(&st, "pi").unwrap().rights & RIGHT_HUB, 0);

    let e = set_hubs(&mut set, &*admin, &["pi".to_string()], T + 4).unwrap_err();
    assert!(e.message().contains("may not be a hub"), "{e:?}");

    set_hubs(&mut set, &*root, &["pi".to_string(), "laptop".to_string()], T + 5).unwrap();
    let st = set.state();
    assert_ne!(find(&st, "pi").unwrap().rights & RIGHT_HUB, 0);
    assert!(st.hubs.contains(&id), "{:?}", st.hubs);
}

#[test]
fn the_root_makes_a_hub_that_only_passes_copies_on() {
    let (o, mut set) = group("forward-only");
    let root = o.root.clone().unwrap();
    let k = SigningKey::from_slice(&[9; 32]).unwrap();
    let mut pi = Device::new(Key::es256(k.verifying_key().to_sec1_point(false).as_bytes().to_vec()), "pi", ROLE_MEMBER);
    pi.rights = body::RIGHT_READ | body::RIGHT_SEND | body::RIGHT_SECRETS;
    pi.caps = body::CAP_HUB;
    let st = set.state();
    set.write_record(&st, &*root, Kind::device(pi), T + 2).unwrap();
    set_hubs(&mut set, &*root, &["laptop".to_string()], T + 3).unwrap();
    assert!(set_forward_only(&mut set, &*root, "desk", T + 4).is_err(), "the root's own device");
    assert!(set_forward_only(&mut set, &*root, "old laptop", T + 4).is_err(), "no cap hub");

    set_forward_only(&mut set, &*root, "pi", T + 5).unwrap();
    let st = set.state();
    let pi = find(&st, "pi").unwrap();
    assert!(is_forward_only(pi.rights) && pi.rights & body::RIGHT_SECRETS == 0, "{:b}", pi.rights);
    let laptop = find(&st, "laptop").unwrap().id;
    assert_eq!(st.hubs, vec![laptop, pi.id], "after the hubs named already");
    // Again: nothing more to write.
    assert!(set_forward_only(&mut set, &*root, "pi", T + 6).unwrap().is_empty());
    assert!(!is_forward_only(find(&st, "laptop").unwrap().rights));

    // A rootless install is never a hub, not even one that passes copies on.
    let k = SigningKey::from_slice(&[10; 32]).unwrap();
    let mut user =
        Device::new(Key::es256(k.verifying_key().to_sec1_point(false).as_bytes().to_vec()), "user box", ROLE_MEMBER);
    user.rights = body::RIGHT_READ | body::RIGHT_SEND;
    user.caps = body::CAP_HUB;
    user.store = body::STORE_ROOTLESS;
    let st = set.state();
    set.write_record(&st, &*root, Kind::device(user), T + 7).unwrap();
    let err = set_forward_only(&mut set, &*root, "user box", T + 8).unwrap_err();
    assert!(err.to_string().contains("without root"), "{err}");
    assert!(!is_forward_only(find(&set.state(), "user box").unwrap().rights));
}

/// The root records where a member's keys live as its hello says: `file`
/// moves to `hardware`, and `rootless` takes the admin key away; nothing
/// else signs, nor does an admin.
#[test]
fn the_root_records_the_store_a_hello_says() {
    use body::{STORE_FILE, STORE_HARDWARE, STORE_ROOTLESS};
    let (o, mut set) = group("store");
    let root = o.root.clone().unwrap();
    let dir = temp("store-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "laptop", &admin.public(), T + 2).unwrap();
    let st = set.state();
    let (laptop, old, desk) =
        (find(&st, "laptop").unwrap().id, find(&st, "old laptop").unwrap().id, find(&st, "desk").unwrap().id);

    assert!(store_from_hello(&mut set, &*admin, &old, STORE_HARDWARE, T + 3).unwrap().is_none(), "an admin");
    assert!(store_from_hello(&mut set, &*root, &old, STORE_FILE, T + 3).unwrap().is_none(), "the same");
    assert!(store_from_hello(&mut set, &*root, &desk, STORE_ROOTLESS, T + 3).unwrap().is_none(), "the root's own");
    assert!(store_from_hello(&mut set, &*root, &old, STORE_HARDWARE, T + 4).unwrap().is_some());
    assert_eq!(set.state().device(&old).unwrap().store, STORE_HARDWARE);
    assert!(store_from_hello(&mut set, &*root, &old, STORE_HARDWARE, T + 5).unwrap().is_none(), "said already");
    assert!(store_from_hello(&mut set, &*root, &old, STORE_FILE, T + 5).unwrap().is_none(), "never back to a file");

    assert!(store_from_hello(&mut set, &*root, &laptop, STORE_ROOTLESS, T + 6).unwrap().is_some());
    let d = set.state().device(&laptop).unwrap().clone();
    assert_eq!((d.store, d.admin, d.powers, d.commands), (STORE_ROOTLESS, None, 0, 0));
    assert_eq!(d.name, "laptop", "the rest stays");
}

/// An admin key that signed two histories (a computer brought back from a
/// backup): the root voids both, the key signs again below the fork, and
/// an admin cannot resolve, nor can anyone when no key forked.
#[test]
fn the_root_voids_both_histories_of_an_admin_key() {
    let (o, mut set) = group("resolve");
    let root = o.root.clone().unwrap();
    let dir = temp("resolve-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "laptop", &admin.public(), T + 2).unwrap();
    assert!(resolve(&mut set, &*root, T + 3).unwrap_err().message().contains("no key"));
    // The admin admits attic; brought back from a backup, it signs another
    // record with the same seq.
    let device = |name: &str, seed: u8| {
        let k = SigningKey::from_slice(&[seed; 32]).unwrap();
        let mut d =
            Device::new(Key::es256(k.verifying_key().to_sec1_point(false).as_bytes().to_vec()), name, ROLE_MEMBER);
        d.rights = body::RIGHT_READ | body::RIGHT_SEND;
        d
    };
    let st = set.state();
    let first = set.write_record(&st, &*admin, Kind::device(device("attic", 20)), T + 4).unwrap();
    let b = first[0].body().clone();
    let twin = Record::sign(
        cbb_core::records::Body { kind: Kind::device(device("cellar", 21)), time_ms: T + 5, ..b },
        &*admin,
    )
    .unwrap();
    set.insert_all([twin]);
    let st = set.state();
    assert_eq!(two_histories(&st), vec!["laptop".to_string()]);

    let e = resolve(&mut set, &*admin, T + 6).unwrap_err();
    assert!(e.message().contains("only the group's root"), "{e:?}");
    let (who, recs) = resolve(&mut set, &*root, T + 6).unwrap();
    assert_eq!((who, recs.len()), (vec!["laptop".to_string()], 1));
    let st = set.state();
    assert!(two_histories(&st).is_empty(), "{:?}", st.conflicts);
    assert!(find(&st, "attic").is_err() && find(&st, "cellar").is_err(), "both sides are void");
    let st = set.state();
    set.write_record(&st, &*admin, Kind::device(device("shed", 22)), T + 7).unwrap();
    assert!(find(&set.state(), "shed").is_ok(), "the admin goes on below the fork");
}

/// The key the tests' watches make, as a SEC1 point.
fn point_of(seed: u8) -> Vec<u8> {
    SigningKey::from_slice(&[seed; 32]).unwrap().verifying_key().to_sec1_point(false).as_bytes().to_vec()
}

/// The root adds a watch with the key the watch made as its admin key and
/// a watch's grants; each watch gets a member key of its own, and what
/// another key of the group holds, another device's name, a system that is
/// no watch's or a key that is not the root's is refused (D-140). The
/// watch joins as no admin, with a member's rights like any device
/// (D-148), and the root makes it one with the key it offered, with the one
/// admin set.
#[test]
fn the_root_adds_a_watch_whose_member_key_nobody_keeps() {
    use cbb_core::records::body::{RIGHT_READ, RIGHT_SECRETS, RIGHT_SEND, ROLE_WATCH, admin_grants};
    let (o, mut set) = group("watch");
    let root = o.root.clone().unwrap();
    let (id, recs) = add_watch(&mut set, &*root, " Wrist ", "harmonyos", &point_of(9), None, T + 10).unwrap();
    assert_eq!(recs.len(), 1);
    let st = set.state();
    let w = st.device(&id).unwrap();
    assert_eq!((w.role, w.rights, w.name.as_str()), (ROLE_WATCH, RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS, "Wrist"));
    assert_eq!(w.caps, 0, "a watch's app runs in a sandbox: no hub, nothing it says of itself");
    assert_eq!((w.admin, w.powers, w.commands), (None, 0, 0));
    drop(st);
    make_admin(&mut set, &*root, "Wrist", &point_of(9), T + 10).unwrap();
    let st = set.state();
    let w = st.device(&id).unwrap();
    assert_eq!(w.admin, Some(Key::es256(point_of(9)).hash()));
    assert_eq!((w.powers, w.commands), admin_grants());
    let (id2, _) = add_watch(&mut set, &*root, "Second", "wearos", &point_of(10), None, T + 11).unwrap();
    assert_ne!(id, id2, "one member key for both watches");
    assert!(
        add_watch(&mut set, &*root, "Third", "harmonyos", &point_of(9), None, T + 12).is_err(),
        "an admin key taken"
    );
    assert!(add_watch(&mut set, &*root, "Wrist", "watchos", &point_of(11), None, T + 12).is_err(), "a name taken");
    assert!(add_watch(&mut set, &*root, "Third", "linux", &point_of(11), None, T + 12).is_err(), "no watch's system");
    let other = cbb_core::identity::FileKey::new(&cbb_core::identity::new_key().unwrap()).unwrap();
    assert!(add_watch(&mut set, &other, "Third", "harmonyos", &point_of(11), None, T + 12).is_err(), "not the root");
}

/// A watch that made its own member key for its own network (D-146) is
/// known by it: its device ID comes from that key, which may be neither
/// its admin key nor another key of the group.
#[test]
fn a_watch_with_a_member_key_of_its_own_is_known_by_it() {
    let (o, mut set) = group("watch");
    let root = o.root.clone().unwrap();
    let (id, _) = add_watch(&mut set, &*root, "Wrist", "watchos", &point_of(9), Some(&point_of(12)), T + 10).unwrap();
    assert_eq!(id, Key::es256(point_of(12)).device_id());
    let same = add_watch(&mut set, &*root, "Other", "watchos", &point_of(13), Some(&point_of(13)), T + 11);
    assert!(same.is_err(), "its admin key");
    make_admin(&mut set, &*root, "Wrist", &point_of(9), T + 10).unwrap();
    let taken = add_watch(&mut set, &*root, "Other", "watchos", &point_of(14), Some(&point_of(12)), T + 11);
    assert!(taken.is_err(), "a key the group knows");
    let admins = add_watch(&mut set, &*root, "Other", "watchos", &point_of(14), Some(&point_of(9)), T + 11);
    assert!(admins.is_err(), "another watch's admin key");
}

/// A watch's member key reads and sends as any device's (D-148): its keys
/// statement verifies, a copy is sealed to it, and a copy it signs counts.
#[test]
fn a_watchs_member_key_reads_and_sends_like_any_devices() {
    use cbb_core::content::Content;
    use cbb_core::copies::{self, Made, Reader};
    use cbb_core::hlc::Timestamp;
    use cbb_core::records::key::{ALG_XWING, XWING_PUBLIC};
    use cbb_core::records::statement::{self, Statement};
    let (o, mut set) = group("watch-key");
    let root = o.root.clone().unwrap();
    // The key add_watch drops at once, kept here for the test alone.
    let member = cbb_core::identity::FileKey::new(&cbb_core::identity::new_key().unwrap()).unwrap();
    let (id, _) =
        add_watch_with(&mut set, &*root, &member.public(), "Wrist", "harmonyos", &point_of(9), T + 10).unwrap();
    let st = set.state();
    let body = statement::Body {
        group: st.group,
        signer: Key::es256(member.public()).hash(),
        epoch: 1,
        time_ms: T + 11,
        seal: Key::new(ALG_XWING, vec![3; XWING_PUBLIC]),
        held: false,
    };
    let s = Statement::sign(body, &member).unwrap();
    let sealing = statement::choose(&st, [&s]);
    assert!(sealing.contains_key(&id), "the watch's statement verifies");
    let content = Content::text("for the group", false);
    let desk = o.member_key().device_id();
    assert!(copies::readers(&st, &sealing, &content, &desk, &[], None).iter().any(|r| r.id == id));

    let laptop = find(&st, "laptop").unwrap().id;
    let seal = cbb_core::seal::public_key(&cbb_core::seal::generate_secret().unwrap()).unwrap();
    let made = Made { id: [1; 16], time: Timestamp { wall: (T + 12) as i64, logical: 0 }, blob: None };
    let copy = copies::seal(&member, &[Reader { id: laptop, epoch: 1, seal }], &made, &content).unwrap();
    let v = cbb_core::format::cbor::decode(&copy).unwrap();
    assert!(copies::check(&v, &st).is_ok());
}

/// The root takes an admin's rights back: the device stays a member, its
/// admin key is no admin's and signs nothing; an admin cannot take them,
/// nor anyone from a device that is no admin.
#[test]
fn the_root_takes_admin_rights_back() {
    let (o, mut set) = group("take-admin");
    let root = o.root.clone().unwrap();
    let dir = temp("take-admin-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "laptop", &admin.public(), T + 2).unwrap();
    let hash = Key::es256(admin.public()).hash();
    assert!(set.state().may_command(&hash));

    let dir2 = temp("take-admin-other");
    let other = own(&dir2).make(&dir2, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "old laptop", &other.public(), T + 3).unwrap();
    let e = take_admin(&mut set, &*other, "laptop", T + 4).unwrap_err();
    assert!(e.message().contains("main device"), "{e:?}");

    let (d, recs) = take_admin(&mut set, &*root, "laptop", T + 5).unwrap();
    assert_eq!(recs.len(), 1);
    let st = set.state();
    assert!(st.device(&d.id).is_some_and(|x| x.admin.is_none()), "still a member, no admin");
    assert!(!st.may_command(&hash), "its admin key signs nothing");
    assert!(take_admin(&mut set, &*root, "laptop", T + 6).is_err(), "no admin any more");
    assert!(take_admin(&mut set, &*root, "desk", T + 7).is_err(), "the root's own device");
    assert!(make_admin(&mut set, &*root, "laptop", &admin.public(), T + 8).is_err(), "the same key never again");
}

/// The root records what a device's attestation proves (docs/protocol.md,
/// section 17; docs/format.md: `proof` only with `store` 4, proven): a
/// key that is not the record's, the root's own device, a record that
/// says it already, and a signer that is not the root change nothing; a
/// revoked proof takes proven back to hardware only.
#[test]
fn the_root_records_what_an_attestation_proves() {
    use body::{STORE_HARDWARE, STORE_PROVEN};
    let (o, mut set) = group("proven");
    let root = o.root.clone().unwrap();
    let st = set.state();
    let laptop = find(&st, "laptop").unwrap().clone();
    let desk = find(&st, "desk").unwrap().clone();
    let (id, key) = (laptop.id, laptop.key.hash());
    let tpm = Shown::Store { store: STORE_PROVEN, proof: 3 };

    let dir = temp("proven-other");
    let other = own(&dir).make(&dir, Which::Admin).unwrap();
    assert!(record_proven(&mut set, &*other, &id, &key, tpm, T + 2).unwrap().is_none(), "not the root");
    assert!(record_proven(&mut set, &*root, &id, &desk.key.hash(), tpm, T + 2).unwrap().is_none(), "another key");
    assert!(record_proven(&mut set, &*root, &desk.id, &desk.key.hash(), tpm, T + 2).unwrap().is_none(), "the root's");
    let nobody = DeviceId([9; 16]);
    assert!(record_proven(&mut set, &*root, &nobody, &key, tpm, T + 2).unwrap().is_none(), "no such device");
    assert!(record_proven(&mut set, &*root, &id, &key, Shown::NotProven, T + 2).unwrap().is_none(), "never proven");

    let (d, store, proof) = record_proven(&mut set, &*root, &id, &key, tpm, T + 3).unwrap().unwrap();
    assert_eq!((d.name.as_str(), store, proof), ("laptop", STORE_PROVEN, 3));
    let now = set.state().device(&id).unwrap().clone();
    assert_eq!((now.store, now.proof), (STORE_PROVEN, 3));
    assert!(record_proven(&mut set, &*root, &id, &key, tpm, T + 4).unwrap().is_none(), "said already");

    // Hardware carries no proof, whatever the evidence named.
    let hw = Shown::Store { store: STORE_HARDWARE, proof: 1 };
    record_proven(&mut set, &*root, &id, &key, hw, T + 5).unwrap().unwrap();
    assert_eq!((set.state().device(&id).unwrap().store, set.state().device(&id).unwrap().proof), (STORE_HARDWARE, 0));
    record_proven(&mut set, &*root, &id, &key, tpm, T + 6).unwrap().unwrap();
    let (_, store, proof) = record_proven(&mut set, &*root, &id, &key, Shown::NotProven, T + 7).unwrap().unwrap();
    assert_eq!((store, proof), (STORE_HARDWARE, 0));
    assert_eq!(set.state().device(&id).unwrap().name, "laptop", "the rest stays");
}

/// What freezing refuses (docs/protocol.md, section 10): the root's own
/// device, a device frozen already or not frozen; an admin freezes only
/// another device's admin key, never a plain member, and only the root (or
/// an admin with the powers to thaw and remove admins) thaws.
#[test]
fn freezing_refuses_what_its_rules_do_not_allow() {
    let (o, mut set) = group("freeze-rules");
    let root = o.root.clone().unwrap();
    let e = freeze(&mut set, &*root, "desk", true, T + 2).unwrap_err();
    assert!(e.message().contains("holds the group's root, which nobody freezes"), "{}", e.message());
    let e = freeze(&mut set, &*root, "laptop", false, T + 2).unwrap_err();
    assert!(e.message().contains("laptop is not frozen"), "{}", e.message());

    let dir = temp("freeze-rules-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "laptop", &admin.public(), T + 3).unwrap();
    let e = freeze(&mut set, &*admin, "old laptop", true, T + 4).unwrap_err();
    assert!(e.message().contains("old laptop is no admin, and an admin freezes only admins"), "{}", e.message());

    let dir = temp("freeze-rules-other");
    let other = own(&dir).make(&dir, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "old laptop", &other.public(), T + 5).unwrap();
    let (d, _) = freeze(&mut set, &*admin, "old laptop", true, T + 6).unwrap();
    let st = set.state();
    assert!(st.device(&d.id).unwrap().frozen);
    let e = freeze(&mut set, &*admin, "old laptop", true, T + 7).unwrap_err();
    assert!(e.message().contains("old laptop is frozen already"), "{}", e.message());
    // Any admin unfreezes another (D-148).
    freeze(&mut set, &*admin, "old laptop", false, T + 8).unwrap();
    assert!(!set.state().device(&d.id).unwrap().frozen);
}

/// A computer whose admin key the root took back keeps the cap hub but not
/// the right: the root names it among the hubs as it makes it one, and an
/// admin's or a device the records let serve already gets nothing written.
#[test]
fn the_root_names_a_hub_whose_admin_key_it_took_back() {
    let (o, mut set) = group("name-hub");
    let root = o.root.clone().unwrap();
    let dir = temp("name-hub-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    let k = SigningKey::from_slice(&[10; 32]).unwrap();
    let mut mac =
        Device::new(Key::es256(k.verifying_key().to_sec1_point(false).as_bytes().to_vec()), "mac", ROLE_MEMBER);
    mac.rights = body::RIGHT_READ | body::RIGHT_SEND;
    mac.caps = body::CAP_HUB | body::CAP_ADMIN;
    let st = set.state();
    set.write_record(&st, &*root, Kind::device(mac), T + 2).unwrap();
    make_admin(&mut set, &*root, "mac", &admin.public(), T + 3).unwrap();
    let id = find(&set.state(), "mac").unwrap().id;
    assert!(set.state().may_be_hub(&id), "an admin computer may serve");
    assert!(name_hub(&mut set, &*root, "mac", T + 4).unwrap().is_empty(), "nothing to name");

    take_admin(&mut set, &*root, "mac", T + 5).unwrap();
    assert!(!set.state().may_be_hub(&id), "no admin key, not named");
    assert!(name_hub(&mut set, &*admin, "mac", T + 6).unwrap().is_empty(), "an admin names no hub");

    assert!(!name_hub(&mut set, &*root, "mac", T + 7).unwrap().is_empty());
    let st = set.state();
    assert!(st.may_be_hub(&id), "named by the root");
    assert!(st.hubs.contains(&id), "{:?}", st.hubs);
    assert!(name_hub(&mut set, &*root, "laptop", T + 8).unwrap().is_empty(), "the laptop has no cap hub");
}

/// The notices a group gives (docs/apps.md, "Notices"): a removal the root
/// signs while an admin has not confirmed it waits, the admin's device owes
/// the confirmation, and a frozen admin holds the removal back; a group with
/// nothing waiting has no notices.
#[test]
fn a_removal_an_admin_has_not_confirmed_gives_its_notices() {
    let (o, mut set) = group("notices");
    let root = o.root.clone().unwrap();
    let me = set.state().root_device.unwrap();
    assert!(crate::notices::of(&set, &me, T).is_empty(), "nothing waits yet");
    let dir = temp("notices-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    let (laptop, _) = make_admin(&mut set, &*root, "laptop", &admin.public(), T + 2).unwrap();
    remove(&mut set, &*root, "old laptop", T + 3).unwrap();

    let kinds = |n: &[serde_json::Value]| n.iter().map(|v| v["kind"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let on_root = crate::notices::of(&set, &me, T + 4);
    assert!(kinds(&on_root).contains(&"removals_waiting".to_string()), "{on_root:?}");
    assert!(!kinds(&on_root).contains(&"ack_owed".to_string()), "the root owes no confirmation");
    assert!(on_root.iter().all(|v| v["dismissable"] == false), "these stay until they are over");

    let on_admin = crate::notices::of(&set, &laptop.id, T + 4);
    let owed = on_admin.iter().find(|v| v["kind"] == "ack_owed").unwrap_or_else(|| panic!("{on_admin:?}"));
    assert_eq!(owed["args"]["removals"], 1);
    assert!(owed["args"]["days_left"].as_u64().is_some_and(|d| d > 0), "{owed}");

    freeze(&mut set, &*root, "laptop", true, T + 5).unwrap();
    let frozen = crate::notices::of(&set, &me, T + 6);
    let held = frozen.iter().find(|v| v["kind"] == "frozen_holding").unwrap_or_else(|| panic!("{frozen:?}"));
    let id = crate::roster::id_text(&laptop.id);
    assert_eq!(held["id"], format!("frozen_holding:{id}"));
    assert_eq!(held["args"]["device"], id);
}

/// The leave of a root while the service does not run names the devices it
/// removes from the device's own files (`leave::others_in`); a folder with
/// no group, or a damaged one, names none, and the group leaves as it is.
#[test]
fn a_roots_leave_names_the_others_from_its_files() {
    let (_, set) = group("others-in");
    let dir = std::env::temp_dir().join(format!("cbb-writers-others-in-{}", std::process::id()));
    assert!(crate::leave::others_in(&dir).is_empty(), "no group in the folder yet");
    let local = crate::set::local_key(&dir).unwrap();
    crate::set::save(&dir, &set, &local).unwrap();
    let mut names = crate::leave::others_in(&dir);
    names.sort_unstable();
    assert_eq!(names, ["laptop", "old laptop"]);

    std::fs::write(dir.join(crate::set::FILE_NAME), b"not a group").unwrap();
    assert!(crate::leave::others_in(&dir).is_empty(), "a damaged group names none");
    std::fs::write(dir.join(crate::set::LOCAL_FILE), b"{").unwrap();
    assert!(crate::leave::others_in(&dir).is_empty(), "a damaged local key names none");
}

/// The root removes an admin whose key signed two histories with the
/// removal that names what it has seen (`write_removal`), so that both
/// histories end with it.
#[test]
fn the_root_removes_an_admin_with_two_histories() {
    let (o, mut set) = group("remove-fork");
    let root = o.root.clone().unwrap();
    let dir = temp("remove-fork-admin");
    let admin = own(&dir).make(&dir, Which::Admin).unwrap();
    make_admin(&mut set, &*root, "laptop", &admin.public(), T + 2).unwrap();
    let device = |name: &str, seed: u8| {
        let k = SigningKey::from_slice(&[seed; 32]).unwrap();
        let mut d =
            Device::new(Key::es256(k.verifying_key().to_sec1_point(false).as_bytes().to_vec()), name, ROLE_MEMBER);
        d.rights = body::RIGHT_READ | body::RIGHT_SEND;
        d
    };
    let st = set.state();
    let first = set.write_record(&st, &*admin, Kind::device(device("attic", 20)), T + 4).unwrap();
    let b = first[0].body().clone();
    let twin = Record::sign(
        cbb_core::records::Body { kind: Kind::device(device("cellar", 21)), time_ms: T + 5, ..b },
        &*admin,
    )
    .unwrap();
    set.insert_all([twin]);
    assert_eq!(two_histories(&set.state()), vec!["laptop".to_string()]);

    let (gone, recs) = remove(&mut set, &*root, "laptop", T + 6).unwrap();
    assert_eq!(gone.name, "laptop");
    assert!(!recs.is_empty());
    let st = set.state();
    assert!(find(&st, "laptop").is_err(), "the admin is gone");
    assert!(!st.may_command(&Key::es256(admin.public()).hash()), "its admin key signs nothing");
}
