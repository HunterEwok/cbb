// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device joins the group of a host on the real bus
//! (docs/bus-joining.md).

mod home;

/// The host says that digits are wrong once it looked for their device so long.
const LOOKS: u64 = 5_500;

use cbb_core::bus::DeviceId;
use cbb_core::bus::error::Error;
use cbb_core::bus::group::{self, Came};
use cbb_core::bus::joining::{CODE_S, Link, Over, Step};
use cbb_core::bus::mark::{KeyPlace, Says};
use cbb_core::bus::node::joining::Shown;
use cbb_core::bus::node::{Role, Signer as _};
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bus::records::{MemoryRecords, RecordName, Records as _};
use cbb_core::bus::transport::{Door, Nowhere, To, Transport};
use cpb::codec::MessageKind;
use cpb::device::names::RecordKind;
use home::*;

/// How often the digits of one code may be wrong (format 8.6 of the bus).
const WRONG_DIGITS: usize = 20;

impl Home {
    /// The host of another group on the same network.
    fn neighbour(&mut self) -> usize {
        let (records, owner) = (MemoryRecords::default(), Box::new(OwnerKey::random().unwrap()));
        group::create(
            1,
            parts(&records, Box::new(Nowhere), &self.log, "neighbour"),
            owner,
            "Neighbour",
            laptop().says(),
        )
        .unwrap();
        let host = self.start(&records, "neighbour");
        self.devices.push(host);
        self.run();
        self.devices.len() - 1
    }
}

#[test]
fn a_device_joins_by_the_code_it_shows() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.run();
    assert_eq!(home.devices[new].member.standing().group, (0, 0), "it holds the state of no group");
    home.take(Came::Link(&shown.link));
    let (id, name) = home.asks();
    assert_eq!((id, name.as_str()), (home.devices[new].id(), "Phone"));
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
    assert_eq!(home.host().devices(), [], "it is nobody's before the owner said so");
    home.admit(id, "My phone");
    home.is_in(new);
    assert_eq!(home.host().devices()[0].peer.name, "My phone");
}

#[test]
fn a_device_joins_by_its_digits() {
    let mut home = Home::new();
    home.about = phone(KeyPlace::File);
    let (new, shown) = home.new_device("Phone", None);
    assert_eq!(shown.digits.len(), 8);
    home.take(Came::Digits(&format!(" {} {}", &shown.digits[..4], &shown.digits[4..])));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

#[test]
fn a_device_joins_by_the_code_of_the_host() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    let (new, shown) = home.new_device("Phone", Some(&line));
    assert_eq!((shown.link.len(), shown.digits.len()), (0, 0));
    home.run();
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// One that does not say what it is is let in as one that did not.
#[test]
fn what_a_new_device_does_not_say_is_unknown() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.net.hold();
    let now = home.now;
    home.host().take_code(now, CODE_S, Came::Link(&shown.link)).unwrap();
    let mut kept = 0;
    loop {
        home.run();
        let flying = home.net.take_held();
        if flying.is_empty() {
            break;
        }
        for m in flying {
            // One of a later version may say what this one does not know.
            match m.bytes.as_slice() {
                [0, 7, 2, 2] => kept += 1,
                _ => home.net.deliver(&m),
            }
        }
    }
    assert!(kept > 0, "{}", home.said());
    home.net.release(true);
    let steps = home.devices[HOST].steps();
    let [Step::Asks { device, says, .. }] = &steps[..] else { panic!("{steps:?}") };
    assert_eq!(*says, Says::default());
    home.admit(*device, "Phone");
    // Its `hello` says that its key is in the hardware, which is not taken.
    let id = home.devices[new].id();
    assert_eq!(home.devices[HOST].member.settings().mark(id), None, "{}", home.said());
    assert!(home.said().contains("says Says { key: Hardware, kind: Phone } of itself"), "{}", home.said());
}

/// Anybody at the door may send a word: it is that guest's own, and says
/// nothing of the device that asks.
#[test]
fn the_word_of_another_guest_is_not_that_of_the_new_device() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    home.run();
    let mut guest = home.net.join_new();
    guest.door(Door::To(vec![place]));
    let there = guest.guests()[0].address;
    // A small device whose key is in a file.
    guest.send(To::Reply(there), &[0, 7, 1, 4]).unwrap();
    home.run();
    let (new, _) = home.new_device("Phone", Some(&line));
    home.run();
    let (id, _) = home.asks();
    guest.send(To::Reply(there), &[0, 7, 1, 4]).unwrap();
    home.run();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// A device that is in the group hears what the next one is.
#[test]
fn everybody_hears_what_a_new_device_is() {
    let mut home = Home::new();
    let join = |home: &mut Home, name| {
        let (new, shown) = home.new_device(name, None);
        home.take(Came::Link(&shown.link));
        let (id, _) = home.asks();
        home.admit(id, name);
        home.is_in(new);
        (new, id)
    };
    let (first, _) = join(&mut home, "Phone");
    home.about = phone(KeyPlace::File);
    let (_, second) = join(&mut home, "Tablet");
    assert_eq!(home.devices[first].member.settings().says(second), home.about.says(), "{}", home.said());
}

