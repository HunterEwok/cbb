// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A device takes the group over with the recovery key, as its app sees it
//! (docs/bus-owner.md, "Moving the group").

#[allow(dead_code, reason = "the tests of a joining use the rest of it")]
mod devices;
#[path = "moving/in_chip.rs"]
mod in_chip;
#[path = "moving/many.rs"]
mod many;
#[path = "moving/screens.rs"]
mod screens;

use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::process_answer::{self as answer, Answer as A, Card, LeaveOut, Sheet};
use cbb_api::v1::process_open::{ChangeRoot, Kind};
use cbb_api::v1::process_state::{Preview, ShowRecovery, State};
use cbb_api::v1::{self as api, event::Event as E, request::Op, response::Result as R};
use cbb_core::bus::clip::Times;
use cbb_core::bus::group_copy::{Answered, Held, Opens};
use cbb_core::bus::local::Local;
use cbb_core::bus::recognition::Place;
use cbb_core::bus::records::{RecordName, Records as _, Stored};
use cbb_core::sheet;
use cbb_engine::cpb::disk::{Disk, FOLDER, Unopened};
use cbb_engine::cpb::lan::copies;
use cbb_engine::cpb::moving::Found;
use cbb_engine::whole::faults::{self, How};
use cbb_engine::{Engine, error};
use devices::{Device, ERASED, File, SERIAL, exchange, is_end, let_in, scanned, until};

const CHANGE: Kind = Kind::ChangeRoot(ChangeRoot { keys_in_file: true, owner_key_sealed: false });

fn typed(key: &str) -> A {
    A::Sheet(Sheet { sheet: Some(answer::sheet::Sheet::Text(key.into())) })
}

fn card(pin: &str) -> A {
    A::Card(Card { pin: pin.into(), ..Default::default() })
}

/// The records of a device as they are on its disk now. It goes on.
fn records(d: &Device) -> Vec<Stored> {
    let aside = d.dir.join("aside");
    for _ in 0..100 {
        let _ = std::fs::remove_dir_all(&aside);
        std::fs::create_dir_all(aside.join(FOLDER)).unwrap();
        let files = std::fs::read_dir(d.dir.join(FOLDER)).unwrap().flatten();
        // A file that goes meanwhile has the whole thing begin again.
        let copied = files.filter(|f| f.path().is_file()).all(|f| {
            let to = aside.join(FOLDER).join(f.file_name());
            f.file_name() == "lock" || std::fs::copy(f.path(), to).is_ok()
        });
        if let (true, Ok(Some(mut disk))) = (copied, Disk::open(&aside, &File)) {
            return disk.load().unwrap();
        }
    }
    panic!("the records of {} do not stay still", d.name);
}

/// What a device that keeps the copy of the group of this host, made at `ms`,
/// has for the recovery key with the `seed`.
fn kept(host: &[Stored], ms: u64, from: &str, seed: &[u8; 32]) -> Option<Found> {
    let (_, record) = host.iter().find(|(n, _)| *n == RecordName::KeptCopy).unwrap();
    let own = Held::read(record).unwrap();
    // Some tests damage it there.
    let (_, group) = host.iter().find(|(n, _)| *n == RecordName::GroupCopy).unwrap();
    let held = Held::new(own.edition, ms, &own.settings, &own.recoveries, group).unwrap();
    let (state, name) = ((held.edition.epoch, held.edition.state), Opens::of(seed).name());
    let used = held.is_used(&name);
    let local = host.iter().find(|(n, _)| *n == RecordName::Local).map(|(_, b)| b.as_slice());
    let local = Local::restore(local, None).unwrap().present();
    held.knows(&name).then(|| Found { own: false, from: from.into(), state, local, copy: (!used).then_some(held) })
}

/// The device finds these copies: the records of the host they are of, their
/// time and their place.
fn finds(d: &Device, copies: &[(&[Stored], u64, &str)]) {
    let copies: Vec<_> = copies.iter().map(|(r, ms, from)| (r.to_vec(), *ms, (*from).to_owned())).collect();
    *d.finds.lock().unwrap() =
        Some(Arc::new(move |seed| Ok(copies.iter().filter_map(|(r, ms, from)| kept(r, *ms, from, seed)).collect())));
}

/// Waits until `d` keeps the copy of the group as its host has it now.
fn keeps(host: &Device, d: &Device) {
    let copy = |d: &Device| records(d).into_iter().find(|(n, _)| *n == RecordName::KeptCopy).map(|(_, b)| b);
    until("the member keeps the copy of the group", &[host, d], || copy(d).is_some_and(|c| Some(c) == copy(host)));
}

/// The copy that a device keeps.
fn held(d: &Device) -> Held {
    let kept = records(d).into_iter().find(|(n, _)| *n == RecordName::KeptCopy).expect("it keeps a copy");
    Held::read(&kept.1).unwrap()
}

/// A new device comes into the group of the host.
fn joins(host: &Device, new: &Device) {
    let (joins, code) = new.shows();
    let (adds, _) = host.open_process(scanned(&code.qr)).unwrap();
    let_in((host, &adds), (new, &joins));
}

/// The host and a member, which finds the copy of now, and the recovery key.
fn two(tag: &str) -> (Device, Device, String) {
    let (host, key) = Device::host_and_key(tag);
    let one = Device::new(tag, "Pixel");
    joins(&host, &one);
    keeps(&host, &one);
    finds(&one, &[(&records(&host), 7, "Mac")]);
    (host, one, key)
}

fn state(d: &Device, process: &str) -> (u64, State) {
    let n = api::ProcessNext { process: process.into(), ..Default::default() };
    let R::ProcessState(s) = d.engine.call(Op::ProcessNext(n)).unwrap() else { panic!() };
    (s.version, s.state.unwrap())
}

fn list(d: &Device, process: &str) -> (u64, Preview) {
    let (version, State::Preview(p)) = state(d, process) else { panic!("{:?}", state(d, process)) };
    (version, p)
}

fn recovery(d: &Device, process: &str) -> ShowRecovery {
    let (_, State::ShowRecovery(r)) = state(d, process) else { panic!("{:?}", state(d, process)) };
    r
}

/// What the list says of each device.
fn outcomes(p: &Preview) -> Vec<(&str, &str)> {
    let mut all: Vec<_> =
        p.rows.iter().map(|r| (r.device.as_ref().unwrap().name.as_str(), r.outcome.as_str())).collect();
    all.sort_unstable();
    all
}

/// The main device, as the list says it.
fn main(p: &Preview) -> Vec<&str> {
    p.rows.iter().filter(|r| r.main).map(|r| r.device.as_ref().unwrap().name.as_str()).collect()
}

fn id(p: &Preview, name: &str) -> Vec<u8> {
    p.rows.iter().find_map(|r| r.device.as_ref().filter(|d| d.name == name)).unwrap().id.clone()
}

