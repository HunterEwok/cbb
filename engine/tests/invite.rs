// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A new device on another network joins by an invitation, as the two apps see
//! it, over a real server on this machine (docs/bus-joining.md, "From another
//! network"). The server does not run on Windows.

#![cfg(not(windows))]

#[path = "invite/alone.rs"]
mod alone;
#[allow(dead_code, reason = "the tests of a move use the rest of it")]
mod devices;
#[path = "invite/screens.rs"]
mod screens;

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use cbb_api::v1::process_answer::Answer as A;
use cbb_api::v1::process_open::{Invite, Join, Kind, join};
use cbb_api::v1::process_state::{ShowCode, State};
use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::bus::joining::{INVITE_MAX_S, INVITE_S};
use cbb_core::bytes::{hex, random_bytes};
use cbb_core::mailbox::address::{Address, SecretPath};
use cbb_core::mailbox::code::Code;
use cbb_engine::Engine;
use cbb_mailbox::limits::{Tier, Times, Totals};
use cbb_mailbox::server::{Config, Front, Server};
use cbb_mailbox::tls::Keys;
use devices::{Device, until};

const PATH: &str = "a_path_that_only_the_link_names";

/// A server, its folder and what it said.
struct Own {
    dir: PathBuf,
    said: Arc<Mutex<Vec<String>>>,
    /// How many mailboxes one network may have; None for a server with a secret
    /// path, which counts no shares.
    share: Option<u64>,
    port: u16,
    server: Option<Server>,
}

impl Own {
    fn new(share: Option<u64>) -> Own {
        let dir = std::env::temp_dir().join(format!("cbb-invite-{}", hex(&random_bytes::<8>())));
        let mut own = Own { dir, said: Arc::default(), share, port: 0, server: None };
        own.start();
        own
    }

    fn start(&mut self) {
        std::fs::create_dir_all(&self.dir).unwrap();
        let said = self.said.clone();
        let (paths, tier, totals) = match self.share {
            None => (vec![SecretPath::read(PATH).unwrap()], Tier::OWN, Totals::OWN),
            Some(n) => (vec![], Tier::NO_PASS, Totals { boxes: n * Totals::OTHER.shares[0], ..Totals::OTHER }),
        };
        let server = Server::start(Config {
            listen: ([127, 0, 0, 1], self.port).into(),
            dir: self.dir.clone(),
            front: Front::Tls(Keys::Own),
            paths,
            shares: self.share.is_some(),
            tiers: vec![tier],
            totals,
            times: Times::PAGE,
            debug: true,
            clock: Arc::new(cbb_mailbox::clock::System),
            log: Arc::new(move |s: &str| said.lock().unwrap().push(s.into())),
        });
        let server = server.unwrap();
        self.port = server.port();
        self.server = Some(server);
    }

    fn stop(&mut self) {
        drop(self.server.take());
    }