/// Whom the group owner did not sign in leaves no mark, whatever failed.
#[test]
fn a_device_that_is_not_let_in_is_not_noted() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    let settings = |home: &mut Home| {
        let kept = home.devices[HOST].records.load().unwrap();
        let (_, kept) = kept.into_iter().find(|(name, _)| *name == RecordName::Settings).unwrap();
        assert_eq!(*kept, *home.host().settings().keep());
        home.host().settings().clone()
    };
    let before = settings(&mut home);
    let now = home.now;
    let other = Box::new(OwnerKey::random().unwrap());
    assert!(home.host().admit(now, other, id, "Phone").is_err());
    home.run();
    assert_eq!(settings(&mut home), before);
    // No disk for the mark: nobody signs.
    home.devices[HOST].full = true;
    let disk = home.devices[HOST].records.clone();
    disk.slip(0, 28);
    let owner = home.owner();
    let e = home.host().admit(now, owner, id, "Phone").unwrap_err();
    assert!(matches!(e, Error::Record { name: RecordName::NextSettings, .. }), "{e:?}");
    disk.slip(usize::MAX, 28);
    assert_eq!((settings(&mut home), home.host().devices().len()), (before, 0));
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The secret of the host's code is in the QR code alone: the rest goes over the
/// network without it.
#[test]
fn the_secret_of_the_host_stays_in_its_qr_code() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    let Link::Host { secret, .. } = Link::read(&line).unwrap() else { panic!("{line:?}") };
    home.new_device("Phone", Some(&line));
    home.net.hold();
    let mut longest = 0;
    loop {
        home.run();
        let flying = home.net.take_held();
        if flying.is_empty() {
            break;
        }
        for m in flying {
            assert!(!m.bytes.windows(secret.len()).any(|w| w == secret.as_slice()), "the secret is on the network");
            // The code without it has zeros in its place.
            if m.bytes.starts_with(&[0, 4]) {
                longest = m.bytes.len();
            }
            home.net.deliver(&m);
        }
    }
    assert!(longest > 2_000, "the rest of the code did not go over the network");
    home.asks();
}

/// Nobody but the host that knows the new device refuses it.
#[test]
fn only_the_host_refuses() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    let mut guest = home.net.join_new();
    guest.door(Door::To(vec![([127, 0, 0, 1], 1).into()]));
    let there = guest.guests()[0].address;
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    guest.send(To::Reply(there), &[0, 6]).unwrap();
    home.run();
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
    home.admit(id, "Phone");
    home.is_in(new);
}

/// Wrong digits are said on both ends, and nothing but the person's press
/// gives the device another try.
#[test]
fn wrong_digits_need_other_ones() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Digits(&wrong(&shown.digits)));
    // The new device knows it at once; the host looks for another one first.
    assert_eq!((home.devices[HOST].steps(), home.devices[new].steps()), (vec![], vec![Step::Wrong]));
    home.wait(LOOKS);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());

    // The right ones come too late, as a window takes one try.
    home.take(Came::Digits(&shown.digits));
    home.wait(LOOKS);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());
    home.wait(20_000);
    assert_eq!((home.devices[HOST].steps(), home.devices[new].steps()), (vec![], vec![]));

    let now = home.now;
    let digits = home.devices[new].member.show_digits(now).unwrap();
    assert_ne!(digits, shown.digits);
    home.take(Came::Digits(&digits));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// Somebody nearby adds a device of theirs by its digits, which are tried on
/// this one too. The person hears at once that the digits of this one are of no
/// more use, and new ones let it in.
#[test]
fn digits_that_a_neighbour_tried_are_said_to_be_wrong() {
    let mut home = Home::new();
    let near = home.neighbour();
    let (new, shown) = home.new_device("Phone", None);
    home.gets(near, Came::Digits(&wrong(&shown.digits)));
    home.run();
    assert_eq!(home.devices[new].steps(), [Step::Wrong]);
    home.wait(LOOKS);
    assert_eq!(home.devices[near].steps(), [Step::Wrong]);
    home.take(Came::Digits(&shown.digits));
    home.wait(LOOKS);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());

    let now = home.now;
    let digits = home.devices[new].member.show_digits(now).unwrap();
    home.take(Came::Digits(&digits));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// Digits that are said to be wrong are used up. The host goes nowhere with them
/// any more, so a device that comes later joins with its own at the host whose
/// person has them.
#[test]
fn used_up_digits_spoil_no_later_joining() {
    let mut home = Home::new();
    let near = home.neighbour();
    let (_, old) = home.new_device("Other", None);
    home.take(Came::Digits(&wrong(&old.digits)));
    home.wait(LOOKS);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());
    let (new, shown) = home.new_device("Phone", None);
    home.wait(LOOKS);
    assert_eq!((home.devices[HOST].steps(), home.devices[new].steps()), (vec![], vec![]), "{}", home.said());
    home.gets(near, Came::Digits(&shown.digits));
    home.wait(LOOKS);
    let (steps, id) = (home.devices[near].steps(), home.devices[new].id());
    assert!(matches!(&steps[..], [Step::Asks { device, .. }] if *device == id), "{steps:?}\n{}", home.said());
}