/// The person gives the key and looks at the list.
fn shown(d: &Device, key: &str) -> (String, u64, Preview) {
    let (process, first) = d.open_process(CHANGE).unwrap();
    assert!(matches!(first, State::NeedKey(_)), "{first:?}");
    d.answer(&process, 0, typed(key)).unwrap();
    let (version, preview) = list(d, &process);
    (process, version, preview)
}

/// The person says yes to the list, and sees the new recovery key.
fn agreed(d: &Device, key: &str) -> (String, ShowRecovery) {
    let (process, version, _) = shown(d, key);
    d.answer(&process, version, A::Confirm(true)).unwrap();
    let r = recovery(d, &process);
    (process, r)
}

/// The whole move; the answer is the new recovery key.
fn moves(d: &Device, key: &str) -> String {
    let (process, r) = agreed(d, key);
    d.answer(&process, 0, A::Saved(true)).unwrap();
    assert!(matches!(state(d, &process).1, State::Done(_)));
    r.text.join("\n")
}

fn refused(r: Result<(), api::Error>, code: &str) -> api::Error {
    let e = r.unwrap_err();
    assert_eq!(e.code, code, "{e:?}");
    e
}

/// The names of the devices the device has in its group.
fn group(d: &Device) -> Vec<String> {
    let R::DevicesList(l) = d.engine.call(Op::DevicesList(api::DevicesList { offline: true })).unwrap() else {
        panic!()
    };
    let mut names: Vec<_> = l.devices.into_iter().map(|d| d.name).collect();
    names.sort_unstable();
    names
}

fn me(d: &Device) -> Vec<u8> {
    let R::EngineStatus(s) = d.engine.call(Op::EngineStatus(api::EngineStatus {})).unwrap() else { panic!() };
    s.device.unwrap().id
}

/// The device is a member as before.
fn member(d: &Device) {
    let hello = d.hello();
    assert!(hello.in_group);
    assert_eq!(hello.role(), Role::Member, "{:#?}", d.lines);
}

/// The port of a device. One that listens stays there: whoever heard of it
/// earlier still comes.
fn port(d: &Device) -> u32 {
    let open = d.lan.lock().unwrap().as_ref().and_then(|l| l.port()).map(u32::from);
    open.unwrap_or_else(|| {
        let R::HostListen(l) = d.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
        l.port
    })
}

/// What a device outside asks `d` for with this recovery key.
fn asks(d: &Device, key: &str) -> Option<Answered> {
    let at = (Ipv4Addr::LOCALHOST, u16::try_from(port(d)).unwrap()).into();
    copies::ask(at, &Opens::of(&sheet::read(key).unwrap().secret)).unwrap()
}

/// A device that ran anew is found on the network again.
fn found(by: &Device, d: &Device) {
    let port = port(d);
    let addrs = vec![format!("127.0.0.1:{port}")];
    by.engine.call(Op::HostFound(api::HostFound { key: d.name.into(), addrs, ..Default::default() })).unwrap();
}

/// The member meets the new one, and so has the group with it.
fn hears_of(member: &Device, new: &Device) {
    found(new, member);
    until("the member meets the new device", &[member, new], || group(member).contains(&new.name.to_owned()));
}

fn remove(d: &Device, device: Vec<u8>) -> Result<(), api::Error> {
    d.engine.call(Op::MembersRemove(api::MembersRemove { device, ..Default::default() })).map(drop)
}

#[test]
fn a_member_becomes_the_main_device() {
    let (host, one, key) = two("move");
    exchange(&host, &one, "before");
    let (process, version, preview) = shown(&one, &key);
    assert_eq!(outcomes(&preview), [("Mac", "stays"), ("Pixel", "stays")]);
    assert_eq!((preview.made_ms, preview.from.as_str(), preview.older), (7, "Mac", false));
    assert_eq!(main(&preview), ["Mac"]);
    refused(one.answer(&process, version - 1, A::Confirm(true)), "process/stale");
    assert_eq!(list(&one, &process), (version, preview));
    one.answer(&process, version, A::Confirm(true)).unwrap();
    let new = recovery(&one, &process).text.join("\n");
    assert_ne!(new, key);
    member(&one);
    assert_eq!((one.person.asked(), one.runs.lock().unwrap().len()), (0, 1), "nothing happened yet");

    one.answer(&process, 0, A::Saved(true)).unwrap();
    let State::Done(end) = state(&one, &process).1 else { panic!() };
    assert_eq!(end.device.unwrap().name, "Pixel");
    assert_eq!(one.hello().role(), Role::Root);
    assert_eq!((one.person.asked(), &*one.runs.lock().unwrap()), (1, &vec![true, false]));
    assert_eq!(*one.allows.lock().unwrap(), [true], "it was in the group: what its person turned off stays off");
    refused(one.answer(&process, 0, A::Saved(true)), "process/unknown");
    one.close(&process);

    // The former main device hears it, and both go on.
    found(&host, &one);
    until("the former main device is a member", &[&host, &one], || host.hello().role() == Role::Member);
    exchange(&host, &one, "after");
    for (d, code) in [(&host, "rights/not_root"), (&one, "move/host")] {
        let e = match d.name {
            "Mac" => remove(d, me(&one)),
            _ => d.open_process(CHANGE).map(drop),
        };
        refused(e, code);
    }

    // Neither key is anywhere, and the new one is as good as the first.
    for key in [&key, &new] {
        let seed = sheet::read(key).unwrap().secret;
        for d in [&host, &one] {
            for (name, bytes) in records(d) {
                assert!(!bytes.windows(32).any(|w| w == seed.as_slice()), "{} has the key in the {name}", d.name);
            }
            let said = format!("{:?}{:?}", d.lines.lock().unwrap(), d.events.lock().unwrap());
            assert!(!said.contains(key.lines().next().unwrap()), "{said}");
        }
    }
    finds(&host, &[(&records(&one), 8, "Pixel")]);
    let (process, _) = host.open_process(CHANGE).unwrap();
    refused(host.answer(&process, 0, typed(&key)), "move/used");
    host.close(&process);
    let (process, _, preview) = shown(&host, &new);
    assert_eq!(main(&preview), ["Pixel"]);
    host.close(&process);
    moves(&host, &new);
    found(&one, &host);
    until("the group is back", &[&host, &one], || one.hello().role() == Role::Member);
    exchange(&host, &one, "back");
}

/// The person keeps the key that moved the group until the former main device,
/// or another one, has the copy for the new key: this device says so.
#[test]
fn the_key_that_moved_the_group_is_kept_until_another_device_has_the_new_copy() {
    let (mut host, one, key) = two("last");
    host.engine.close();
    let (process, _) = agreed(&one, &key);
    one.answer(&process, 0, A::Saved(true)).unwrap();
    one.close(&process);
    assert_eq!(kinds(&one), ["last_recovery_key"]);
    host.restart();
    found(&host, &one);
    until("the former main device has the new copy", &[&host, &one], || kinds(&one) == ["former_recovery_key"]);
    keeps(&one, &host);
    assert_eq!(kinds(&host), [""; 0], "the main device reminds of it, not the others");
    let [last] = &notices(&one)[..] else { panic!() };
    assert!(last.dismissable);
    let args: Vec<_> = last.args.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(args, [("name", "Mac")], "it names the device that has the new copy");

    // It came from paper, so the program has nothing to erase.
    refused(erases(&one, &last.id, "right"), "recovery/no_yubikey");
    one.engine.call(Op::GroupDismiss(api::GroupDismiss { id: last.id.clone() })).unwrap();
    assert_eq!(kinds(&one), [""; 0]);
    one.engine.close();
    let mut one = one;
    one.restart();
    assert_eq!(kinds(&one), [""; 0], "the person said once that the sheet is destroyed");
}