    fn link(&self) -> String {
        let at = Address::typed(&format!("127.0.0.1:{}", self.port)).unwrap();
        let path = if self.share.is_none() { SecretPath::read(PATH) } else { None };
        Address { key: self.server.as_ref().unwrap().key(), path, ..at }.link()
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        self.stop();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// A device that nobody on the local network finds.
fn apart(d: Device) -> Device {
    *d.strange.lock().unwrap() = (Vec::new(), true);
    d
}

/// The host of a group that has this server and uses the internet.
fn host(tag: &str, own: &Own) -> Device {
    let d = apart(Device::host(tag));
    d.engine.call(Op::AwaySet(api::AwaySet { on: true, consent: true })).unwrap();
    d.engine.call(Op::AwayServer(api::AwayServer { link: own.link(), consent: true })).unwrap();
    until("its mailbox is open", &[&d], || away(&d).server.unwrap().connected);
    d
}

fn new(tag: &str, name: &'static str) -> Device {
    apart(Device::new(tag, name))
}

fn away(d: &Device) -> api::Away {
    let R::Away(a) = d.engine.call(Op::AwayStatus(api::AwayStatus {})).unwrap() else { panic!() };
    a
}

fn try_invite(d: &Device, expires_s: u32) -> Result<(String, ShowCode), api::Error> {
    let (process, state) = d.open_process(Kind::Invite(Invite { expires_s }))?;
    let State::ShowCode(code) = state else { panic!("{state:?}") };
    Ok((process, code))
}

fn invite(d: &Device) -> (String, String) {
    let (process, code) = try_invite(d, 0).unwrap();
    (process, code.invite)
}

fn by(line: &str, consent: bool) -> Kind {
    Kind::Join(Join { code: Some(join::Code::Invite(line.into())), consent, ..Default::default() })
}

fn joins(d: &Device, line: &str) -> String {
    d.open_process(by(line, true)).unwrap().0
}

/// The question about who came: its version, and the fingerprint it shows.
fn asked(d: &Device, process: &str) -> (u64, String) {
    let asks = |s: &State| if let State::Confirm(c) = s { Some(c.fingerprint.clone()) } else { None };
    d.follow(process, "question", asks)
}

/// The fingerprint that the new device shows of itself.
fn shows(d: &Device, process: &str) -> String {
    let own = |s: &State| if let State::ShowFingerprint(f) = s { Some(f.fingerprint.clone()) } else { None };
    d.follow(process, "fingerprint", own).1
}

/// The whole failure, for its message and its cause.
fn failure(d: &Device, process: &str) -> (api::Error, bool) {
    let fails = |s: &State| if let State::Failed(f) = s { Some((f.error.clone().unwrap(), f.retry)) } else { None };
    d.follow(process, "failure", fails).1
}

fn read(d: &Device, line: &str) -> Result<(), api::Error> {
    d.engine.call(Op::ProcessReadInvite(api::ProcessReadInvite { invite: line.into() })).map(drop)
}

/// Both people see the same fingerprint, in groups that are easy to read out, and
/// the device is in the group after the yes. Neither device ever saw the other on a
/// local network.
#[test]
fn a_device_on_another_network_joins_by_an_invitation() {
    let own = Own::new(None);
    let (host, new) = (host("comes", &own), new("comes", "Pixel"));
    let (invites, line) = invite(&host);
    read(&new, &line).unwrap();
    // The person is asked about the internet, also when a camera read the text.
    let scanned = Kind::Join(Join { code: Some(join::Code::Qr(line.clone())), ..Default::default() });
    for unasked in [by(&line, false), scanned] {
        assert_eq!(new.open_process(unasked).unwrap_err().code, "away/consent");
    }
    assert_eq!(new.files(), Vec::<String>::new());
    let joins = joins(&new, &format!(" {line}\n"));
    let (version, fingerprint) = asked(&host, &invites);
    assert_eq!(shows(&new, &joins), fingerprint);
    let groups: Vec<_> = fingerprint.split(' ').collect();
    assert!(groups.len() == 6 && groups.iter().all(|g| g.len() == 5 && g.bytes().all(|b| b.is_ascii_digit())));
    assert!(!new.hello().in_group, "not before the person decides");
    host.answer(&invites, version, A::Confirm(true)).unwrap();
    let (there, here) = (host.done(&invites), new.done(&joins));
    assert_eq!((there.device.clone(), there.device.unwrap().name.as_str()), (here.device, "Pixel"));
    assert!(new.hello().in_group && away(&new).on, "it goes on over the internet");

    // Copies go both ways, over the server alone.
    let both = [&host, &new];
    until("the mailbox of the new device is open", &both, || away(&new).server.unwrap().connected);
    host.copy("from the host");
    until("the copy of the host", &both, || new.came("from the host") == 1);
    new.copy("from the new device");
    until("the copy of the new device", &both, || host.came("from the new device") == 1);

    // Its door is gone: whoever else has the text hears that from the server.
    let late = self::new("comes", "Tablet");
    let waits = self::joins(&late, &line);
    let (e, _) = failure(&late, &waits);
    assert_eq!(e.code, "join/invite_over", "{e:?}");
    assert_eq!(late.files(), ["lock"], "nothing of it stays");
}

/// The text of an invitation, its secret and the secret path of the server are in
/// no log of a device or the server, and in no status.
#[test]
fn the_secrets_of_an_invitation_are_told_nowhere() {
    let own = Own::new(None);
    let (host, new) = (host("told", &own), new("told", "Pixel"));
    let (invites, line) = invite(&host);
    let secret = line.strip_prefix("cbb://join#").expect("the form of the text");
    let joins = joins(&new, &line);
    let (version, _) = asked(&host, &invites);
    host.answer(&invites, version, A::Confirm(true)).unwrap();
    host.done(&invites);
    new.done(&joins);
    let wrong = format!("{}x", &line[..line.len() - 2]);
    let e = read(&new, &wrong).unwrap_err();
    let mut said = own.said.lock().unwrap().join("\n") + &format!("{e:?}");
    for d in [&host, &new] {
        said += &d.lines.lock().unwrap().join("\n");
        said += &format!("{:?}", d.hello());
        for op in [Op::AwayStatus(api::AwayStatus {}), Op::EngineStatus(api::EngineStatus {})] {
            said += &format!("{:?}", d.engine.call(op));
        }
    }
    assert!(said.contains("mailbox: "), "the server's log is among it");
    // Any part of it would do for a search in what a person sends us.
    let parts = secret.as_bytes().chunks(16).map(|c| std::str::from_utf8(c).unwrap());
    for part in parts.filter(|p| p.len() == 16).chain([PATH]) {
        assert!(!said.contains(part), "{part} is told");
    }
}

/// One who has the text and is not the one invited: the no closes the
/// invitation, also for the one it was for.
#[test]
fn a_no_ends_the_invitation() {
    let own = Own::new(None);
    let (host, stranger) = (host("no", &own), new("no", "Stranger"));
    let (invites, line) = invite(&host);
    let comes = joins(&stranger, &line);
    let (version, _) = asked(&host, &invites);
    let invited = new("no", "Pixel");
    let second = joins(&invited, &line);
    host.answer(&invites, version, A::Confirm(false)).unwrap();
    let (e, retry) = failure(&host, &invites);
    assert_eq!((e.code.as_str(), retry), ("join/invite_refused", false));
    assert_eq!(stranger.fails(&comes), "join/refused");
    let e = failure(&invited, &second).0;
    assert!(["join/invite_over", "join/invite_used"].contains(&e.code.as_str()), "{e:?}");
    assert!(!stranger.hello().in_group && !invited.hello().in_group);
    // The next one is for the one invited.
    let (invites, line) = invite(&host);
    let second = joins(&invited, &line);
    let (version, fingerprint) = asked(&host, &invites);
    assert_eq!(shows(&invited, &second), fingerprint);
    host.answer(&invites, version, A::Confirm(true)).unwrap();
    invited.done(&second);
}

/// The person closes the invitation: the server has no door any more. The same
/// after its time.
#[test]
fn a_cancelled_or_late_invitation_lets_nobody_in() {
    let own = Own::new(None);
    let host = host("cancel", &own);
    let (invites, line) = invite(&host);
    host.close(&invites);
    let one = new("cancel", "Pixel");
    let e = failure(&one, &joins(&one, &line)).0;
    assert_eq!(e.code, "join/invite_over", "{e:?}");

    let (invites, line) = invite(&host);
    host.ahead.store(u64::from(INVITE_S) * 1000, Ordering::SeqCst);
    host.copy("the clock moved");
    let expired = |s: &State| matches!(s, State::Failed(f) if f.error.as_ref().is_some_and(|e| e.code == "join/late"));
    host.follow(&invites, "end of its time", |s| expired(s).then_some(()));
    // The clock of the other one is behind: it hears it from the server.
    let two = new("cancel", "Tablet");
    let e = failure(&two, &joins(&two, &line)).0;
    assert_eq!(e.code, "join/invite_over", "{e:?}");
}

/// It lives as long as the person says, a day at most.
#[test]
fn an_invitation_lives_for_an_hour_or_up_to_a_day() {
    let own = Own::new(None);
    let host = host("term", &own);
    for (asked, good) in [(0, INVITE_S), (7200, 7200), (INVITE_MAX_S + 1, INVITE_MAX_S)] {
        let (process, code) = try_invite(&host, asked).unwrap();
        let wall = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let left = (code.expires_ms - wall).div_ceil(1000);
        assert!((u64::from(good) - 30..=u64::from(good)).contains(&left), "{asked}: {left}");
        assert!(code.digits.is_empty() && code.qr.is_empty());
        host.close(&process);
    }
}

/// A restart of the host ends its invitations: it closes the door when it runs
/// again.
#[test]
fn a_restart_of_the_host_closes_the_door() {
    let own = Own::new(None);
    let mut host = host("restart", &own);
    let (_, line) = invite(&host);
    let one = new("restart", "Pixel");
    host.restart();
    until("its mailbox is open again", &[&host], || away(&host).server.unwrap().connected);
    until("the door is closed", &[&host], || {
        let waits = joins(&one, &line);
        let code = failure(&one, &waits).0.code;
        code == "join/invite_over"
    });
}

/// A server that does not answer is no end of the invitation: each device says the
/// real cause, and the same text works once the server is there.
#[test]
fn a_server_that_is_away_is_told_as_such() {
    let mut own = Own::new(None);
    let host = host("gone", &own);
    let (invites, line) = invite(&host);
    own.stop();
    let one = new("gone", "Pixel");
    let e = failure(&one, &joins(&one, &line)).0;
    assert!(e.code.starts_with("server/") && !e.details.is_empty(), "{e:?}");
    // The host makes no invitation that nobody could use.
    host.close(&invites);
    let e = try_invite(&host, 0).unwrap_err();
    assert!(e.code.starts_with("server/") && !e.details.is_empty(), "{e:?}");
    own.start();
    until("the server is there again", &[&host], || away(&host).server.unwrap().connected);
    let (invites, line) = invite(&host);
    let joins = joins(&one, &line);
    let (version, _) = asked(&host, &invites);
    host.answer(&invites, version, A::Confirm(true)).unwrap();
    one.done(&joins);
}

#[test]
fn without_the_internet_nobody_is_invited() {
    let own = Own::new(None);
    let host = host("off", &own);
    host.engine.call(Op::AwaySet(api::AwaySet { on: false, consent: false })).unwrap();
    let e = try_invite(&host, 0).unwrap_err();
    assert_eq!(e.code, "away/off", "{e:?}");
    let one = Device::new("off", "Pixel");
    for line in ["https://example.org", "cbb://join#AQAA", &one.shows().1.qr] {
        assert_eq!(read(&one, line).unwrap_err().code, "join/not_invite");
        assert_eq!(one.open_process(by(line, true)).unwrap_err().code, "join/not_invite");
    }
}

/// On an open server a door is a mailbox like any other: it counts in the share of
/// its network, does not pass beyond it, and gives its place back.
#[test]
fn a_door_counts_in_the_share_of_its_network() {
    let own = Own::new(Some(3));
    let (one, two) = (host("share", &own), host("other", &own));
    // Two mailboxes and one door are the whole share.
    let (first, _) = invite(&one);
    let e = try_invite(&two, 0).unwrap_err();
    assert_eq!(e.code, Code::ShareFull.text(), "{e:?}");
    one.close(&first);
    until("the place is free again", &[&one, &two], || try_invite(&two, 0).is_ok());
}