/// Two hosts have digits at once: the new device serves one of them, and the
/// other one hears that there is nothing for it.
#[test]
fn a_new_device_serves_one_host_with_digits() {
    let mut home = Home::new();
    let near = home.neighbour();
    let (new, shown) = home.new_device("Phone", None);
    home.gets(near, Came::Digits(&shown.digits));
    home.gets(HOST, Came::Digits(&shown.digits));
    home.wait(LOOKS);
    let steps = [near, HOST].map(|h| home.devices[h].steps());
    let asked = |s: &[Step]| matches!(s, [Step::Asks { device, .. }] if *device == home.devices[new].id());
    assert_eq!(steps.iter().filter(|s| asked(s)).count(), 1, "{steps:?}\n{}", home.said());
    assert_eq!(steps.iter().filter(|s| s[..] == [Step::Wrong]).count(), 1, "{steps:?}\n{}", home.said());
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
}

/// The neighbour is gone in the middle of its try, wherever that was: the host
/// behind it gets its turn, or hears what became of the digits. It is not left
/// without a word.
#[test]
fn a_host_that_waits_for_its_turn_hears_what_became_of_it() {
    let mut asked = 0;
    for messages in 0..14 {
        let mut home = Home::new();
        let near = home.neighbour();
        let (new, shown) = home.new_device("Phone", None);
        home.run();
        home.net.hold();
        home.gets(near, Came::Digits(&wrong(&shown.digits)));
        let mut left = messages;
        while left > 0 {
            home.drive();
            let held = home.net.take_held();
            if held.is_empty() {
                break;
            }
            for m in held.iter().take(left) {
                home.net.deliver(m);
            }
            left = left.saturating_sub(held.len());
        }
        let gone = home.devices[near].id();
        home.net.set(gone, false);
        home.windows = Some(Vec::new());
        home.take(Came::Digits(&shown.digits));
        home.wait(u64::from(CODE_S) * 1_000);
        let steps = home.devices[HOST].steps();
        assert!(!steps.is_empty(), "after {messages} messages: {}", home.said());
        asked += usize::from(matches!(&steps[..], [Step::Asks { .. }, ..]));
        assert!(!home.devices[new].steps().is_empty());
    }
    assert!(asked > 0, "the host never got its turn");
}

/// The QR code is good after wrong digits, and after their time.
#[test]
fn the_code_outlives_the_digits() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Digits(&wrong(&shown.digits)));
    home.wait(u64::from(CODE_S) * 1_000);
    assert_eq!(home.devices[new].steps(), [Step::Wrong, Step::Digits(Over::Late)]);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong, Step::Over(Over::Late)]);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The host asks about a new device by a name that a list can show, whatever
/// the device calls itself.
#[test]
fn the_host_cleans_the_name_of_a_new_device() {
    for (says, asked) in [("Pho\u{202e}ne\u{200b}\n of\u{7} Ann\u{2066} ", "Phone of Ann"), ("\u{202e}\u{200b}", "?")] {
        let mut home = Home::new();
        let (new, shown) = home.new_device(says, None);
        home.take(Came::Link(&shown.link));
        let (id, name) = home.asks();
        assert_eq!((id, name.as_str()), (home.devices[new].id(), asked), "{}", home.said());
    }
}

/// Of two devices that join at once the host finds the one whose digits were
/// typed, and says nothing of the other one: the person would type others.
#[test]
fn the_digits_find_their_device() {
    let mut home = Home::new();
    let (other, _) = home.new_device("Other", None);
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Digits(&shown.digits));
    let steps = home.devices[HOST].steps();
    let id = home.devices[new].id();
    assert_eq!(
        steps,
        [Step::Asks { device: id, name: "Phone".into(), says: home.about.says(), by: None }],
        "{}",
        home.said()
    );
    assert_eq!(home.devices[other].steps(), [Step::Wrong]);
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The host finds the device of the digits only after it went to another one: the
/// network tells it of a new device some moments late. It says nothing of wrong
/// digits meanwhile.
#[test]
fn the_digits_wait_for_their_device() {
    let mut home = Home::new();
    let (other, _) = home.new_device("Other", None);
    let (new, shown) = home.new_device("Phone", None);
    home.part(new, true);
    home.take(Came::Digits(&shown.digits));
    home.wait(3_000);
    assert_eq!((home.devices[other].steps(), home.devices[HOST].steps()), (vec![Step::Wrong], vec![]));
    home.part(new, false);
    home.wait(1_000);
    let (id, _) = home.asks();
    assert_eq!(id, home.devices[new].id());
    home.admit(id, "Phone");
    home.is_in(new);
}

/// Digits that fit none of two devices are wrong, once.
#[test]
fn digits_that_fit_no_device_are_wrong() {
    let mut home = Home::new();
    let (_, one) = home.new_device("One", None);
    home.new_device("Two", None);
    home.take(Came::Digits(&wrong(&one.digits)));
    home.wait(20_000);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());
}

/// The host goes on to the next new device only as long as the bus has tries
/// left for the digits. Then they are over, and a device it did not get to
/// keeps its own.
#[test]
fn digits_are_over_after_too_many_devices() {
    let most = WRONG_DIGITS;
    let mut home = Home::new();
    let shown: Vec<Shown> = (0..most + 3).map(|_| home.new_device("Phone", None).1).collect();
    let mine = wrong(&shown[0].digits);
    assert!(shown.iter().all(|s| *s.digits != mine));
    home.take(Came::Digits(&mine));
    home.wait(20_000);
    assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Tried)], "{}", home.said());
    let heard: Vec<usize> = (1..=most + 3).filter(|d| home.devices[*d].steps() == [Step::Wrong]).collect();
    assert_eq!(heard.len(), most);
    let left = (1..=most + 3).find(|d| !heard.contains(d)).unwrap();
    // Those that heard it say so at the first word: their digits are used up.
    home.take(Came::Digits(&shown[left - 1].digits));
    home.wait(30_000);
    let (id, _) = home.asks();
    assert_eq!(id, home.devices[left].id());
    home.admit(id, "Phone");
    home.is_in(left);
}

