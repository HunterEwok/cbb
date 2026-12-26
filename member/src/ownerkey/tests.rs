// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The agent between a service that a test plays and a program that stands in
//! for cbb-owner-key, with real keys of ML-DSA-87.

use std::time::Instant;

use cbb_core::bus::node::Signer;
use cbb_core::bus::owner::OwnerKey;
use cbb_core::bytes::b64;

use super::*;
use crate::helper::tests::{quoted, write_script};

/// What the stand-in does, and the folder where it writes the requests down.
const SAYS: &str = "CBB_FAKE_OWNER_KEY";
const FOLDER: &str = "CBB_FAKE_OWNER_KEY_FOLDER";

/// This test program plays cbb-owner-key when [`SAYS`] is set, on descriptor 3 as
/// the helper's stand-in does.
#[test]
fn the_program() {
    use std::os::fd::FromRawFd;
    let Ok(says) = std::env::var(SAYS) else { return };
    let folder = PathBuf::from(std::env::var_os(FOLDER).unwrap());
    // SAFETY: the script opens descriptor 3 for this process alone.
    let mut out = unsafe { std::fs::File::from_raw_fd(3) };
    let mut stdin = std::io::stdin();
    while let Some(ask) = read::<Ask>(&mut stdin).unwrap() {
        let mut lines = std::fs::OpenOptions::new().create(true).append(true).open(folder.join("asked")).unwrap();
        writeln!(
            lines,
            "{}",
            serde_json::to_string(&Ask { key: String::new(), bytes: String::new(), ..ask.clone() }).unwrap()
        )
        .unwrap();
        let answer = Answer { id: ask.id, outcome: Outcome::Done, ..Answer::default() };
        let refused = |outcome| Answer { outcome, ..answer.clone() };
        let answer = match (ask.what, says.as_str()) {
            (_, "ends") => std::process::exit(3),
            // As when its 30 seconds are over at that moment.
            (_, "ends once") if std::fs::create_dir(folder.join("ended")).is_ok() => std::process::exit(0),
            (Do::Make, "unsupported") => {
                let cause = Cause { r#type: "CryptoKit".into(), code: 4, message: "no such chip".into() };
                Answer { cause: Some(cause), ..refused(Outcome::Unsupported) }
            }
            (Do::Make, _) => {
                let key = OwnerKey::random().unwrap();
                let both = [key.public_key(), key.private()].concat();
                Answer { key: b64::encode(&both), public_key: b64::encode(key.public_key()), ..answer }
            }
            (Do::Sign, "declines") => refused(Outcome::Declined),
            (Do::Sign, "lost") => {
                let cause = Cause { r#type: "CryptoTokenKit".into(), code: -3, message: "a trial key signed".into() };
                Answer { cause: Some(cause), ..refused(Outcome::Lost) }
            }
            (Do::Sign, "silent") => continue,
            (Do::Sign, _) => {
                let both = b64::decode_str(&ask.key).unwrap();
                let (public, private) = both.split_at(2592);
                let mut key = OwnerKey::of(private, public).unwrap();
                key.begin(1, "", &b64::decode_str(&ask.bytes).unwrap());
                let signature = key.ready().unwrap().1.unwrap();
                Answer { signature: b64::encode(&signature), ..answer }
            }
            (Do::Cancel, _) => refused(Outcome::Declined),
        };
        write(&mut out, &answer).unwrap();
    }
    std::process::exit(0);
}

/// A stand-in and what it was asked.
pub(crate) struct Stand {
    program: PathBuf,
}

impl Stand {
    pub fn new(says: &str) -> Stand {
        let exe = std::env::current_exe().unwrap();
        let program = write_script(&format!(
            "{SAYS}={} {FOLDER}=\"$(dirname \"$0\")\" exec {} --exact ownerkey::tests::the_program --nocapture --quiet --test-threads=1 3>&1 >/dev/null",
            quoted(says),
            quoted(&exe.display().to_string()),
        ));
        Stand { program }
    }

    /// Serves the service at the other end of `conn`, as cbb agent does.
    pub fn serves(&self, conn: UnixStream) {
        let program = self.program.clone();
        std::thread::spawn(move || link(conn, &program, &(Arc::new(|_: &str| {}) as Log)));
    }

    /// The requests that came, without their bytes.
    pub fn asked(&self) -> Vec<Ask> {
        let lines = std::fs::read_to_string(self.program.with_file_name("asked")).unwrap_or_default();
        lines.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// Waits until `n` requests came.
    pub fn until(&self, n: usize) -> Vec<Ask> {
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            let asked = self.asked();
            if asked.len() >= n {
                return asked;
            }
            assert!(Instant::now() < end, "only {asked:?} came");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// The service's end of an agent whose program does what `says` says.
struct Service {
    conn: UnixStream,
    stand: Stand,
}

impl Service {
    fn new(says: &str) -> Service {
        let (conn, agent) = UnixStream::pair().unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        let stand = Stand::new(says);
        stand.serves(agent);
        Service { conn, stand }
    }

    fn asks(&mut self, ask: &Ask) {
        write(&mut self.conn, ask).unwrap();
    }

    fn hears(&mut self) -> Answer {
        read(&mut self.conn).unwrap().expect("the agent is there")
    }
}

fn sign(id: u64, purpose: For, action: &str) -> Ask {
    Ask { id, what: Do::Sign, purpose: Some(purpose), action: action.into(), ..Ask::default() }
}

#[test]
fn the_program_reads_what_a_signature_is_for() {
    let mut s = Service::new("silent");
    for (id, purpose, action) in [(1, For::Create, ""), (2, For::Move, ""), (3, For::Change, "cbb remove \"phone\"")] {
        s.asks(&sign(id, purpose, action));
    }
    let asked = s.stand.until(3);
    let reasons: Vec<_> = asked.iter().map(|a| (a.id, a.reason.as_str())).collect();
    let change = "change your CBB group\n\ncbb remove \"phone\"";
    assert_eq!(
        reasons,
        [(1, "make a CBB group on this Mac"), (2, "make this Mac the main device of your CBB group"), (3, change)]
    );
    assert!(asked.iter().all(|a| a.purpose.is_none() && a.action.is_empty()));
}

#[test]
fn what_the_program_left_goes_to_its_next_start() {
    let mut s = Service::new("ends once");
    s.asks(&Ask { id: 7, ..Ask::default() });
    let made = s.hears();
    assert_eq!((made.id, made.outcome), (7, Outcome::Done), "{made:?}");
    assert_eq!(b64::decode_str(&made.public_key).unwrap().len(), 2592);
    assert_eq!(s.stand.asked().len(), 2);
}

#[test]
fn a_program_that_only_ends_says_so() {
    let mut s = Service::new("ends");
    s.asks(&Ask { id: 7, ..Ask::default() });
    let answer = s.hears();
    assert_eq!((answer.id, answer.outcome), (7, Outcome::Failed));
    assert!(answer.cause.unwrap().message.contains('3'), "its exit status");
    assert_eq!(s.stand.asked().len(), 2);
    // The next request starts it anew.
    s.asks(&Ask { id: 8, ..Ask::default() });
    assert_eq!(s.hears().id, 8);
}

#[test]
fn a_program_that_is_not_there_is_an_answer_too() {
    let (mut conn, agent) = UnixStream::pair().unwrap();
    std::thread::spawn(move || link(agent, Path::new("/nowhere/cbb-owner-key"), &(Arc::new(|_: &str| {}) as Log)));
    write(&mut conn, &sign(1, For::Change, "")).unwrap();
    let answer: Answer = read(&mut conn).unwrap().unwrap();
    assert_eq!((answer.id, answer.outcome), (1, Outcome::Failed));
    assert!(answer.cause.unwrap().message.contains("/nowhere/cbb-owner-key"));
}

#[test]
fn a_question_is_taken_back() {
    let mut s = Service::new("silent");
    // Nothing waits for it, so the program hears nothing of it.
    s.asks(&Ask { id: 1, what: Do::Cancel, ..Ask::default() });
    s.asks(&sign(2, For::Change, ""));
    s.asks(&Ask { id: 2, what: Do::Cancel, ..Ask::default() });
    assert_eq!((s.hears().outcome, s.stand.asked().len()), (Outcome::Declined, 2));
}

#[test]
fn a_frame_that_is_too_large_does_not_go() {
    let ask = Ask { bytes: "A".repeat(MOST), ..Ask::default() };
    assert!(write(&mut Vec::new(), &ask).is_err());
    let mut long = (MOST as u32 + 1).to_be_bytes().to_vec();
    long.extend([b' '; 9]);
    assert!(read::<Ask>(&mut long.as_slice()).is_err());
    assert!(read::<Ask>(&mut &b""[..]).unwrap().is_none());
    assert!(read::<Ask>(&mut &b"\0\0"[..]).is_err());
}
