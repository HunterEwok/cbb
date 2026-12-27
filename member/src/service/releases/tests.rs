// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use cbb_core::bus::content::{Contents, object};
use cbb_core::bus::message::Release;
use cbb_core::bus::records::RecordError;
use cbb_core::release::testing::TestKey;
use zeroize::Zeroizing;

use super::super::world::{HOST, ONE, TWO, World, op};
use super::*;

/// The archive of the release in these tests, longer than one read of it.
const ARCHIVE: usize = 300_000;
const NAME: &str = "cbb_1.2.3_linux_amd64.tar.gz";

fn archive() -> Vec<u8> {
    (0..ARCHIVE).map(|i| (i % 251) as u8).collect()
}

fn sum(bytes: &[u8]) -> [u8; 32] {
    cbb_core::bytes::sha256(bytes)
}

/// The signed files of a release whose channel file has the number `seq`, under the
/// root `root`, which lists the archive.
fn release(seq: u64, root: u8) -> Vec<u8> {
    let (root, key) = (TestKey::new(root), TestKey::new(2));
    let (at, ends) = (uptime::wall_ms() - 1000, uptime::wall_ms() + 86_400_000);
    let sign = |v: serde_json::Value, k: &TestKey| k.sign(&serde_json::to_vec(&v).unwrap());
    let files = serde_json::json!([{"name": NAME, "size": ARCHIVE, "sha256": crate::releases::hex(&sum(&archive())),
        "binaries": [{"name": "cbb/cbb", "sha256": "cd".repeat(32)}]}]);
    let release = sign(
        serde_json::json!({"v": 1, "type": "release", "version": "1.2.3", "channel": crate::update::CHANNEL,
            "time_ms": at, "files": files}),
        &key,
    );
    let channel = sign(
        serde_json::json!({"v": 1, "type": "channel", "channel": crate::update::CHANNEL, "seq": seq, "time_ms": at,
            "expires_ms": ends, "release": "1.2.3", "release_sha256": crate::releases::hex(&release.hash())}),
        &key,
    );
    let keys = sign(
        serde_json::json!({"v": 1, "type": "keys", "seq": 1, "time_ms": at, "expires_ms": ends,
            "keys": key.keys("test", "")}),
        &root,
    );
    let all = [("keys", &keys), ("channel", &channel), ("release", &release)];
    let all = all.map(|(name, f)| (name, serde_json::to_vec(f).unwrap()));
    let all: Vec<_> = all.iter().map(|(name, f)| (*name, f.as_slice())).collect();
    crate::releases::set_of(&all).unwrap().get().as_bytes().to_vec()
}

/// The next service of this thread takes releases under the root 1.
fn trusts() {
    crate::update::TRUSTED.set(Some(TestKey::new(1).root("test")));
}

fn channel(s: &Service) -> Option<u64> {
    s.releases.for_group(uptime::wall_ms()).map(|r| r.channel)
}

/// What `cbb update` gets from the service for the archive, and how it ended.
fn asks(s: &Arc<Service>) -> std::thread::JoinHandle<Result<Vec<u8>>> {
    let s = s.clone();
    std::thread::spawn(move || {
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        let reads = std::thread::spawn(move || {
            let mut r = control::Reader::new(theirs);
            let mut all = Vec::new();
            while let Ok(Some(m)) = r.read() {
                all.extend(m.payload.iter());
            }
            all
        });
        let sent = s.send_release_file(&crate::releases::hex(&sum(&archive())), &mut ours);
        drop(ours);
        let all = reads.join().unwrap();
        sent.map(|()| all)
    })
}

/// `cbb update` on `s` installed the archive and hands it over.
fn has_archive(s: &Service) {
    let at = s.releases.files_dir().unwrap().join("given");
    std::fs::write(&at, archive()).unwrap();
    s.releases.keep_file(&crate::releases::hex(&sum(&archive())), &at, uptime::wall_ms()).unwrap();
    s.engine().release_changed();
}