/// Two hosts of two groups let a new device in each at the same time. One of
/// them may use up the digits that the other one was given, but not both: the
/// first to begin gets to its own device. The others say that the digits were
/// wrong, on the new device and on the host, and join with new ones. Whoever is
/// in, is in the group whose host had its digits.
#[test]
fn two_hosts_find_their_devices() {
    for (crossed, second_first) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut home = Home::new();
        let hosts = [HOST, home.neighbour()];
        let mut news = [home.new_device("One", None), home.new_device("Two", None)];
        if crossed {
            news.reverse();
        }
        home.run();
        let order = if second_first { [1, 0] } else { [0, 1] };
        for i in order {
            home.gets(hosts[i], Came::Digits(&news[i].1.digits));
        }
        home.wait(10_000);
        let mut joined = 0;
        for i in [0, 1] {
            let (host, new) = (home.devices[hosts[i]].steps(), home.devices[news[i].0].steps());
            let id = home.devices[news[i].0].id();
            let said = format!("crossed {crossed}, second first {second_first}: {host:?} {new:?}\n{}", home.said());
            match &host[..] {
                [Step::Asks { device, .. }] => {
                    assert_eq!((*device, &new[..]), (id, &[Step::Waits][..]), "{said}");
                    joined += 1;
                }
                [Step::Wrong] => assert_eq!(new, [Step::Wrong], "{said}"),
                _ => panic!("{said}"),
            }
            if new == [Step::Wrong] {
                let now = home.now;
                let digits = home.devices[news[i].0].member.show_digits(now).unwrap();
                home.gets(hosts[i], Came::Digits(&digits));
                home.wait(10_000);
                let steps = home.devices[hosts[i]].steps();
                assert!(matches!(&steps[..], [Step::Asks { device, .. }] if *device == id), "{steps:?} {said}");
            }
        }
        assert!(joined > 0, "crossed {crossed}, second first {second_first}: {}", home.said());
    }
}

/// Where another host used up the digits, that one is on its way to the next
/// device: this one gives it a start.
#[test]
fn a_host_gives_the_one_before_it_a_start() {
    let mut home = Home::new();
    let (_, first) = home.new_device("One", None);
    let (new, _) = home.new_device("Two", None);
    home.take(Came::Digits(&wrong(&first.digits)));
    home.wait(LOOKS);
    assert_eq!((home.devices[HOST].steps(), home.devices[new].steps()), (vec![Step::Wrong], vec![Step::Wrong]));
    let now = home.now;
    let digits = home.devices[new].member.show_digits(now).unwrap();
    home.take(Came::Digits(&digits));
    home.wait(900);
    assert_eq!(home.devices[HOST].steps(), [], "{}", home.said());
    home.wait(200);
    let (id, _) = home.asks();
    assert_eq!(id, home.devices[new].id());
}

/// Two new devices show digits to one host. The one whose digits were not
/// typed says so itself, at once and once; it shows others only when its
/// person asks for them, and joins with those.
#[test]
fn a_device_whose_try_was_lost_says_so() {
    let mut home = Home::new();
    home.count_windows();
    let (other, old) = home.new_device("Other", None);
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Digits(&shown.digits));
    let (id, _) = home.asks();
    assert_eq!((id, home.devices[other].steps()), (home.devices[new].id(), vec![Step::Wrong]));
    home.admit(id, "Phone");
    home.is_in(new);
    let windows = |home: &Home| home.windows.as_ref().map(Vec::len);
    let before = windows(&home);
    home.wait(30_000);
    home.take(Came::Digits(&old.digits));
    home.wait(10_000);
    assert_eq!(home.devices[HOST].steps(), [Step::Wrong], "{}", home.said());
    assert_eq!((home.devices[other].steps(), windows(&home)), (vec![], before));
    let now = home.now;
    let digits = home.devices[other].member.show_digits(now).unwrap();
    assert_ne!(*digits, *old.digits);
    home.take(Came::Digits(&digits));
    let (id, _) = home.asks();
    assert_eq!(id, home.devices[other].id(), "{}", home.said());
    home.admit(id, "Other");
    home.is_in(other);
}

