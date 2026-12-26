// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! An owner key in a chip that asks a person: the change waits for them, and
//! the group goes on (docs/bus-owner.md, "An owner key born in the chip").

#[allow(dead_code, reason = "the tests of the joining use the rest of it")]
mod home;

use cbb_core::bus::error::Error;
use cbb_core::bus::group::Came;
use cbb_core::bus::member::Member;
use cbb_core::bus::node::Signer as _;
use cbb_core::bus::owner::InChip;
use cbb_core::bus::{DeviceId, records::RecordName, records::Records as _};
use home::*;

const DAY: u64 = 24 * 60 * 60_000;

/// What the chip signs once the person confirmed.
fn confirm(home: &mut Home) -> Vec<u8> {
    let (mut key, content) = (home.owner(), home.host().to_sign().unwrap().to_vec());
    key.begin(1, "a test", &content);
    key.ready().unwrap().1.unwrap()
}

/// The owner key, whose private part is in the chip.
fn chip(home: &Home) -> Box<InChip> {
    Box::new(InChip::new(home.owner().public_key()))
}

/// A device that asks to come in, and one that is in.
fn two() -> (Home, usize, DeviceId, DeviceId) {
    let mut home = Home::new();
    let (first, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (phone, _) = home.asks();
    home.admit(phone, "Phone");
    home.is_in(first);
    let (new, shown) = home.new_device("Tablet", None);
    home.take(Came::Link(&shown.link));
    let (tablet, _) = home.asks();
    (home, new, phone, tablet)
}

type Call = fn(&mut Member<'static>, u64, Box<InChip>, DeviceId) -> Result<(), Error>;

const ADMIN: Call = |m, now, key, d| m.set_admin(now, key, d, true);

/// While the person thinks, copies go and time goes by, and no other change
/// begins. Then the change is there with one signature.
#[test]
fn a_change_waits_for_the_person_and_the_group_goes_on() {
    let (mut home, new, phone, tablet) = two();
    let steps: [(Call, DeviceId); 3] = [
        (|m, now, key, d| m.admit(now, key, d, "Tablet"), tablet),
        (ADMIN, tablet),
        (|m, now, key, d| m.remove(now, key, &[d]), tablet),
    ];
    for (n, (step, device)) in steps.into_iter().enumerate() {
        let (now, key) = (home.now, chip(&home));
        let before = home.host().devices().len();
        assert_eq!(step(home.host(), now, key, device), Err(Error::Awaits), "step {n}");
        home.wait(20_000);
        assert_eq!(home.host().devices().len(), before, "step {n} is not there yet");
        let (now, key, other) = (home.now, chip(&home), home.owner());
        assert_eq!(home.host().set_admin(now, key, phone, true).unwrap_err().code(), "owner/asking");
        assert_eq!(home.host().remove(now, other, &[phone]).unwrap_err().code(), "owner/asking");
        let signature = confirm(&mut home);
        home.host().owner_signs(now, Some(&signature)).unwrap();
        home.run();
        assert!(home.host().to_sign().is_none());
        assert_eq!(home.host().owner_signs(now, None).unwrap_err().code(), "owner/no_change");
        match n {
            0 => home.is_in(new),
            1 => assert!(home.host().settings().is_admin(tablet)),
            _ => assert_eq!(home.host().devices().len(), 1),
        }
    }
}

/// The person did not confirm it, or the chip signed something else: nothing
/// changed, and the same change may be asked for again.
#[test]
fn a_change_without_a_signature_that_holds_is_not_made() {
    let (mut home, _, phone, _) = two();
    let before = home.host().settings().clone();
    for bad in [None, Some(vec![7; 4_627]), Some(vec![7; 12])] {
        let (now, key) = (home.now, chip(&home));
        assert_eq!(ADMIN(home.host(), now, key, phone), Err(Error::Awaits));
        assert_eq!(home.host().owner_signs(now, bad.as_deref()), Err(Error::Unsigned));
        home.run();
        assert_eq!(home.host().settings(), &before);
        let kept = home.devices[0].records.load().unwrap();
        assert!(!kept.iter().any(|(name, _)| *name == RecordName::NextSettings));
    }
    let (now, key) = (home.now, chip(&home));
    assert_eq!(ADMIN(home.host(), now, key, phone), Err(Error::Awaits));
    let signature = confirm(&mut home);
    home.host().owner_signs(now, Some(&signature)).unwrap();
}

/// The question stays on the screen for longer than a session lasts, and the
/// host goes off meanwhile: the change is made in the first case, and gone in the other.
#[test]
fn a_question_may_take_days_and_does_not_outlive_the_host() {
    let (mut home, _, phone, _) = two();
    let (now, key) = (home.now, chip(&home));
    assert_eq!(ADMIN(home.host(), now, key, phone), Err(Error::Awaits));
    home.wait(2 * DAY);
    let (now, signature) = (home.now, confirm(&mut home));
    home.host().owner_signs(now, Some(&signature)).unwrap();
    assert!(home.host().settings().is_admin(phone));

    let key = chip(&home);
    assert_eq!(home.host().set_admin(now, key, phone, false), Err(Error::Awaits));
    let records = home.devices[0].records.clone();
    home.devices.clear();
    let host = home.start(&records, "host");
    home.devices.push(host);
    home.run();
    assert!(home.host().to_sign().is_none());
    assert!(home.host().settings().is_admin(phone));
    let (now, owner) = (home.now, home.owner());
    home.host().set_admin(now, owner, phone, false).unwrap();
}