/// One computer fetches a release. The others get it from each other, also once
/// the first one is gone, and an archive when `cbb update` asks for it.
#[test]
fn a_release_goes_from_one_computer_to_the_next() {
    trusts();
    let mut w = World::with("release-host", HOST, &[]);
    trusts();
    let one = w.beside("release-one", ONE);
    w.svc.request(&Message::new(op("release"), release(7, 1))).unwrap();
    w.until("the second computer has the release", |_| (channel(&one) == Some(7)).then_some(()));
    has_archive(&one);
    // The archive waits until somebody asks.
    assert!(w.svc.releases.for_group(uptime::wall_ms()).unwrap().archives.is_empty());
    let mut got = None;
    w.until("the first computer hears of the archive", |w| {
        let asked = got.get_or_insert_with(|| asks(&w.svc));
        if !asked.is_finished() {
            return None;
        }
        // It may not have heard yet that the other one has it.
        got.take().unwrap().join().unwrap().ok().map(|all| assert!(all == archive()))
    });
    assert!(w.said("an archive of the release came from"));
    cbb_engine::Engine::close(one.engine());
    w.group.net.set(w.group.ids[ONE], false);

    trusts();
    let two = w.beside("release-two", TWO);
    w.until("the third computer has it too", |_| (channel(&two) == Some(7)).then_some(()));
    let mut got = None;
    w.until("the archive passed on", |_| {
        let asked = got.get_or_insert_with(|| asks(&two));
        if !asked.is_finished() {
            return None;
        }
        got.take().unwrap().join().unwrap().ok().map(|all| assert!(all == archive()))
    });
    // A newer one replaces it everywhere, and its archives go with it.
    two.request(&Message::new(op("release"), release(8, 1))).unwrap();
    w.until("the newer one", |w| (channel(&w.svc) == Some(8)).then_some(()));
}

/// What a device of the test group gives, how often it was asked for the first
/// bytes of a content, and where it stops.
struct Gives {
    all: Vec<Vec<u8>>,
    asked: Arc<Mutex<Vec<[u8; 32]>>>,
}

impl Contents for Gives {
    fn read(
        &mut self,
        sha: &[u8; 32],
        offset: u64,
        length: usize,
    ) -> std::result::Result<Option<Zeroizing<Vec<u8>>>, RecordError> {
        if offset == 0 {
            self.asked.lock().unwrap().push(*sha);
        }
        // The archive is found by its size, so that a damaged one goes under its name.
        let named = |b: &&Vec<u8>| sum(b) == *sha || b.len() == ARCHIVE && *sha == sum(&archive());
        Ok(self.all.iter().find(named).map(|b| {
            let from = b.len().min(offset as usize);
            Zeroizing::new(b[from..b.len().min(from + length)].to_vec())
        }))
    }
}

/// `device` says that it has the signed files `set` as the release `seq`, and the
/// archive `file`.
fn says(w: &mut World, device: usize, seq: u64, set: &[u8], file: Option<Vec<u8>>) -> Arc<Mutex<Vec<[u8; 32]>>> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let archives = file.iter().map(|_| sum(&archive())).collect();
    let all = [set.to_vec()].into_iter().chain(file).collect();
    let now = w.group.now;
    let m = w.group.member(device);
    m.gives(Box::new(Gives { all, asked: asked.clone() }));
    m.has_release(now, Some(Release { keys: 1, channel: seq, set: object(set), archives }));
    asked
}