#[test]
fn a_refused_device_hears_it() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    home.asks();
    let now = home.now;
    home.host().stop_joining(now).unwrap();
    home.run();
    assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Refused]);
    // And the next one joins.
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The person said no, and the disk kept the record of the request: the host
/// says no by itself after a start, and asks nobody a second time.
#[test]
fn a_refused_device_is_not_asked_about_again_after_a_start() {
    let begun = |home: &Home| {
        let kept = home.devices[HOST].records.clone().load().unwrap();
        let asks = RecordKind::AdmissionRequest.value();
        kept.iter().filter(|(n, _)| matches!(n, RecordName::Bus { kind, .. } if *kind == asks)).count()
    };
    let mut home = Home::new();
    for _ in 0..2 {
        let (new, shown) = home.new_device("Phone", None);
        home.take(Came::Link(&shown.link));
        home.asks();
        let records = home.devices[HOST].records.clone();
        let now = home.now;
        records.fail(Some(28));
        home.devices[HOST].full = true;
        let _ = home.host().stop_joining(now);
        home.run();
        assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Refused], "{}", home.said());
        assert_eq!(begun(&home), 1, "the disk did not delete it");
        records.fail(None);
        home.devices[HOST] = home.start(&records, "host");
        home.wait(5_000);
        assert_eq!(home.devices[HOST].steps(), [], "{}", home.said());
        assert_eq!((begun(&home), home.host().devices().len()), (0, 0), "{}", home.said());
    }
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The connection breaks while the person decides, and the decision comes
/// while there is none.
#[test]
fn a_device_comes_back_to_the_door() {
    for (late, own) in [(false, true), (true, true), (false, false), (true, false)] {
        let mut home = Home::new();
        let now = home.now;
        let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
        let new = if own {
            let (new, shown) = home.new_device("Phone", None);
            home.take(Came::Link(&shown.link));
            new
        } else {
            let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
            home.new_device("Phone", Some(&line)).0
        };
        home.run();
        let (id, _) = home.asks();
        let host = home.devices[HOST].id();
        home.net.part(host, id, true);
        home.wait(5_000);
        if late {
            home.admit(id, "Phone");
            home.wait(5_000);
        }
        home.net.part(host, id, false);
        home.wait(10_000);
        if !late {
            home.admit(id, "Phone");
        }
        home.is_in(new);
    }
}

/// The same after any message once the person decided: what was on its way is
/// lost, and the device is in as soon as it is back.
#[test]
fn a_joining_goes_on_after_a_break_at_any_time() {
    for messages in 0..40 {
        let mut home = Home::new();
        let (new, shown) = home.new_device("Phone", None);
        home.take(Came::Link(&shown.link));
        let (id, _) = home.asks();
        home.net.hold();
        home.admit(id, "Phone");
        let mut left = messages;
        while left > 0 {
            home.drive();
            let held = home.net.take_held();
            if held.is_empty() {
                break;
            }
            held.iter().take(left).for_each(|m| home.net.deliver(m));
            left = left.saturating_sub(held.len());
        }
        home.part(new, true);
        home.net.take_held();
        home.net.release(false);
        home.wait(1_000);
        home.part(new, false);
        home.wait(20_000);
        home.is_in(new);
    }
}

/// A host that is gone for good is not waited for.
#[test]
fn a_new_device_gives_up_a_host_that_is_gone() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    let host = home.devices[HOST].id();
    home.net.part(host, id, true);
    home.wait(130_000);
    assert_eq!(home.devices[new].steps(), [Step::Waits, Step::Over(Over::Lost)]);
    // The host learns it when it admits the device and that does not come.
    home.admit(id, "Phone");
    home.wait(130_000);
    assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Lost)]);
}

/// The host that starts again has no request left: nobody is asked about it,
/// and it takes no place from the next ones.
#[test]
fn a_restart_of_the_host_drops_the_request() {
    let mut home = Home::new();
    for _ in 0..3 {
        let (_, shown) = home.new_device("Phone", None);
        home.take(Came::Link(&shown.link));
        let (id, _) = home.asks();
        let records = home.devices[HOST].records.clone();
        home.devices[HOST] = home.start(&records, "host");
        home.run();
        let (now, owner) = (home.now, OwnerKey::of(home.owner.private(), home.owner.public_key()).unwrap());
        let e = home.host().admit(now, Box::new(owner), id, "Phone").unwrap_err();
        assert_eq!(e.code(), "join/gone");
    }
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// A device asks while the disk of the host is full: the person hears that it was
/// not saved, and nobody is in the group who is not. Once the disk takes it, the
/// request of before does not stand in the way of the next one.
#[test]
fn a_request_that_is_not_saved_is_asked_again() {
    for by_host in [false, true] {
        let mut home = Home::new();
        let now = home.now;
        let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
        let full = home.devices[HOST].records.clone();
        let line = by_host.then(|| home.host().make_code(now, CODE_S, vec![place]).unwrap());
        let (_, shown) = home.new_device("Phone", line.as_ref().map(|l| l.as_str()));
        full.fail(Some(28));
        if !by_host {
            home.host().take_code(now, CODE_S, Came::Link(&shown.link)).unwrap();
        }
        home.devices[HOST].full = true;
        home.run();
        assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Unsaved)], "{by_host} {}", home.said());
        assert!(home.host().devices().is_empty());

        // The disk is still full: the host keeps its session, and says why there
        // is no code.
        let e = home.host().make_code(now, CODE_S, Vec::new()).unwrap_err();
        assert!(e.details().contains("28"), "{}", e.details());

        full.fail(None);
        home.devices[HOST].full = false;
        let (new, shown) = home.new_device("Tablet", None);
        home.take(Came::Link(&shown.link));
        let (id, name) = home.asks();
        assert_eq!(name, "Tablet");
        home.admit(id, "Tablet");
        home.is_in(new);
        assert_eq!(home.host().devices().len(), 1);
    }
}