fn notices(d: &Device) -> Vec<api::Notice> {
    let R::GroupNotices(n) = d.engine.call(Op::GroupNotices(api::GroupNotices {})).unwrap() else { panic!() };
    n.notices
}

fn kinds(d: &Device) -> Vec<String> {
    notices(d).into_iter().map(|n| n.kind).collect()
}

/// The person has a recovery key erased from the YubiKey.
fn erases(d: &Device, id: &str, pin: &str) -> Result<(), api::Error> {
    let card = Some(Card { pin: pin.into(), ..Default::default() });
    d.engine.call(Op::RecoveryErase(api::RecoveryErase { id: id.into(), card })).map(drop)
}

/// The recovery key that moved the group goes from the YubiKey once another
/// device has the new copy, and not before. The new one beside it stays.
#[test]
fn the_key_that_moved_the_group_goes_from_the_yubikey() {
    let (host, one, key) = two("erase");
    let tag = cbb_core::bus::moving::tag(&records(&one)).unwrap();
    one.card.0.lock().unwrap().push((tag, sheet::read(&key).unwrap().secret));
    let (process, _) = one.open_process(CHANGE).unwrap();
    one.answer(&process, 0, card("right")).unwrap();
    one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
    one.answer(&process, 0, card("right")).unwrap();
    one.close(&process);
    let former = held(&one).recoveries.former()[0];
    let id = format!("former_recovery_key/{}", cbb_core::bytes::hex(&former.name));
    assert_eq!(kinds(&one), ["last_recovery_key"]);
    refused(erases(&one, &id, "right"), "notice/unknown");
    assert!(one.card.0.lock().unwrap().iter().all(|(tag, _)| tag != ERASED));

    found(&host, &one);
    until("another device has the new copy", &[&host, &one], || kinds(&one) == ["former_recovery_key"]);
    let [last] = &notices(&one)[..] else { panic!() };
    assert_eq!(last.id, id);
    let arg = |name: &str| last.args[name].clone();
    assert_eq!((arg("name"), arg("yubikey"), arg("slot")), ("Mac".into(), SERIAL.to_string(), "95".into()));
    refused(erases(&one, &id, "wrong"), "card/pin");
    refused(erases(&one, "former_recovery_key/00", "right"), "notice/unknown");
    assert_eq!(kinds(&one), ["former_recovery_key"], "it lies there still");
    erases(&one, &id, "right").unwrap();
    assert_eq!(kinds(&one), [""; 0]);
    let keys: Vec<_> = one.card.0.lock().unwrap().iter().map(|(tag, _)| tag == ERASED).collect();
    assert_eq!(keys, [true, false], "the new recovery key stays");
    refused(erases(&one, &id, "right"), "notice/unknown");
}

/// The device that took the group is lost before another one had its copy. The
/// person takes the group on the next device with the first recovery key and the
/// one that the first move made.
#[test]
fn a_group_whose_new_main_device_is_lost_is_taken_with_both_keys() {
    let (host, one, first) = two("again");
    let two = Device::new("again", "iPad");
    joins(&host, &two);
    keeps(&host, &two);
    let old = records(&host);
    finds(&one, &[(&old, 7, "Mac")]);
    finds(&two, &[(&old, 7, "Mac")]);
    host.engine.close();
    let (process, shown) = agreed(&one, &first);
    one.answer(&process, 0, A::Saved(true)).unwrap();
    let second = shown.text.join("\n");
    one.engine.close();

    let (process, _, preview) = self::shown(&two, &first);
    assert!(!preview.again);
    refused(two.answer(&process, 0, typed(&first)), "move/same_key");
    refused(two.answer(&process, 0, typed("nonsense")), "recovery/sheet");
    assert!(!list(&two, &process).1.again, "a wrong key changes nothing");
    two.answer(&process, 0, typed(&second)).unwrap();
    let (version, preview) = list(&two, &process);
    assert!(preview.again);
    two.answer(&process, version, A::Confirm(true)).unwrap();
    two.answer(&process, 0, A::Saved(true)).unwrap();
    two.close(&process);
    assert_eq!(two.hello().role(), Role::Root);
    assert_eq!(held(&two).recoveries.former().len(), 2, "both keys act until they are destroyed");

    // The lost one is found and follows, though it was the main device.
    let mut one = one;
    one.restart();
    found(&one, &two);
    until("the lost device is a member", &[&one, &two], || one.hello().role() == Role::Member);
    // A copy goes once, to those who are online then.
    until("the two see each other", &[&one, &two], || two.online().contains(&one.name.to_owned()));
    two.copy("after both");
    until("the lost device gets a copy", &[&one, &two], || one.came("after both") == 1);
    until("both keys may go", &[&one, &two], || kinds(&two) == ["former_recovery_key"; 2]);
}

/// The device that repeated the move is lost too: the next one takes the group
/// with all three keys, and both lost ones follow when they are found.
#[test]
fn a_group_that_lost_two_main_devices_in_a_row_is_taken_with_all_keys() {
    let (host, one, first) = two("thrice");
    let two = Device::new("thrice", "iPad");
    joins(&host, &two);
    keeps(&host, &two);
    let old = records(&host);
    host.engine.close();
    let new = Device::new("thrice", "Phone");
    let (mut lost, mut keys) = (vec![one, two], vec![first]);
    for d in &lost {
        finds(d, &[(&old, 7, "Mac")]);
        keys.push(repeats(d, &keys));
        d.engine.close();
    }
    finds(&new, &[(&old, 7, "Mac")]);
    repeats(&new, &keys);
    assert_eq!(new.hello().role(), Role::Root);
    assert_eq!(held(&new).recoveries.former().len(), 3);
    for d in &mut lost {
        d.restart();
        found(d, &new);
        until("the lost device is a member", &[d, &new], || d.hello().role() == Role::Member);
    }
}

/// `d` takes the group with the first key, and repeats the moves that made the
/// others; the new recovery key.
fn repeats(d: &Device, keys: &[String]) -> String {
    let process = shown(d, &keys[0]).0;
    for key in &keys[1..] {
        d.answer(&process, 0, typed(key)).unwrap();
        refused(d.answer(&process, 0, typed(key)), "move/same_key");
    }
    let (version, preview) = list(d, &process);
    assert_eq!(preview.again, keys.len() > 1);
    d.answer(&process, version, A::Confirm(true)).unwrap();
    let new = recovery(d, &process).text.join("\n");
    d.answer(&process, 0, A::Saved(true)).unwrap();
    d.close(&process);
    new
}