/// A computer takes only what is signed under its roots and newer than what it has,
/// whatever another device says of it, and asks that device for it once.
#[test]
fn a_release_that_does_not_hold_is_asked_for_once() {
    trusts();
    let mut w = World::with("release-refused", ONE, &[HOST, TWO]);
    w.svc.request(&Message::new(op("release"), release(7, 1))).unwrap();
    for (n, set) in [release(9, 3), release(6, 1), b"{}".to_vec(), b"no JSON".to_vec()].iter().enumerate() {
        let asked = says(&mut w, HOST, 9, set, None);
        w.until("it is asked for", |_| (asked.lock().unwrap().len() == 1).then_some(()));
        // The other device names the same: it is asked, and the first one never again.
        let other = says(&mut w, TWO, 9, set, None);
        w.until("the other is asked", |_| (other.lock().unwrap().len() == 1).then_some(()));
        let refused = |w: &World| w.count("is not taken") == 2 * (n + 1);
        w.until("both are refused", |w| refused(w).then_some(()));
        w.svc.engine().release_changed();
        let (now, up) = (w.group.now, w.group.ids[HOST]);
        w.group.net.set(up, false);
        w.until("the host is away", |w| {
            w.group.member(HOST).drive(now).unwrap();
            w.svc.devices().unwrap().iter().any(|d| d.root && !d.online).then_some(())
        });
        w.group.net.set(up, true);
        w.until("the host is back", |w| w.svc.devices().unwrap().iter().any(|d| d.root && d.online).then_some(()));
        assert_eq!((asked.lock().unwrap().len(), channel(&w.svc)), (1, Some(7)));
    }
    // One that holds is taken all the same.
    says(&mut w, HOST, 9, &release(9, 1), None);
    w.until("the good one", |w| (channel(&w.svc) == Some(9)).then_some(()));
}

/// An archive that is damaged, or whose device goes in the middle of it, comes from
/// the next device; from none, `cbb update` hears that it is not here.
#[test]
fn an_archive_comes_from_the_next_device_when_one_fails() {
    trusts();
    let mut w = World::with("release-archive", ONE, &[HOST, TWO]);
    w.svc.request(&Message::new(op("release"), release(1, 1))).unwrap();
    // They are asked in the order of their IDs.
    let (first, next) = if w.group.ids[HOST] < w.group.ids[TWO] { (HOST, TWO) } else { (TWO, HOST) };
    let ask = asks(&w.svc);
    w.until("the answer", |_| ask.is_finished().then_some(()));
    let e = ask.join().unwrap().unwrap_err();
    assert!(e.message().contains("does not hold the file"), "{}", e.for_log());

    let here = w.svc.releases.path_of(&crate::releases::hex(&sum(&archive())));
    let mut damaged = archive();
    damaged[ARCHIVE - 1] ^= 1;
    for goes in [false, true] {
        // Each has a newer release, so that this computer takes it from there and
        // knows what the device has.
        let mut hears = |device, seq, file| {
            let asked = says(&mut w, device, seq, &release(seq, 1), Some(file));
            w.until("it knows the device", |w| (channel(&w.svc) == Some(seq)).then_some(()));
            asked
        };
        let seq = if goes { 4 } else { 2 };
        let bad = hears(first, seq, if goes { archive() } else { damaged.clone() });
        let good = hears(next, seq + 1, archive());
        let asked =
            |all: &Arc<Mutex<Vec<[u8; 32]>>>| all.lock().unwrap().iter().filter(|sha| **sha == sum(&archive())).count();
        let ask = asks(&w.svc);
        if goes {
            w.until("the first is asked", |_| (asked(&bad) == 1).then_some(()));
            w.group.stop(first);
        }
        w.until("the archive", |_| ask.is_finished().then_some(()));
        assert!(ask.join().unwrap().unwrap() == archive(), "goes: {goes}");
        assert_eq!((asked(&bad), asked(&good)), (1, 1), "goes: {goes}");
        assert!(w.said("an archive of the release did not come from"));
        std::fs::remove_file(&here).unwrap();
        w.svc.engine().release_changed();
    }
    // Nothing of the failed ones stays.
    let left = std::fs::read_dir(w.svc.releases.files_dir().unwrap()).unwrap().count();
    assert_eq!(left, 0);
}
