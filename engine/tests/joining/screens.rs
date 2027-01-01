// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The screens of the apps (`screens/`) over the real engine: a group is made
//! and left (CR, LV), and a device joins by a code (AD, JN), also through an
//! admin.

use cbb_api::v1::screen::{Content, wait::What};
use cbb_api::v1::screen_open::Camera;
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{create_screen, joining_screen::Step, leave_screen};
use cbb_engine::cpb::disk::Unopened;
use cbb_screens::names::{self, ad, cr, jn, lv};

use super::devices::app::App;
use super::*;

fn open(d: &Device, screen: &str, camera: Camera) -> App {
    App::opens(
        d,
        api::ScreenOpen { screen: screen.into(), camera: camera.into(), name: d.name.into(), ..Default::default() },
    )
}

fn code(text: &str) -> Option<With> {
    Some(With::Code(text.into()))
}

impl App {
    fn at(&self) -> (Step, &str) {
        (self.joining().step(), self.problem())
    }

    /// Hears the engine until the screen is at this step.
    fn comes_to(&mut self, d: &Device, step: Step) {
        self.sees(d, &format!("{step:?}"), |a| a.joining().step() == step);
    }

    fn comes_to_wait(&mut self, d: &Device, what: What) {
        self.sees(d, &format!("{what:?}"), |a| a.waits() == Some(what));
    }

    fn code(&self) -> &cbb_api::v1::process_state::ShowCode {
        self.joining().code.as_ref().unwrap()
    }

    fn making(&self) -> (create_screen::Step, &str) {
        let Content::Create(c) = self.content_of() else { panic!("{:?}", self.shown) };
        (c.step(), self.problem())
    }

    fn leaving(&self) -> (&api::LeaveScreen, &str) {
        let Content::Leave(l) = self.content_of() else { panic!("{:?}", self.shown) };
        (l, self.problem())
    }

    /// From the opening of CR to the recovery key.
    fn makes(&mut self, d: &Device) {
        assert_eq!(self.shown.as_ref().unwrap().now, cr::CREATE);
        self.presses(d, cr::CREATE, None);
        assert_eq!(self.making(), (create_screen::Step::KeysInFile, ""));
        self.presses(d, cr::KEYS_IN_FILE, None);
        assert_eq!(self.making(), (create_screen::Step::Key, ""));
        let Content::Create(c) = self.content_of() else { panic!() };
        assert_eq!(c.key.as_ref().unwrap().text.len(), 4);
    }
}

/// A new device whose screen shows its code, and a phone of the group that reads it.
fn read(host: &Device, new: &Device) -> (App, App) {
    let joins = open(new, names::JN, Camera::Unspecified);
    assert_eq!(joins.at(), (Step::Show, ""));
    let mut adds = open(host, names::AD, Camera::First);
    assert_eq!(adds.at(), (Step::Take, ""));
    adds.presses(host, ad::CODE, code(&joins.code().qr));
    adds.comes_to(host, Step::Asks);
    assert_eq!(adds.joining().asks.as_ref().unwrap().name, new.name);
    (adds, joins)
}

#[test]
fn a_group_is_made_and_left_by_the_screens() {
    let mut d = Device::new("screen-cr", "Mac");
    let mut app = open(&d, names::CR, Camera::Unspecified);
    app.makes(&d);
    // The engine starts anew before the person kept the key: it is of no group.
    app.restarts(&mut d);
    assert_eq!(app.making(), (create_screen::Step::Over, "create/interrupted"));
    assert!(!d.hello().in_group);

    let mut app = open(&d, names::CR, Camera::Unspecified);
    d.person.says(Some(Unopened::Declined));
    app.presses(&d, cr::CREATE, None);
    app.presses(&d, cr::KEYS_IN_FILE, None);
    assert_eq!(app.making(), (create_screen::Step::Over, "owner/declined"));
    d.person.says(None);

    let mut app = open(&d, names::CR, Camera::Unspecified);
    app.makes(&d);
    app.presses(&d, cr::KEY_SAVED, None);
    assert_eq!(app.making(), (create_screen::Step::Done, ""));
    assert_eq!(d.hello().role(), Role::Root);

    let mut app = open(&d, names::LV, Camera::Unspecified);
    assert_eq!(app.leaving().0.step(), leave_screen::Step::Leave);
    app.presses(&d, lv::LEAVE, None);
    assert_eq!((app.leaving().0.step(), app.leaving().1), (leave_screen::Step::Left, ""));
    assert!(!d.hello().in_group);
}