/// Both keys of a repeated move lie on one YubiKey.
#[test]
fn a_yubikey_gives_the_other_key_for_a_repeated_move() {
    let (_host, one, first) = two("other-slot");
    let tag = cbb_core::bus::moving::tag(&records(&one)).unwrap();
    let (_other, second) = Device::host_and_key("other-slot-key");
    let (_third, third) = Device::host_and_key("third-slot-key");
    let seed = |key: &str| sheet::read(key).unwrap().secret;
    *one.card.0.lock().unwrap() = vec![(tag, seed(&first)), ("2".into(), seed(&second)), ("3".into(), seed(&third))];
    let (process, _) = one.open_process(CHANGE).unwrap();
    one.answer(&process, 0, card("right")).unwrap();
    assert!(!list(&one, &process).1.again);
    // Two more are on it, so the person names the slot.
    refused(one.answer(&process, 0, card("right")), "recovery/card");
    let of = |slot| A::Card(Card { pin: "right".into(), slot, ..Default::default() });
    refused(one.answer(&process, 0, of(0x95)), "recovery/card");
    one.answer(&process, 0, of(0x94)).unwrap();
    assert!(list(&one, &process).1.again);
}

/// After a start from its disk the new main device still is the owner.
#[test]
fn the_new_main_device_can_change_the_group() {
    let (host, mut one, key) = two("owns");
    let (process, _) = agreed(&one, &key);
    one.answer(&process, 0, A::Skip(true)).unwrap();
    one.restart();
    assert_eq!(one.hello().role(), Role::Root);
    let R::GroupNotices(n) = one.engine.call(Op::GroupNotices(api::GroupNotices {})).unwrap() else { panic!() };
    let kinds: Vec<_> = n.notices.iter().map(|n| n.kind.as_str()).collect();
    assert_eq!(kinds, ["last_recovery_key", "recovery_not_saved"], "no other device has the copy yet");
    let tab = Device::new("owns", "iPad");
    joins(&one, &tab);
    assert_eq!(group(&one), ["Mac", "Pixel", "iPad"]);
    remove(&one, me(&host)).unwrap();
    assert_eq!(group(&one), ["Pixel", "iPad"]);
    exchange_two(&one, &tab);
}

fn exchange_two(a: &Device, b: &Device) {
    // A copy goes once, to those who are online then.
    let sees = |a: &Device, b: &Device| a.online().contains(&b.name.to_owned());
    until("the two see each other", &[a, b], || sees(a, b) && sees(b, a));
    a.copy("one way");
    until("the copy of the main device", &[a, b], || b.came("one way") == 1);
    b.copy("the other way");
    until("the copy of the member", &[a, b], || a.came("the other way") == 1);
}

/// The person takes the lost main device out; what they saw is what is signed.
#[test]
fn a_device_in_no_group_takes_the_group_of_a_lost_one() {
    let (mut host, one, key) = two("lost");
    let mut new = Device::new("lost", "Phone");
    finds(&new, &[(&records(&host), 0, "Pixel")]);
    host.engine.close();
    let (process, _, preview) = shown(&new, &key);
    assert_eq!(outcomes(&preview), [("Mac", "stays"), ("Phone", "stays"), ("Pixel", "stays")]);
    assert!(!new.hello().in_group);
    let out = |ids: Vec<Vec<u8>>| A::LeaveOut(LeaveOut { devices: ids });
    let (mac, pixel) = (id(&preview, "Mac"), id(&preview, "Pixel"));
    new.answer(&process, 0, out(vec![pixel])).unwrap();
    assert_eq!(outcomes(&list(&new, &process).1), [("Mac", "stays"), ("Phone", "stays"), ("Pixel", "out")]);
    refused(new.answer(&process, 0, out(vec![vec![7; 32]])), "devices/unknown");
    refused(new.answer(&process, 0, out(vec![vec![7]])), "api/args");
    assert_eq!(outcomes(&list(&new, &process).1), [("Mac", "stays"), ("Phone", "stays"), ("Pixel", "out")]);
    new.answer(&process, 0, out(vec![mac])).unwrap();
    let (version, preview) = list(&new, &process);
    assert_eq!(outcomes(&preview), [("Mac", "out"), ("Phone", "stays"), ("Pixel", "stays")]);
    new.answer(&process, version, A::Confirm(true)).unwrap();
    new.answer(&process, 0, A::Saved(true)).unwrap();
    assert_eq!(group(&new), ["Phone", "Pixel"]);
    assert_eq!(&*new.runs.lock().unwrap(), &[true]);
    assert_eq!((&*new.allows.lock().unwrap(), new.away()), (&vec![true], true), "as after a joining");

    found(&one, &new);
    until("the member hears of the move", &[&one, &new], || group(&one) == ["Phone", "Pixel"]);
    exchange_two(&new, &one);
    new.restart();
    assert_eq!(new.hello().role(), Role::Root);

    // The lost one is found. It hears that the group went on without it.
    host.restart();
    found(&new, &host);
    until("the former main device hears that it is out", &[&host, &new], || !host.hello().in_group);
    assert_eq!(group(&new), ["Phone", "Pixel"]);
}

/// Whatever the person does before the last step, nothing changed.
#[test]
fn a_move_that_is_given_up_changes_nothing() {
    let (host, one, key) = two("given-up");
    let ends = |step: usize| {
        let (process, _) = one.open_process(CHANGE).unwrap();
        if step > 0 {
            one.answer(&process, 0, typed(&key)).unwrap();
        }
        if step > 1 {
            one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
        }
        process
    };
    for step in 0..3 {
        let process = ends(step);
        one.close(&process);
        refused(one.answer(&process, 0, A::Saved(true)), "process/unknown");
        // Another process takes the place of one that was left as well.
        ends(step);
    }
    let no = ends(1);
    one.answer(&no, 0, A::Confirm(false)).unwrap();
    assert!(matches!(state(&one, &no).1, State::Closed(c) if c.reason == "refused"));
    member(&one);
    assert_eq!((one.person.asked(), one.runs.lock().unwrap().len()), (0, 1));
    // The other records of a member come and go with the group.
    let of_a_host = |n: &RecordName| matches!(n, RecordName::Devices | RecordName::GroupCopy | RecordName::Owner);
    assert!(!records(&one).iter().any(|(n, _)| of_a_host(n)));
    exchange(&host, &one, "as before");
    // The recovery key is still good.
    moves(&one, &key);
}

/// These devices have no hardware for the keys of the group.
#[test]
fn keys_lie_in_a_file_only_if_the_person_agrees() {
    let (_host, one, key) = two("in-a-file");
    let new = Device::new("in-a-file", "Phone");
    finds(&new, &[(&records(&one), 0, "Pixel")]);
    for d in [&one, &new] {
        let e = d.open_process(Kind::ChangeRoot(ChangeRoot::default())).map(drop);
        refused(e, "group/keys_in_file");
    }
    member(&one);
    assert!(!new.hello().in_group);
    moves(&one, &key);
}