/// The group is closed on the network, by the signature of its owner, while the host
/// shows a code, looks for the digits of a new device, or asks its person about one.
/// The joining ends because of the closure and nothing else, and the new device hears
/// that it is not let in.
#[test]
fn a_joining_ends_with_its_group() {
    for way in ["code", "digits", "asked"] {
        let (records, owner) = (MemoryRecords::default(), OwnerKey::random().unwrap());
        let signs = Box::new(OwnerKey::of(owner.private(), owner.public_key()).unwrap());
        let new = parts(&records, Box::new(Nowhere), &Lines::default(), "host");
        let made = group::create(1, new, signs, "Mac", laptop().says()).unwrap();
        let mut home = Home::of(&records, owner);
        let (now, host) = (home.now, home.devices[HOST].id());
        let mut new = None;
        match way {
            "code" => drop(home.host().make_code(now, CODE_S, Vec::new()).unwrap()),
            "digits" => {
                // No device here shows them.
                let (at, shown) = home.new_device("Phone", None);
                home.part(at, true);
                home.take(Came::Digits(&shown.digits));
            }
            _ => {
                let (at, shown) = home.new_device("Phone", None);
                home.take(Came::Link(&shown.link));
                home.asks();
                assert_eq!(home.devices[at].steps(), [Step::Waits]);
                new = Some(at);
            }
        }
        let mut somebody = home.net.join(DeviceId([9; 32]));
        home.net.set(DeviceId([9; 32]), true);
        somebody.send(To::Device(host, None), &made.closure).unwrap();
        home.run();
        assert_eq!(home.host().standing().role, Role::HostAfterClosure);
        assert_eq!(home.devices[HOST].steps(), [Step::Over(Over::Ended)], "{way}: {}", home.said());
        assert_eq!(home.net.door(host), Some(Door::Closed), "{way}");
        if let Some(at) = new {
            assert_eq!(home.devices[at].steps(), [Step::Refused], "{}", home.said());
        }
        // The time of the code passes, and nothing more is said.
        home.wait(2 * u64::from(CODE_S) * 1_000);
        assert_eq!(home.devices[HOST].steps(), [], "{way}");
    }
}

/// The host could not write a record of the device it let in before, each in
/// turn, and cannot yet when the person lets the next one in: it says so, and
/// lets that one in when it is asked again.
#[test]
fn a_device_after_one_that_was_not_all_written_is_let_in_or_not() {
    let mut refused = 0;
    for after in 0.. {
        let mut home = Home::new();
        let disk = home.devices[HOST].records.clone();
        let (_, shown) = home.new_device("Phone", None);
        home.take(Came::Link(&shown.link));
        let (phone, _) = home.asks();
        home.devices[HOST].full = true;
        disk.slip(after, 28);
        let (now, owner) = (home.now, home.owner());
        let _ = home.host().admit(now, owner, phone, "Phone");
        if disk.slips() {
            break;
        }
        home.run();
        home.devices[HOST].steps();

        let (new, shown) = home.new_device("Tablet", None);
        home.take(Came::Link(&shown.link));
        let (tablet, _) = home.asks();
        disk.slip(0, 28);
        let owner = home.owner();
        let answer = home.host().admit(now, owner, tablet, "Tablet");
        let there = home.host().devices().iter().any(|d| d.peer.id == tablet);
        assert_eq!(there, answer.is_ok(), "{after}: {answer:?}: {}", home.said());
        disk.slip(usize::MAX, 28);
        if let Err(e) = answer {
            refused += 1;
            assert_eq!(e.code(), "records/full", "{after}: {}", home.said());
            home.admit(tablet, "Tablet");
        }
        // What was not written goes on by itself.
        home.wait(60_000);
        home.is_in(new);
    }
    // The change before waits for its last records, or for them to be deleted.
    assert!(refused > 1, "{refused}");
}