/// The group was made, and the engine stopped before it could say so.
#[test]
fn the_engine_starts_anew_after_the_group_is_made() {
    let mut d = Device::new("screen-made", "Mac");
    let mut app = open(&d, names::CR, Camera::Unspecified);
    app.makes(&d);
    app.loses = true;
    app.presses(&d, cr::KEY_SKIP, None);
    app.restarts(&mut d);
    assert_eq!(app.making(), (create_screen::Step::Done, ""));
    assert_eq!(d.hello().role(), Role::Root);
}

#[test]
fn a_main_device_with_others_closes_the_group_by_the_screen() {
    let (host, one) = (Device::host("screen-lv"), Device::new("screen-lv", "Pixel"));
    let mut alone = open(&host, names::LV, Camera::Unspecified);
    assert_eq!(alone.leaving().0.step(), leave_screen::Step::Leave);
    let (mut adds, _) = read(&host, &one);
    adds.presses(&host, ad::ADD, None);
    adds.comes_to(&host, Step::Done);
    // A device came since the question was asked.
    alone.presses(&host, lv::LEAVE, None);
    let (l, why) = alone.leaving();
    assert_eq!((l.step(), &l.others[..], why), (leave_screen::Step::Close, &["Pixel".to_owned()][..], ""));

    let mut app = open(&host, names::LV, Camera::Unspecified);
    assert_eq!(app.leaving(), (l, ""));
    host.person.says(Some(Unopened::Declined));
    app.presses(&host, lv::CLOSE, None);
    assert_eq!((app.leaving().0.step(), app.leaving().1), (leave_screen::Step::Close, "owner/declined"));
    host.person.says(Some(Unopened::Lost("another chip".into())));
    app.presses(&host, lv::CLOSE, None);
    assert_eq!((app.leaving().0.step(), app.leaving().1), (leave_screen::Step::Behind, ""));
    host.person.says(None);

    let mut app = open(&host, names::LV, Camera::Unspecified);
    app.presses(&host, lv::CLOSE, None);
    assert_eq!((app.leaving().0.step(), app.leaving().1), (leave_screen::Step::Closed, ""));
    let mut app = open(&host, names::LV, Camera::Unspecified);
    assert!(app.leaving().0.closed);
    app.presses(&host, lv::LEAVE, None);
    assert_eq!(app.leaving().0.step(), leave_screen::Step::Left);
    assert!(!host.hello().in_group);
}

#[test]
fn a_device_joins_by_its_code_on_the_screens() {
    let (host, new) = (Device::host("screen-ad"), Device::new("screen-ad", "Pixel"));
    // The person says no first.
    let (mut adds, mut joins) = read(&host, &new);
    joins.comes_to_wait(&new, What::MainAsks);
    adds.presses(&host, ad::REFUSE, None);
    adds.comes_to(&host, Step::Take);
    joins.comes_to(&new, Step::Over);
    assert_eq!(joins.at(), (Step::Over, "join/refused"));
    joins.presses(&new, jn::AGAIN, None);
    assert_eq!(joins.at(), (Step::Show, ""));

    adds.presses(&host, ad::CODE, code(&joins.code().qr));
    adds.comes_to(&host, Step::Asks);
    adds.presses(&host, ad::ADD, None);
    adds.comes_to(&host, Step::Done);
    joins.comes_to(&new, Step::Done);
    assert_eq!((adds.joining().name.as_str(), new.hello().role()), ("Pixel", Role::Member));
}