#[test]
fn each_step_takes_its_own_answers() {
    let (_host, one, key) = two("answers");
    let (process, _) = one.open_process(CHANGE).unwrap();
    let all = |fits: &[usize]| {
        let every = [
            typed(&key),
            A::Confirm(true),
            A::Confirm(false),
            A::LeaveOut(LeaveOut::default()),
            A::Saved(true),
            A::Saved(false),
            A::Skip(true),
            A::Skip(false),
            A::Digits(true),
        ];
        for (n, a) in every.into_iter().enumerate().filter(|(n, _)| !fits.contains(n)) {
            assert_eq!(one.answer(&process, 0, a).unwrap_err().code, "process/answer", "{n}");
        }
    };
    all(&[0]);
    one.answer(&process, 0, typed(&key)).unwrap();
    all(&[0, 1, 2, 3]);
    one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
    all(&[4, 6]);
    member(&one);
}

#[test]
fn what_opens_nothing_says_why() {
    let (host, one, key) = two("why");
    let (process, _) = one.open_process(CHANGE).unwrap();
    let mut wrong = key.clone();
    let last = if wrong.ends_with('0') { "1" } else { "0" };
    wrong.replace_range(wrong.len() - 1.., last);
    for bad in ["", "hello", &wrong] {
        assert_ne!(refused(one.answer(&process, 0, typed(bad)), "recovery/sheet").message, "");
    }
    refused(one.answer(&process, 0, A::Sheet(Sheet::default())), "api/args");
    let (other, others) = Device::host_and_key("why-other");
    let found = one.finds.lock().unwrap().take();
    refused(one.answer(&process, 0, typed(&others)), "move/key");
    *one.finds.lock().unwrap() = found;
    refused(one.answer(&process, 0, card("right")), "recovery/card");
    refused(one.answer(&process, 0, card("wrong")), "card/pin");

    // The group of another host, of which this one has the key.
    finds(&one, &[(&records(&other), 1, "Mac")]);
    let (process, _) = one.open_process(CHANGE).unwrap();
    refused(one.answer(&process, 0, typed(&others)), "move/other");
    finds(&one, &[]);
    let (process, _) = one.open_process(CHANGE).unwrap();
    refused(one.answer(&process, 0, typed(&key)), "move/no_copy");
    *one.finds.lock().unwrap() = Some(Arc::new(|_| Err(error::failed("test/away", "No network."))));
    let (process, _) = one.open_process(CHANGE).unwrap();
    refused(one.answer(&process, 0, typed(&key)), "test/away");
    assert!(matches!(state(&one, &process).1, State::NeedKey(_)));

    // Whatever the device found last, the group is as it was.
    member(&one);
    exchange(&host, &one, "nothing changed");
}

/// The host is lost, and nothing is around but the device itself: it takes the
/// group with the copy it keeps.
#[test]
fn a_member_takes_the_group_with_its_own_copy() {
    let (mut host, one, key) = two("own");
    host.engine.close();
    *one.finds.lock().unwrap() = None;
    let (process, _, p) = shown(&one, &key);
    assert_eq!((p.from.as_str(), p.older, main(&p)), ("Pixel", false, vec!["Mac"]));
    assert!(p.made_ms > 0);
    one.answer(&process, 0, A::LeaveOut(LeaveOut { devices: vec![id(&p, "Mac")] })).unwrap();
    let (version, _) = list(&one, &process);
    one.answer(&process, version, A::Confirm(true)).unwrap();
    one.answer(&process, 0, A::Saved(true)).unwrap();
    assert_eq!((one.hello().role(), group(&one)), (Role::Root, vec!["Pixel".to_owned()]));

    // The recovery key of another group opens nothing here.
    let tab = Device::new("own", "iPad");
    joins(&one, &tab);
    keeps(&one, &tab);
    *tab.finds.lock().unwrap() = None;
    let (process, _) = tab.open_process(CHANGE).unwrap();
    let (_other, others) = Device::host_and_key("own-other");
    refused(tab.answer(&process, 0, typed(&others)), "move/key");
    refused(tab.answer(&process, 0, typed(&key)), "move/used");
    // The former main device was off through all of it: its own copy cannot
    // say that the key was used, and it still takes itself for the main one.
    host.restart();
    refused(host.open_process(CHANGE).map(drop), "move/host");
}

/// Any device of the group gives the copy to one outside that has the recovery
/// key, says of a used key that it was used, and says nothing to anybody else.
#[test]
fn a_device_of_the_group_gives_the_copy_on_the_network() {
    let (host, one, key) = two("asks");
    let (other, others) = Device::host_and_key("asks-other");
    for d in [&host, &one] {
        let Some(Answered::Copy { from, state, copy, .. }) = asks(d, &key) else { panic!("{}", d.name) };
        assert_eq!((from.as_str(), state), (d.name, (copy.edition.epoch, copy.edition.state)));
        assert_eq!((copy.group(), group(d).len()), (held(&host).group(), 2));
        assert!(asks(d, &others).is_none());
        let line = "asked for the copy of another group";
        assert!(d.lines.lock().unwrap().iter().any(|l| l.contains(line)));
    }
    assert!(asks(&other, &key).is_none());

    // The new main device says so at once, and the other one once it heard.
    let new = moves(&one, &key);
    let says_used = |d: &Device| asks(d, &key) == Some(Answered::Used);
    until("the new main device says it", &[&one], || says_used(&one));
    found(&host, &one);
    until("the former main device says it", &[&host, &one], || says_used(&host));
    assert!(matches!(asks(&host, &new), Some(Answered::Copy { .. })));

    // Nobody takes a group that is closed.
    one.engine.call(Op::GroupLeave(api::GroupLeave { close: true, without_closing: false })).unwrap();
    until("no copy is given any more", &[&host, &one], || asks(&one, &new).is_none() && !host.hello().in_group);
}

/// A device gives so many copies in a minute, and whoever asks once more hears
/// nothing.
#[test]
fn a_device_gives_few_copies_in_a_minute() {
    let (_, one, key) = two("asks-often");
    let begun = Instant::now();
    for n in 0..Times::default().copies {
        assert!(asks(&one, &key).is_some(), "{n}");
    }
    let more = asks(&one, &key);
    assert!(more.is_none() || begun.elapsed() >= Duration::from_secs(60), "{more:?}");
}

/// Somebody nearby knows a later state of the group than any copy that opens:
/// the person sees that the list may be an old one.
#[test]
fn a_later_state_that_somebody_knows_is_told() {
    let (host, _one, key) = two("later");
    let now = records(&host);
    let phone = Device::new("later", "Phone");
    for (more, older) in [(0, false), (1, true)] {
        let now = now.clone();
        *phone.finds.lock().unwrap() = Some(Arc::new(move |seed| {
            let mut found: Vec<_> = ["one", "two"].iter().filter_map(|p| kept(&now, 1, p, seed)).collect();
            found[1].state.1 += more;
            Ok(found)
        }));
        let (process, _, p) = shown(&phone, &key);
        assert_eq!((p.older, p.alone), (older, false));
        phone.close(&process);
    }
}