/// The person closes the screen after the time of the code passed, and before
/// the host noticed.
#[test]
fn a_code_that_is_over_closes() {
    let mut home = Home::new();
    let now = home.now;
    home.host().make_code(now, 1, Vec::new()).unwrap();
    home.now += 1_000;
    let now = home.now;
    home.host().stop_joining(now).unwrap();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The line of a host's code that is of no use: another device joined with it,
/// its screen is closed, or the host is gone. The new device cannot tell these
/// apart, and looks for no longer than such a code lives.
#[test]
fn a_new_device_stops_looking_for_the_host() {
    for used in [Some(true), Some(false), None] {
        let mut home = Home::new();
        let now = home.now;
        let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
        let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
        match used {
            Some(true) => {
                let (first, _) = home.new_device("Phone", Some(&line));
                home.run();
                let (id, _) = home.asks();
                home.admit(id, "Phone");
                home.is_in(first);
                // The host shows another code: its door is open.
                home.host().make_code(now, CODE_S, vec![place]).unwrap();
            }
            Some(false) => home.host().stop_joining(now).unwrap(),
            None => {}
        }
        let (new, _) = home.new_device("Tablet", Some(&line));
        if used.is_none() {
            home.part(new, true);
        }
        let began = home.now;
        home.wait(u64::from(CODE_S) * 1000 - 1);
        assert_eq!(home.devices[new].steps(), [], "used: {used:?}");
        let now = home.now;
        assert_eq!(home.devices[new].drive(now), Some(now + 1), "it wakes for that");
        home.wait(1);
        assert_eq!(home.devices[new].steps(), [Step::Over(Over::Late)], "used: {used:?}");
        assert_eq!(home.now, began + u64::from(CODE_S) * 1000);
    }
}

/// The person at the host takes their time: the new device that it knows waits
/// for longer than a code lives.
#[test]
fn a_new_device_waits_for_the_person() {
    let mut home = Home::new();
    let now = home.now;
    let place = std::net::SocketAddr::from(([127, 0, 0, 1], 0));
    let line = home.host().make_code(now, CODE_S, vec![place]).unwrap();
    let (new, _) = home.new_device("Phone", Some(&line));
    home.run();
    let (id, _) = home.asks();
    home.wait(u64::from(CODE_S) * 2_000);
    assert_eq!(home.devices[new].steps(), [Step::Waits]);
    home.admit(id, "Phone");
    home.is_in(new);
}

/// The device goes before the person says yes: the host has it by the name of
/// its question, also after a start.
#[test]
fn a_device_that_never_came_back_has_its_name() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, name) = home.asks();
    home.part(new, true);
    home.admit(id, &name);
    let names = |home: &Home| -> Vec<(DeviceId, String)> {
        home.devices[HOST].member.devices().into_iter().map(|d| (d.peer.id, d.peer.name)).collect()
    };
    assert_eq!(names(&home), [(id, "Phone".to_owned())]);
    home.wait(130_000);
    assert_eq!(names(&home), [(id, "Phone".to_owned())]);
    let records = home.devices[HOST].records.clone();
    home.devices[HOST] = home.start(&records, "host");
    home.run();
    assert_eq!(names(&home), [(id, "Phone".to_owned())]);
}

/// Something that happens to the device at this place.
type Happens = fn(&mut Home, usize);

/// Whatever happens to a new device, only a person's press opens a window for
/// its digits: the bus counts the tries of one window, and that count is worth
/// nothing if a window opens by itself. The host that comes again would hear of
/// another window, whatever digits its person typed.
#[test]
fn only_a_person_opens_the_window() {
    let events: [(&str, Happens); 4] = [
        ("the digits were wrong", |_, _| {}),
        ("the time of the digits passed", |home, _| home.wait(u64::from(CODE_S) * 1_000)),
        ("the connection broke", |home, new| {
            for parted in [true, false] {
                home.part(new, parted);
                home.wait(5_000);
            }
        }),
        ("the device started again", |home, new| {
            let records = home.devices[new].records.clone();
            home.devices[new] = home.start(&records, "Phone");
            home.run();
        }),
    ];
    for (what, happens) in events {
        let mut home = Home::new();
        home.count_windows();
        let (new, shown) = home.new_device("Phone", None);
        home.take(Came::Digits(&wrong(&shown.digits)));
        assert_eq!(home.devices[new].steps(), [Step::Wrong], "{what}");
        happens(&mut home, new);
        for _ in 0..3 {
            home.devices[HOST].steps();
            home.take(Came::Digits(&shown.digits));
            home.wait(60_000);
            let steps = home.devices[HOST].steps();
            assert!(!steps.iter().any(|s| matches!(s, Step::Asks { .. })), "{what}: {steps:?}\n{}", home.said());
        }
        assert_eq!(home.windows.as_ref().unwrap().len(), 1, "{what}: a window opened by itself\n{}", home.said());

        // The press opens one more, and the host hears of it. A device that
        // started again joins no longer.
        let now = home.now;
        if home.devices[new].member.show_digits(now).is_ok() {
            home.take(Came::Digits(&shown.digits));
            assert_eq!(home.windows.as_ref().unwrap().len(), 2, "{what}\n{}", home.said());
        } else {
            assert_eq!(what, "the device started again");
        }
    }
}

/// The door says how much a guest may send, and the bus decides about each
/// message, whatever its kind: it says why it discards one or answers it, and a
/// new device joins all the same.
#[test]
fn the_bus_decides_about_every_message_of_a_guest() {
    // What a device of another group says to everybody at its start.
    let mut other = Home::new();
    let mut ear = other.net.join(DeviceId([9; 32]));
    let records = other.devices[HOST].records.clone();
    other.devices[HOST] = other.start(&records, "other");
    other.run();
    let announced: Vec<Vec<u8>> = std::iter::from_fn(|| ear.receive()).map(|(_, m)| m).collect();
    assert!(!announced.is_empty());
    let nonsense = (0..=255).flat_map(|k: u8| [0, 40, 5_000].map(|rest| [&[1, 0, k], &vec![k; rest][..]].concat()));
    let said: Vec<Vec<u8>> = nonsense.chain(announced).collect();
    for at_host in [true, false] {
        let mut home = Home::new();
        let now = home.now;
        let (to, name) = if at_host { (0, "host: bus: ") } else { (1, "Phone: bus: ") };
        let place = |p| std::net::SocketAddr::from(([127, 0, 0, 1], p));
        let line = home.host().make_code(now, CODE_S, vec![place(0)]).unwrap();
        home.run();
        let new = (!at_host).then(|| home.new_device("Phone", None));
        let mut guest = home.net.join_new();
        guest.door(Door::To(vec![place(to)]));
        let there = guest.guests()[0].address;
        home.run();
        let lines = |home: &Home| home.log.lock().unwrap().iter().filter(|l| l.starts_with(name)).count();
        for m in &said {
            let before = lines(&home);
            guest.send(To::Reply(there), m).unwrap();
            home.run();
            let answered = std::iter::from_fn(|| guest.receive()).any(|(_, m)| !m.starts_with(&[0]));
            assert!(answered || lines(&home) > before, "the bus was not asked about {:?}\n{}", &m[..3], home.said());
        }
        let new = match new {
            Some((new, shown)) => {
                home.take(Came::Link(&shown.link));
                new
            }
            None => home.new_device("Phone", Some(&line)).0,
        };
        home.run();
        let (id, _) = home.asks();
        home.admit(id, "Phone");
        home.is_in(new);
    }
}

