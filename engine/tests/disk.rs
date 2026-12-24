// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Devices of the test group (testdata/bus) that keep their records in a
//! folder: they start again from it, and a power cut at any step of any
//! write costs neither the group nor the device its place in it.

#[path = "../../core/tests/group/mod.rs"]
#[allow(dead_code, reason = "the tests of core/ use the rest of it")]
mod group;

use std::path::{Path, PathBuf};

use cbb_core::bus::error::Error;
use cbb_core::bus::member::{About, Member, Waiting};
use cbb_core::bus::memory::Room;
use cbb_core::bus::records::Records as _;
use cbb_engine::cpb::content::Shelf;
use cbb_engine::cpb::disk::{Disk, Over, Unopened, Vault, Wrapped};
use cbb_engine::whole::faults::{self, How};
use group::{Group, HOST, ONE, TWO};
use zeroize::Zeroizing;

struct File;

impl Vault for File {
    fn wrap(&self, _: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        Ok(None)
    }

    fn unwrap(&self, _: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        Err("no key store".into())
    }
}

struct Dir(PathBuf);

impl Dir {
    fn new(tag: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cbb-engine-group-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }

    /// The records of a device of the group, in this folder.
    fn fill(&self, g: &Group, device: usize) {
        let mut disk = Disk::create(&self.0, &File).unwrap();
        for (name, bytes) in g.records[device].clone().load().unwrap() {
            disk.write(name, true, &bytes).unwrap();
        }
        disk.stand().unwrap();
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Turns a device on from its folder.
fn start(g: &mut Group, device: usize, dir: &Path) -> Result<(), Error> {
    g.members[device] = None;
    let disk = Disk::open(dir, &File).expect("the folder opens").expect("the device is in a group");
    let parts = cbb_core::bus::node::Parts { records: Box::new(disk), ..g.parts(device) };
    g.net.set(g.ids[device], true);
    let memory = Box::leak(Box::new(parts.memory(Room::group(4))?));
    let about = About { version: "0.7.0".into(), form: "laptop".into(), ..Default::default() };
    g.members[device] = Some(Member::start(g.time(device), memory, parts, about, g.times)?);
    Ok(())
}

#[test]
fn a_device_goes_on_from_its_folder_after_a_restart() {
    let dir = Dir::new("restart");
    let mut g = Group::new();
    dir.fill(&g, ONE);
    g.start(HOST).unwrap();
    g.start(TWO).unwrap();
    for boots in 1..=3 {
        start(&mut g, ONE, &dir.0).unwrap();
        g.settle();
        assert_eq!(g.member(ONE).standing().boots, boots, "the count goes on");
        assert_eq!(g.member(ONE).waiting(), None);
        let text = format!("copy {boots}");
        g.copy(ONE, &text);
        g.settle();
        assert_eq!(g.shown(TWO).as_deref(), Some(text.as_str()), "a number the others took before is not used again");
        g.stop(ONE);
    }
}

/// A power cut at every step of what a start and a copy write: the folder
/// opens again, the device is in its group, and no other device takes it for
/// a copy of its key.
#[test]
fn a_power_cut_at_any_step_costs_the_device_nothing() {
    let dir = Dir::new("cut");
    let mut g = Group::new();
    dir.fill(&g, ONE);
    g.start(HOST).unwrap();
    g.start(TWO).unwrap();
    let mut last = 0;
    let mut cuts = 0;
    for how in [How::Dies, How::Fails] {
        // Not at every byte: a file cut anywhere is cut.
        for step in (0..).step_by(97) {
            faults::at(step, how);
            let started = start(&mut g, ONE, &dir.0);
            if started.is_ok() {
                // What the disk refuses while it runs, it says and goes on.
                let now = g.now;
                let _ = g.member(ONE).copy(now, Zeroizing::new(format!("cut {step}")));
            }
            let never = faults::off();
            g.stop(ONE);
            start(&mut g, ONE, &dir.0).unwrap_or_else(|e| panic!("step {step} ({how:?}): {}", e.details()));
            g.settle();
            let boots = g.member(ONE).standing().boots;
            assert!(boots > last, "step {step} ({how:?}): the count went back from {last} to {boots}");
            last = boots;
            let text = format!("after {how:?} {step}");
            g.copy(ONE, &text);
            g.settle();
            assert_eq!(g.shown(TWO), Some(text), "step {step} ({how:?})");
            assert!(!matches!(g.member(ONE).waiting(), Some(Waiting::Stopped(_))));
            g.stop(ONE);
            if never {
                break;
            }
            cuts += 1;
        }
    }
    assert!(cuts > 10, "{cuts} cuts");
}

/// Names the folder for the process that [`a_hard_stop_leaves_no_content`]
/// starts.
const STOPS: &str = "CBB_TEST_STOPS_IN";

/// A process that ends with no chance to clean up leaves the sealed content
/// of a copy, and of one half written. The next start removes both.
#[test]
fn a_hard_stop_leaves_no_content() {
    let secret = b"the content of a file".repeat(9000);
    if let Some(folder) = std::env::var_os(STOPS) {
        let disk = Disk::open(Path::new(&folder), &File).expect("the folder opens").expect("a group");
        let shelf = Shelf::new(disk.folder().to_owned());
        let outgoing = || {
            let mut o = shelf.outgoing(u64::MAX).expect("a file for the content");
            o.part("text/plain", "a.txt").and_then(|()| o.write(&secret)).expect("the content is written");
            o
        };
        shelf.put(outgoing()).expect("a copy");
        let _half = outgoing();
        std::process::abort();
    }
    let dir = Dir::new("content");
    let g = Group::new();
    dir.fill(&g, ONE);
    let folder = Disk::open(&dir.0, &File).unwrap().unwrap().folder().to_owned();
    let files = || {
        let all = std::fs::read_dir(&folder).unwrap().map(|f| f.unwrap().path());
        all.partition::<Vec<_>, _>(|f| f.extension().is_some_and(|e| e == "content"))
    };
    let (none, mut records) = files();
    assert_eq!(none.len(), 0);
    let test = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_hard_stop_leaves_no_content"])
        .env(STOPS, &dir.0)
        .output()
        .unwrap();
    let (left, _) = files();
    assert!(!test.status.success() && left.len() == 2, "{}: {left:?}", String::from_utf8_lossy(&test.stderr));
    for f in &left {
        let sealed = std::fs::read(f).unwrap();
        assert!(sealed.len() > 100_000 && !sealed.windows(20).any(|w| w == &secret[..20]), "{f:?} is not sealed");
    }
    let disk = Disk::open(&dir.0, &File).expect("the folder opens").expect("the group is there");
    let (left, mut after) = files();
    records.sort();
    after.sort();
    assert_eq!((left, after), (vec![], records), "the content is gone, and nothing else");
    drop(disk);
}

/// The group is over for the device, and the power goes, or the disk refuses,
/// at any step of erasing it. Either every record is still there, or none
/// opens any more and the device says why.
#[test]
fn a_power_cut_at_any_step_of_erasing_leaves_no_half_group() {
    let dir = Dir::new("erase");
    let g = Group::new();
    let whole = g.records[ONE].clone().load().unwrap().len();
    let (mut kept, mut gone) = (0, 0);
    for how in [How::Dies, How::Fails] {
        for step in 0.. {
            let _ = std::fs::remove_dir_all(dir.0.join("bus"));
            dir.fill(&g, ONE);
            faults::at(step, how);
            let erased = Disk::erase(&dir.0, Some(Over::Removed));
            let never = faults::off();
            match Disk::open(&dir.0, &File).unwrap_or_else(|e| panic!("step {step} ({how:?}): {e:?}")) {
                Some(mut disk) => {
                    assert!(erased.is_err(), "step {step} ({how:?}): it says that it is erased");
                    assert_eq!(disk.load().unwrap().len(), whole, "step {step} ({how:?})");
                    assert_eq!(Disk::over(&dir.0), None);
                    kept += 1;
                }
                None => {
                    assert_eq!(Disk::over(&dir.0), Some(Over::Removed), "step {step} ({how:?})");
                    let left = std::fs::read_dir(dir.0.join("bus")).unwrap().map(|f| f.unwrap().file_name());
                    let mut left: Vec<_> = left.collect();
                    left.sort();
                    assert_eq!(left, ["key.json", "lock"], "step {step} ({how:?})");
                    gone += 1;
                }
            }
            if never {
                break;
            }
        }
    }
    assert!(kept > 1 && gone > 1, "{kept} kept, {gone} gone");
}