/// A member finds nothing but its own copy: the person hears that nobody else said
/// whether it is the newest.
#[test]
fn a_copy_that_nobody_else_knows_is_told() {
    let (host, one, key) = two("alone");
    keeps(&one, &host);
    *one.finds.lock().unwrap() = None;
    let (process, _, p) = shown(&one, &key);
    assert_eq!((p.from.as_str(), p.older, p.alone), ("Pixel", false, true));
    one.close(&process);
}

/// The person kept no new recovery key: nobody takes the group with the copies
/// from then on, and the key that was used stays used.
#[test]
fn without_a_new_recovery_key_the_copies_are_of_no_use() {
    let (host, one, key) = two("no-key");
    let (process, _) = agreed(&one, &key);
    one.answer(&process, 0, A::Skip(true)).unwrap();
    found(&host, &one);
    until("the former main device is a member", &[&host, &one], || host.hello().role() == Role::Member);
    keeps(&one, &host);
    *host.finds.lock().unwrap() = None;
    let (process, _) = host.open_process(CHANGE).unwrap();
    refused(host.answer(&process, 0, typed(&key)), "move/used");
}

/// The newest copy that is good counts, whatever the others are.
#[test]
fn the_newest_good_copy_is_taken() {
    let (host, one, key) = two("newest");
    let first = records(&host);
    let tab = Device::new("newest", "iPad");
    joins(&host, &tab);
    let second = records(&host);
    let mut broken = second.clone();
    let copy = &mut broken.iter_mut().find(|(n, _)| *n == RecordName::GroupCopy).unwrap().1;
    let end = copy.len() - 1;
    copy[end] ^= 1;
    let three = [("Mac", "stays"), ("Pixel", "stays"), ("iPad", "stays")];
    hears_of(&one, &tab);

    finds(&one, &[(&broken, 99, "broken"), (&first, 98, "first"), (&second, 5, "second"), (&second, 6, "third")]);
    let (process, _, p) = shown(&one, &key);
    assert_eq!((p.from.as_str(), p.older), ("third", false));
    assert_eq!(outcomes(&p), three);
    assert!(one.lines.lock().unwrap().iter().any(|l| l.contains("from broken") && l.contains("move/damaged")));
    one.close(&process);

    finds(&one, &[(&first, 98, "first")]);
    let (process, _, p) = shown(&one, &key);
    assert_eq!((outcomes(&p).len(), p.older), (2, true), "this device knows a later list");
    one.close(&process);

    finds(&one, &[(&broken, 99, "broken")]);
    let (process, _) = one.open_process(CHANGE).unwrap();
    refused(one.answer(&process, 0, typed(&key)), "move/damaged");
}

/// A device in no group finds the copy of before a move, which the used recovery
/// key opens, beside a later one, which says that it was used.
#[test]
fn a_used_recovery_key_opens_no_old_copy_beside_a_later_one() {
    let (host, one, key) = two("used");
    let old = records(&host);
    finds(&one, &[(&old, 1, "Mac")]);
    let new_key = moves(&one, &key);
    let now = records(&one);
    let (tab, other) = (Device::new("used", "iPad"), Device::host("used-other"));
    finds(&tab, &[(&old, 9, "old"), (&now, 1, "now"), (&records(&other), 9, "other")]);
    let (process, _) = tab.open_process(CHANGE).unwrap();
    let e = refused(tab.answer(&process, 0, typed(&key)), "move/used");
    assert!(e.details.contains("now says that it moved the group before"), "{e:?}");
    tab.answer(&process, 0, typed(&new_key)).unwrap();
    assert_eq!(list(&tab, &process).1.from, "now");
}

/// The used recovery key and a copy from before make a main device of the group
/// as it was, since nothing there says that the key was used. The devices of
/// the later group do not take it for one of theirs.
#[test]
fn the_group_does_not_follow_a_used_recovery_key() {
    let (host, one, key) = two("fork");
    let old = records(&host);
    moves(&one, &key);
    found(&host, &one);
    until("the former main device hears of it", &[&host, &one], || host.hello().role() == Role::Member);

    let tab = Device::new("fork", "iPad");
    finds(&tab, &[(&old, 9, "old")]);
    moves(&tab, &key);
    let line = "it did not prove to be a device of the group";
    let says = |d: &Device| d.lines.lock().unwrap().iter().filter(|l| l.contains(line)).count();
    let before = says(&one) + says(&tab);
    found(&one, &tab);
    until("they are strangers", &[&one, &tab], || says(&one) + says(&tab) > before);
    assert_eq!((one.hello().role(), group(&one)), (Role::Root, vec!["Mac".to_owned(), "Pixel".to_owned()]));
    exchange_two(&one, &host);
}

/// The person said yes to a list that is not the group any more: they see it
/// again, and keep the new recovery key they have.
#[test]
fn a_group_that_changed_after_the_list_is_shown_again() {
    let (host, one, key) = two("changed");
    let (process, first) = agreed(&one, &key);
    let tab = Device::new("changed", "iPad");
    joins(&host, &tab);
    hears_of(&one, &tab);
    refused(one.answer(&process, 0, A::Saved(true)), "move/changed");
    member(&one);
    found(&host, &one);
    exchange_two(&host, &one);
    let (version, p) = list(&one, &process);
    assert_eq!((outcomes(&p).len(), p.older), (2, true), "the same copy is still all there is");
    one.answer(&process, version, A::Confirm(true)).unwrap();
    assert_eq!(one.hello().role(), Role::Root, "nobody is asked for the new key again");
    assert_eq!(group(&one), ["Mac", "Pixel"]);
    // It is the one that was shown.
    let new = first.text.join("\n");
    let phone = Device::new("changed", "Phone");
    finds(&phone, &[(&records(&one), 9, "Pixel")]);
    let (process, _) = phone.open_process(CHANGE).unwrap();
    phone.answer(&process, 0, typed(&new)).unwrap();
}

/// The person takes two devices out, and the main device removes one of them
/// meanwhile: the other choice holds in the new list.
#[test]
fn a_device_that_is_gone_from_the_new_list_is_not_taken_out_again() {
    let (host, one, key) = two("gone");
    let tab = Device::new("gone", "iPad");
    joins(&host, &tab);
    hears_of(&one, &tab);
    finds(&one, &[(&records(&host), 1, "Mac")]);
    let (process, _, p) = shown(&one, &key);
    let devices = [id(&p, "Mac"), id(&p, "iPad")].to_vec();
    one.answer(&process, 0, A::LeaveOut(LeaveOut { devices })).unwrap();
    let (version, p) = list(&one, &process);
    assert_eq!(outcomes(&p), [("Mac", "out"), ("Pixel", "stays"), ("iPad", "out")]);
    one.answer(&process, version, A::Confirm(true)).unwrap();

    remove(&host, id(&p, "iPad")).unwrap();
    until("the member knows", &[&host, &one], || group(&one) == ["Mac", "Pixel"]);
    finds(&one, &[(&records(&host), 2, "Mac")]);
    refused(one.answer(&process, 0, A::Saved(true)), "move/changed");
    let (version, p) = list(&one, &process);
    assert_eq!((outcomes(&p), p.older), (vec![("Mac", "out"), ("Pixel", "stays")], false));
    one.answer(&process, version, A::Confirm(true)).unwrap();
    assert_eq!((one.hello().role(), group(&one)), (Role::Root, vec!["Pixel".to_owned()]));
}