/// A device of the group that comes by the door is a stranger there, and the
/// bus knows it by what it says.
#[test]
fn the_bus_knows_a_device_of_the_group_at_the_door() {
    let mut home = Home::new();
    let (new, shown) = home.new_device("Phone", None);
    home.take(Came::Link(&shown.link));
    let (id, _) = home.asks();
    home.admit(id, "Phone");
    home.is_in(new);
    // It starts anew, and what it says comes to the host by the door alone.
    home.part(new, true);
    let mut ear = home.net.join(DeviceId([9; 32]));
    let records = home.devices[new].records.clone();
    home.devices[new] = home.start(&records, "Phone");
    home.run();
    let announced: Vec<Vec<u8>> = std::iter::from_fn(|| ear.receive()).map(|(_, m)| m).collect();
    assert!(!announced.is_empty());
    let (now, place) = (home.now, std::net::SocketAddr::from(([127, 0, 0, 1], 0)));
    home.host().make_code(now, CODE_S, vec![place]).unwrap();
    let mut guest = home.net.join_new();
    guest.door(Door::To(vec![place]));
    let there = guest.guests()[0].address;
    for m in &announced {
        guest.send(To::Reply(there), m).unwrap();
        home.run();
    }
    let answered = std::iter::from_fn(|| guest.receive())
        .any(|(_, m)| m.get(2) == Some(&MessageKind::AddressedSessionAnnouncement.value()));
    assert!(answered, "the host did not answer its device: {}", home.said());
}

/// The connection breaks at one message, each in turn, with every way to meet:
/// the two meet again, and the device is in.
#[test]
fn whatever_message_is_lost() {
    for way in ["link", "digits", "host"] {
        for lost in 0.. {
            let mut home = Home::new();
            home.net.hold();
            let now = home.now;
            let new = if way == "host" {
                let line = home.host().make_code(now, CODE_S, vec![([127, 0, 0, 1], 0).into()]).unwrap();
                home.new_device("Phone", Some(&line)).0
            } else {
                let (new, shown) = home.new_device("Phone", None);
                let came = if way == "link" { Came::Link(&shown.link) } else { Came::Digits(&shown.digits) };
                home.host().take_code(now, CODE_S, came).unwrap();
                new
            };
            let (mut seen, mut asked, mut back) = (0, false, None);
            for _ in 0..600 {
                home.drive();
                let sent = home.net.take_held();
                for m in &sent {
                    if seen == lost {
                        home.part(new, true);
                        back = Some(home.now + 700);
                    }
                    home.net.deliver(m);
                    seen += 1;
                }
                if back.take_if(|at| *at <= home.now).is_some() {
                    home.part(new, false);
                }
                if !asked && matches!(home.devices[HOST].steps.last(), Some(Step::Asks { .. })) {
                    asked = true;
                    let (id, _) = home.asks();
                    let owner = OwnerKey::of(home.owner.private(), home.owner.public_key()).unwrap();
                    let now = home.now;
                    home.host().admit(now, Box::new(owner), id, "Phone").unwrap();
                }
                if sent.is_empty() {
                    home.now += 500;
                }
            }
            home.net.release(false);
            home.run();
            println!("{way} {lost} of {seen}");
            home.is_in(new);
            if seen <= lost {
                assert!(lost > 5, "{way}: {lost}");
                break;
            }
        }
    }
}

/// The devices of the group so far are away while another one comes: it is in at
/// once, and has the copy of the group like the host. The others follow when they
/// are back.
#[test]
fn a_new_device_waits_for_no_other_one() {
    let mut home = Home::new();
    let add = |home: &mut Home, name| {
        let (new, shown) = home.new_device(name, None);
        home.run();
        home.take(Came::Link(&shown.link));
        let (id, _) = home.asks();
        home.admit(id, name);
        home.is_in(new);
        new
    };
    let first = add(&mut home, "first");
    home.wait(60_000);
    home.part(first, true);
    home.wait(60_000);
    let second = add(&mut home, "second");
    home.wait(10_000);
    let copy = |home: &Home, d: usize| home.devices[d].member.group_copy().map(|c| (c.edition, c.settings.number));
    let now = copy(&home, HOST);
    assert!(now.is_some() && copy(&home, first) != now, "{}", home.said());
    assert_eq!(copy(&home, second), now, "{}", home.said());
    assert_eq!(home.host().devices().len(), 2);
    home.part(first, false);
    home.wait(60_000);
    for d in [HOST, first, second] {
        assert_eq!(copy(&home, d), now, "{d}: {}", home.said());
    }
}
