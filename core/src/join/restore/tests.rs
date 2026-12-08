// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device in no group restores the group with its recovery key: the ask's
//! proof, the Welcome's checks, and the change the member keeps.

use super::*;
use crate::join::welcome::Refusal;
use crate::records::body::{Device, RIGHT_READ, RIGHT_SECRETS, RIGHT_SEND, ROLE_MEMBER, ROLE_PHONE};
use crate::records::set::RecordSet;
use crate::testkit::{G, k, recovery, rk2};

/// A group of a root phone and a laptop, as the laptop's member holds it.
fn group() -> G {
    let mut g = G::new();
    g.device("phone", ROLE_PHONE, RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS, |d| d.holds_root = true);
    g.device("laptop", ROLE_MEMBER, RIGHT_READ | RIGHT_SEND, |_| {});
    g
}

#[test]
fn only_the_groups_recovery_key_gets_the_set() {
    let (asker, member) = (k("new phone").hash, k("laptop").hash);
    let f = ask(&k("recovery"), &asker, &member).unwrap();
    let msg = &f[4..];
    assert_eq!(type_of(msg), Some(T_ASK));
    check_ask(msg, &recovery(), &asker, &member).unwrap();
    // The proof is of this connection's two ends only.
    assert_eq!(check_ask(msg, &recovery(), &k("other").hash, &member), Err(RULE_SIG));
    assert_eq!(check_ask(msg, &recovery(), &asker, &k("other").hash), Err(RULE_SIG));
    // Another group's recovery key, or another key's signature.
    let other = ask(&k("not recovery"), &asker, &member).unwrap();
    assert_eq!(check_ask(&other[4..], &recovery(), &asker, &member), Err(RULE_KEY));
    assert!(check_ask(&done_message()[4..], &recovery(), &asker, &member).is_err());
}

/// A message of another type in the ask's or the set's place is refused.
// refuses: restore/shape
#[test]
fn a_message_of_another_type_is_no_ask_and_no_set() {
    let (asker, member) = (k("new phone").hash, k("laptop").hash);
    let done = done_message();
    assert_eq!(check_ask(&done[4..], &recovery(), &asker, &member), Err(RULE_SHAPE));
    let f = ask(&k("recovery"), &asker, &member).unwrap();
    assert!(matches!(read_set(&f[4..]), Err(RULE_SHAPE)));
    assert!(!is_done(&f[4..]));
}

#[test]
fn a_device_in_no_group_becomes_the_root() {
    let g = group();
    let member_st = g.set.state();
    let laptop = k("laptop").hash;
    // The member sends the whole set, as to a device of the group.
    let (w, parts) = Welcome::build(&g.set, &member_st, &laptop, &laptop, 5_000).unwrap();
    assert!(parts.is_empty());
    let frame = set_message(&w);
    let got = read_set(&frame[4..]).unwrap();
    // The device checks it with its recovery key: no record names it yet.
    let (mut set, st) = got.check_restore(&recovery(), Some(&g.gid)).unwrap();
    assert!(st.device_by_key(&k("new phone").hash).is_none());
    // It writes the change of root, its own record signed by its new root.
    let mut me = Device::new(k("new phone").key.clone(), "new phone", ROLE_PHONE);
    me.rights = RIGHT_READ | RIGHT_SEND | RIGHT_SECRETS;
    me.holds_root = true;
    let w = set.write_change(&st, &k("recovery"), rk2(), &k("new root"), me, &[], false, 6_000).unwrap();
    let after = set.state();
    let mine = after.device_by_key(&k("new phone").hash).unwrap();
    assert_eq!(after.root_device, Some(mine.id));
    // The member keeps it as any change of root.
    let mut kept: RecordSet = g.set.clone();
    let mut recs = vec![w.record.clone()];
    recs.extend(w.first.iter().cloned());
    let list = w.list.encode();
    kept.take_part(&recs, &[list.as_slice()]);
    let st = kept.state();
    assert_eq!(st.root_device, Some(mine.id));
    assert!(st.device_by_key(&laptop).is_some(), "everyone stays");
    assert!(is_done(&done_message()[4..]));
}

#[test]
fn another_groups_welcome_is_refused() {
    let g = group();
    let laptop = k("laptop").hash;
    let (w, _) = Welcome::build(&g.set, &g.set.state(), &laptop, &laptop, 5_000).unwrap();
    // A sheet of another group.
    let mut other = recovery();
    other.k1 = k("not recovery").key;
    assert_eq!(w.check_restore(&other, None).err(), Some(Refusal::OtherGroup));
    // The sheet's Group ID is not this group's.
    let gid = crate::records::DeviceId([9; 16]);
    assert_eq!(w.check_restore(&recovery(), Some(&gid)).err(), Some(Refusal::OtherGroup));
    // Without the sheet's Group ID the recovery key alone decides.
    assert!(w.check_restore(&recovery(), None).is_ok());
    // A Welcome without its digest is no restore's.
    let mut bare = w.clone();
    bare.digest = None;
    assert_eq!(bare.check_restore(&recovery(), None).err(), Some(Refusal::Damaged));
}