/// The person does not confirm it, or the chip is away: they try again, and
/// the keys of before stay good.
#[test]
fn who_does_not_confirm_it_changes_nothing() {
    let (host, one, key) = two("declined");
    let (process, _) = agreed(&one, &key);
    one.person.says(Some(Unopened::Declined));
    refused(one.answer(&process, 0, A::Saved(true)), "owner/declined");
    member(&one);
    one.person.says(Some("the chip is off".into()));
    let e = refused(one.answer(&process, list(&one, &process).0, A::Confirm(true)), "records/key");
    assert_eq!(e.details, "the chip is off");
    assert_eq!(one.runs.lock().unwrap().len(), 1, "it never stopped");
    exchange(&host, &one, "meanwhile");
    one.person.says(None);
    one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
    assert_eq!(one.hello().role(), Role::Root);
}

#[test]
fn a_yubikey_gives_the_key_and_takes_the_new_one() {
    let (host, one, key) = two("card");
    let tag = |key: &str, d: &Device| {
        let tag = cbb_core::bus::moving::tag(&records(d)).unwrap();
        (tag, sheet::read(key).unwrap().secret)
    };
    let (_other, others) = Device::host_and_key("card-other");
    // The key of another group is on it as well.
    *one.card.0.lock().unwrap() = vec![("0000000000000000".into(), sheet::read(&others).unwrap().secret)];
    one.card.0.lock().unwrap().push(tag(&key, &one));
    let (process, _) = one.open_process(CHANGE).unwrap();
    refused(one.answer(&process, 0, card("wrong")), "card/pin");
    one.answer(&process, 0, card("right")).unwrap();
    one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
    let shown = recovery(&one, &process);
    refused(one.answer(&process, 0, card("wrong")), "card/pin");
    assert_eq!(recovery(&one, &process), shown);
    // The key is on it, and the person does not confirm the move.
    one.person.says(Some(Unopened::Declined));
    refused(one.answer(&process, 0, card("right")), "owner/declined");
    one.person.says(None);
    one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
    assert_eq!(one.hello().role(), Role::Root);
    let keys = one.card.0.lock().unwrap().clone();
    assert_eq!(keys.len(), 3, "it went there once");
    assert_eq!(keys[2], tag(&shown.text.join("\n"), &one));

    // With the keys of both moves on it, the one of the group opens.
    *host.card.0.lock().unwrap() = keys;
    found(&host, &one);
    until("the former main device is a member", &[&host, &one], || host.hello().role() == Role::Member);
    // The settings say which key is the group's, and they come after the group.
    let named = |d: &Device| cbb_core::bus::moving::tag(&records(d));
    until("it has the settings of the group", &[&host, &one], || named(&host) == named(&one));
    finds(&host, &[(&records(&one), 1, "Pixel")]);
    let (process, _) = host.open_process(CHANGE).unwrap();
    host.answer(&process, 0, card("right")).unwrap();
    list(&host, &process);
}

/// The person leaves the screen while the device looks for a copy.
#[test]
fn a_process_that_is_closed_while_it_looks_takes_nothing() {
    let (host, one, key) = two("closed");
    let copy = records(&host);
    let (process, _) = one.open_process(CHANGE).unwrap();
    one.close(&process);
    let (engine, id) = (one.engine.clone(), Arc::new(std::sync::Mutex::new(String::new())));
    let which = id.clone();
    *one.finds.lock().unwrap() = Some(Arc::new(move |seed| {
        let process = which.lock().unwrap().clone();
        let n = api::ProcessNext { process: process.clone(), ..Default::default() };
        let R::ProcessState(s) = engine.call(Op::ProcessNext(n)).unwrap() else { panic!() };
        assert!(matches!(s.state, Some(State::Connecting(_))), "{s:?}");
        let again = api::ProcessAnswer { process: process.clone(), answer: Some(A::Skip(true)), ..Default::default() };
        assert_eq!(engine.call(Op::ProcessAnswer(again)).unwrap_err().code, "process/busy");
        engine.call(Op::ProcessClose(api::ProcessClose { process })).unwrap();
        Ok(kept(&copy, 0, "", seed).into_iter().collect())
    }));
    let (process, _) = one.open_process(CHANGE).unwrap();
    id.lock().unwrap().clone_from(&process);
    refused(one.answer(&process, 0, typed(&key)), "process/unknown");
    member(&one);
    // The place that finds the copies has the engine.
    *one.finds.lock().unwrap() = None;
}

/// The main device keeps its keys: it is refused before anything asks for the
/// keys of a group owner.
#[test]
fn a_main_device_takes_no_group() {
    let (host, one, key) = two("host");
    let R::GroupLeave(l) =
        host.engine.call(Op::GroupLeave(api::GroupLeave { close: true, without_closing: false })).unwrap()
    else {
        panic!()
    };
    assert!(l.closed);
    let asked = host.person.asked();
    finds(&host, &[(&records(&host), 1, "Mac")]);
    refused(host.open_process(CHANGE).map(drop), "group/closed");
    let (alone, _) = Device::host_and_key("host-alone");
    finds(&alone, &[(&records(&alone), 1, "Mac")]);
    let before = alone.person.asked();
    refused(alone.open_process(CHANGE).map(drop), "move/host");
    assert_eq!((host.person.asked(), alone.person.asked()), (asked, before));
    // A member of the closed group erased it.
    until("the group is over", &[&host, &one], || !one.hello().in_group);
    drop(key);
}