#[test]
fn a_new_device_reads_the_code_of_the_host_on_the_screens() {
    let (host, new) = (Device::host("screen-jn"), Device::new("screen-jn", "Pixel"));
    let mut adds = open(&host, names::AD, Camera::Unspecified);
    assert_eq!(adds.at(), (Step::Show, ""));
    let mut joins = open(&new, names::JN, Camera::First);
    let other = Device::new("screen-jn", "iPad");
    joins.presses(&new, jn::CODE, code(&other.shows().1.qr));
    assert_eq!(joins.at(), (Step::Take, "join/own_code"));
    joins.presses(&new, jn::CODE, code(&adds.code().qr));
    adds.comes_to(&host, Step::Asks);
    adds.presses(&host, ad::ADD, None);
    adds.comes_to(&host, Step::Done);
    joins.comes_to(&new, Step::Done);
    assert!(new.hello().in_group);
}

#[test]
fn digits_go_by_the_screens() {
    let (host, new) = (Device::host("screen-digits"), Device::new("screen-digits", "Pixel"));
    let mut joins = open(&new, names::JN, Camera::Unspecified);
    let digits = joins.code().digits.clone();
    let mut adds = open(&host, names::AD, Camera::Unspecified);
    adds.presses(&host, ad::CODE, code(&wrong(&digits)));
    adds.sees(&host, "the end of the wrong digits", |a| {
        host.hears_of(&new);
        a.waits().is_none()
    });
    assert_eq!(adds.problem(), "join/wrong_digits");
    joins.sees(&new, "word of the wrong digits", |a| a.problem() == "join/digits_wrong");
    assert!(joins.code().digits.is_empty());
    joins.presses(&new, jn::NEW_DIGITS, None);
    joins.sees(&new, "other digits", |a| a.waits().is_none() && !a.code().digits.is_empty());
    assert_ne!(joins.code().digits, digits);

    adds.presses(&host, ad::CODE, code(&script(&joins.code().digits, '\u{660}')));
    adds.sees(&host, "the question", |a| {
        host.hears_of(&new);
        a.joining().step() == Step::Asks
    });
    adds.presses(&host, ad::ADD, None);
    adds.comes_to(&host, Step::Done);
    joins.comes_to(&new, Step::Done);
}

/// The digits as a keyboard writes them whose zero is `zero`.
fn script(digits: &str, zero: char) -> String {
    digits.bytes().map(|d| char::from_u32(u32::from(zero) + u32::from(d - b'0')).unwrap()).collect()
}

fn wrong(digits: &str) -> String {
    format!("{}{}", if digits.starts_with('9') { '0' } else { '9' }, &digits[1..])
}

/// The engine goes on while its answer how the process stands is on the way, so
/// the app hears of the later state first.
#[test]
fn a_state_told_before_the_answer_is_not_lost() {
    let (host, new) = (Device::host("screen-early"), Device::new("screen-early", "Pixel"));
    let joins = open(&new, names::JN, Camera::Unspecified);
    let mut adds = open(&host, names::AD, Camera::Unspecified);
    adds.slow = true;
    adds.presses(&host, ad::CODE, code(&joins.code().digits));
    until("the question about the device", &[&host, &new], || {
        host.hears_of(&new);
        let events = host.events.lock().unwrap();
        events.iter().any(|e| matches!(e, E::Process(s) if matches!(s.state, Some(State::Confirm(_)))))
    });
    adds.hears(&host);
    assert_eq!(adds.waits(), Some(What::Looks), "the answer is on the way");
    adds.arrives(&host);
    assert_eq!(adds.at(), (Step::Asks, ""));
}

/// An admin types the digits; the person at the main device decides.
#[test]
fn an_admin_forwards_a_device_by_the_screens() {
    let ((host, admin), new) = (with_admin("screen-admin"), Device::new("screen-admin", "Pixel"));
    let mut joins = open(&new, names::JN, Camera::Unspecified);
    let mut adds = open(&admin, names::AD, Camera::Unspecified);
    assert_eq!(adds.at(), (Step::Take, ""));
    assert!(adds.joining().admin && adds.joining().main == "Mac");

    let sends = |adds: &mut App, digits: &str| {
        adds.presses(&admin, ad::CODE, code(digits));
        assert_eq!((adds.at(), adds.shown.as_ref().unwrap().now.as_str()), ((Step::Send, ""), ad::SEND));
        adds.presses(&admin, ad::SEND, None);
        assert_eq!(adds.joining().step(), Step::Waits);
    };
    let digits = joins.code().digits.clone();
    sends(&mut adds, &wrong(&digits));
    adds.comes_to_wait(&admin, What::MainLooks);
    adds.sees(&admin, "the end of the wrong digits", |a| {
        host.hears_of(&new);
        a.waits().is_none()
    });
    assert_eq!(adds.at(), (Step::Take, "join/wrong_digits"));
    joins.sees(&new, "word of the wrong digits", |a| a.problem() == "join/digits_wrong");

    // The person at the main device says no, and then yes.
    for yes in [false, true] {
        if yes {
            joins.presses(&new, jn::AGAIN, None);
        } else {
            joins.presses(&new, jn::NEW_DIGITS, None);
        }
        joins.sees(&new, "other digits", |a| a.waits().is_none() && !a.code().digits.is_empty());
        // The digits as a keyboard for Hindi writes them.
        sends(&mut adds, &script(&joins.code().digits, '\u{966}'));
        until("the request at the main device", &[&host, &admin, &new], || {
            host.hears_of(&new);
            !host.requests().is_empty()
        });
        adds.comes_to_wait(&admin, What::MainAsks);
        assert_eq!(adds.joining().name, "Pixel");
        joins.comes_to_wait(&new, What::MainAsks);

        let mut asks = open(&host, names::AD, Camera::Unspecified);
        assert_eq!(asks.at(), (Step::Asks, ""));
        let question = asks.joining().asks.as_ref().unwrap();
        assert_eq!((question.name.as_str(), question.accepted_by.as_ref().unwrap().name.as_str()), ("Pixel", "Admin"));
        if yes {
            asks.presses(&host, ad::ADD, None);
            asks.comes_to(&host, Step::Done);
            adds.comes_to(&admin, Step::Done);
            joins.comes_to(&new, Step::Done);
        } else {
            asks.presses(&host, ad::REFUSE, None);
            asks.comes_to(&host, Step::Closed);
            adds.comes_to(&admin, Step::Take);
            assert_eq!(adds.at(), (Step::Take, "join/main_refused"));
            joins.comes_to(&new, Step::Over);
            assert_eq!(joins.at(), (Step::Over, "join/refused"));
        }
    }
    assert_eq!(new.hello().role(), Role::Member);
}

/// The person leaves the question about the device of an admin: it waits on, and
/// the admin who opens the screen again sees how far it is.
#[test]
fn a_question_that_is_left_waits_by_the_screens() {
    let ((host, admin), new) = (with_admin("screen-left"), Device::new("screen-left", "Pixel"));
    let joins = open(&new, names::JN, Camera::Unspecified);
    let mut adds = open(&admin, names::AD, Camera::Unspecified);
    // By its digits: the main device never calls itself at the word of an admin,
    // and here every device has the same address.
    adds.presses(&admin, ad::CODE, code(&joins.code().digits));
    adds.presses(&admin, ad::SEND, None);
    until("the request at the main device", &[&host, &admin, &new], || {
        host.hears_of(&new);
        !host.requests().is_empty()
    });
    open(&host, names::AD, Camera::Unspecified).closes(&host);
    assert_eq!(host.requests().len(), 1);
    adds.closes(&admin);
    let mut adds = open(&admin, names::AD, Camera::Unspecified);
    adds.comes_to_wait(&admin, What::MainAsks);

    let mut asks = open(&host, names::AD, Camera::Unspecified);
    asks.presses(&host, ad::ADD, None);
    asks.comes_to(&host, Step::Done);
    adds.comes_to(&admin, Step::Done);
    assert!(new.hello().in_group);
}