/// The power goes, or the disk refuses, at a step of what the move writes:
/// the device is the main one, or what it was, and says so.
fn cut(tag: &str, inside: bool) {
    let (host, key) = Device::host_and_key(tag);
    let mut one = Device::new(tag, "Pixel");
    if inside {
        joins(&host, &one);
    }
    let copy = records(&host);
    // It meets nobody, so that each try begins with the same records.
    host.engine.close();
    let kept = one.dir.with_extension("kept");
    let _ = std::fs::remove_dir_all(&kept);
    one.engine.close();
    std::fs::create_dir_all(&kept).unwrap();
    let copies = |from: &std::path::Path, to: &std::path::Path| {
        let _ = std::fs::remove_dir_all(to);
        std::fs::create_dir_all(to).unwrap();
        for f in std::fs::read_dir(from).into_iter().flatten().flatten() {
            std::fs::copy(f.path(), to.join(f.file_name())).unwrap();
        }
    };
    copies(&one.dir.join(FOLDER), &kept);
    for how in [How::Dies, How::Fails] {
        let (mut taken, mut not) = (0, 0);
        // Not at every byte: a file cut anywhere is cut.
        for step in (0..).step_by(2503) {
            copies(&kept, &one.dir.join(FOLDER));
            one.restart();
            finds(&one, &[(&copy, 1, "Mac")]);
            let (process, _) = agreed(&one, &key);
            faults::at(step, how);
            let answered = one.answer(&process, 0, A::Saved(true));
            let says = one.hello();
            let never = faults::off();
            one.restart();
            let is = one.hello();
            let at = format!("step {step} ({how:?}): {answered:?}");
            assert_eq!(
                is.role() == Role::Root,
                answered.is_ok() || how == How::Dies && is.role() == Role::Root,
                "{at}"
            );
            if how == How::Fails {
                // It went on from what it is.
                assert_eq!((says.in_group, says.role()), (is.in_group, is.role()), "{at}");
            }
            if is.role() == Role::Root {
                assert_eq!(group(&one), ["Mac", "Pixel"], "{at}");
                taken += 1;
            } else {
                assert_eq!(is.in_group, inside, "{at}");
                not += 1;
            }
            if never {
                break;
            }
        }
        assert!(not > 10 && taken > 0, "{how:?}: {not} cut, {taken} taken");
    }
    let _ = std::fs::remove_dir_all(&kept);
}

#[test]
fn a_cut_leaves_a_member_or_the_main_device() {
    cut("cut-member", true);
}

#[test]
fn a_cut_leaves_no_group_or_the_main_device() {
    cut("cut-new", false);
}

/// The disk is full at the end: the person says yes once more.
#[test]
fn a_move_the_disk_refused_may_come_again() {
    let (host, one, key) = two("full");
    let (process, _) = agreed(&one, &key);
    let mut ask = A::Saved(true);
    for step in [0, 9_000] {
        faults::at(step, How::Fails);
        let e = one.answer(&process, list_or_zero(&one, &process), ask).unwrap_err();
        assert!(!faults::off());
        assert_eq!((e.code.as_str(), e.details.is_empty()), ("bus/record", false), "{e:?}");
        member(&one);
        ask = A::Confirm(true);
    }
    found(&host, &one);
    exchange(&host, &one, "in between");
    one.answer(&process, list(&one, &process).0, ask).unwrap();
    assert_eq!(one.hello().role(), Role::Root);
    let events = one.events.lock().unwrap();
    assert_eq!(events.iter().filter(|e| is_end(e)).count(), 2, "of the joining and of the move");
    let of_the_move = events.iter().filter(|e| matches!(e, E::Process(s) if s.process == process));
    assert_eq!(of_the_move.count(), 1, "it has a recovery key, so the event tells its end alone");
}

fn list_or_zero(d: &Device, process: &str) -> u64 {
    if let (version, State::Preview(_)) = state(d, process) { version } else { 0 }
}

/// `d` announces itself on the network, and `by` hears of it.
fn announced(by: &Device, d: &Device) {
    let R::HostListen(l) = d.engine.call(Op::HostListen(api::HostListen { port: 0 })).unwrap() else { panic!() };
    let port = u16::try_from(l.port).unwrap();
    let place = Place { name: std::array::from_fn(|i| *d.name.as_bytes().get(i).unwrap_or(&0)), port };
    let lan = |d: &Device| d.lan.lock().unwrap().clone().unwrap();
    let (_, marks) = lan(d).marks(&place).expect("the time is known");
    lan(by).announced(d.name, &[(std::net::Ipv4Addr::LOCALHOST, port).into()], place, marks);
}

/// A device that was off while the group moved and another one was removed
/// afterwards is found by the new main device, although it knows neither of its
/// secrets.
#[test]
fn a_device_that_slept_through_a_move_and_a_removal_comes_back() {
    let (host, key) = Device::host_and_key("slept");
    let [one, mut tab, old] = ["Pixel", "iPad", "Watch"].map(|n| Device::new("slept", n));
    for d in [&one, &tab, &old] {
        joins(&host, d);
    }
    tab.engine.close();
    finds(&one, &[(&records(&host), 7, "Mac")]);
    moves(&one, &key);
    remove(&one, me(&old)).unwrap();
    tab.restart();
    announced(&one, &tab);
    exchange_two(&one, &tab);
}

/// The main device that a move took out while it was off hears of it, although
/// another device was removed since and every other one has met the new main
/// device.
#[test]
fn a_main_device_that_slept_through_its_removal_hears_of_it() {
    let (mut host, key) = Device::host_and_key("slept-host");
    let [one, tab, old] = ["Pixel", "iPad", "Watch"].map(|n| Device::new("slept-host", n));
    for d in [&one, &tab, &old] {
        joins(&host, d);
    }
    finds(&one, &[(&records(&host), 7, "Mac")]);
    host.engine.close();
    let (process, _, p) = shown(&one, &key);
    one.answer(&process, 0, A::LeaveOut(LeaveOut { devices: vec![id(&p, "Mac")] })).unwrap();
    one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
    one.answer(&process, 0, A::Saved(true)).unwrap();
    for d in [&tab, &old] {
        found(&one, d);
        until("the device knows of the move", &[&one, d], || !group(d).contains(&"Mac".to_owned()));
    }
    exchange_two(&one, &tab);
    remove(&one, me(&old)).unwrap();
    host.restart();
    announced(&one, &host);
    until("the former main device hears that it was removed", &[&one, &host], || !host.hello().in_group);
}

/// The other way round: a device that was off since before another one was
/// removed, and while the group moved after that. It knows a secret older than
/// the new main device takes, which finds it by the recovery key of the group
/// before, from its sheet as well as from a YubiKey.
#[test]
fn a_device_that_slept_through_a_removal_and_a_move_comes_back() {
    for (tag, on_yubikey) in [("slept-paper", false), ("slept-card", true)] {
        let (host, key) = Device::host_and_key(tag);
        let [one, mut tab, old] = ["Pixel", "iPad", "Watch"].map(|n| Device::new(tag, n));
        for d in [&one, &tab, &old] {
            joins(&host, d);
        }
        tab.engine.close();
        remove(&host, me(&old)).unwrap();
        keeps(&host, &one);
        exchange_two(&host, &one);
        finds(&one, &[(&records(&host), 7, "Mac")]);
        let name = cbb_core::bus::moving::tag(&records(&one)).unwrap();
        one.card.0.lock().unwrap().push((name, sheet::read(&key).unwrap().secret));
        host.engine.close();
        let (process, _) = one.open_process(CHANGE).unwrap();
        one.answer(&process, 0, if on_yubikey { card("right") } else { typed(&key) }).unwrap();
        one.answer(&process, list(&one, &process).0, A::Confirm(true)).unwrap();
        one.answer(&process, 0, A::Saved(true)).unwrap();
        assert_eq!(one.hello().role(), Role::Root);

        tab.restart();
        announced(&one, &tab);
        exchange_two(&one, &tab);
    }
}
