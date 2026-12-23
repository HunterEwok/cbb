// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What a chip does, on swtpm: a computer whose owner has no password, one
//! as Windows sets it up, another chip, and one without room.

use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command as Program};

use super::super::chip::storage_key;
use super::super::device::simulator::Simulator;
use super::super::wire::{Reader, Writer};
use super::*;

const OWNER: u32 = 0x4000_0001;
const LOCKOUT: u32 = 0x4000_000A;
const PLATFORM: u32 = 0x4000_000C;
const KEPT: u32 = 0x8100_0001;
const CREATE_PRIMARY: u32 = 0x131;

/// All that crossed the way: each command and its answer.
type Crossed = Arc<Mutex<Vec<(Vec<u8>, Vec<u8>)>>>;

/// A swtpm of its own, which ends with the test.
pub struct Swtpm {
    program: Child,
    dir: PathBuf,
    pub crossed: Crossed,
}

impl Drop for Swtpm {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Starts a new chip. Without swtpm there is none, and the test ends, unless
/// CBB_TPM_REQUIRED is set, as in CI.
pub fn start() -> Option<Swtpm> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("cbb-swtpm-{}-{n}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let program = Program::new("swtpm")
        .args(["socket", "--tpm2", "--flags", "not-need-init,startup-clear"])
        .arg("--tpmstate")
        .arg(format!("dir={}", dir.display()))
        .arg("--server")
        .arg(format!("type=unixio,path={}", dir.join("socket").display()))
        .stderr(std::process::Stdio::null())
        .spawn();
    match program {
        Ok(program) => Some(Swtpm { program, dir, crossed: Crossed::default() }),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&dir);
            assert!(std::env::var_os("CBB_TPM_REQUIRED").is_none(), "swtpm: {e}");
            eprintln!("not tested: swtpm: {e}");
            None
        }
    }
}

struct Tap(Simulator<UnixStream>, Crossed);

impl Way for Tap {
    fn send(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
        let answer = self.0.send(command)?;
        self.1.lock().unwrap().push((command.to_vec(), answer.clone()));
        Ok(answer)
    }
}

impl Swtpm {
    pub fn way(&mut self) -> Box<dyn Way> {
        loop {
            match connect(&self.dir, &self.crossed) {
                Ok(way) => return way,
                // It has just started.
                Err(e) => assert!(self.program.try_wait().unwrap().is_none(), "swtpm ended: {e}"),
            }
            std::thread::yield_now();
        }
    }

    /// This computer's TPM, if it has this chip.
    pub fn tpm(&mut self) -> Tpm {
        drop(self.way());
        let (dir, crossed) = (self.dir.clone(), self.crossed.clone());
        with(move || connect(&dir, &crossed).map_err(|e| NoWay::Failed(e.to_string())))
    }

    /// Runs a command that the program under test has not: with an empty
    /// password for its first handle if `auth`. Gives what the answer holds.
    fn run(&mut self, code: u32, handles: &[u32], auth: bool, params: &[u8]) -> Vec<u8> {
        let mut b = handles.iter().fold(Writer::default().u32(code), |b, h| b.u32(*h));
        if auth {
            b = b.u32(9).u32(0x4000_0009).sized(&[]).u8(1).sized(&[]);
        }
        let b = b.raw(params);
        let tag = if auth { 0x8002 } else { 0x8001 };
        let frame = Writer::default().u16(tag).u32(b.len() + 6).raw(&b.done()).done();
        let answer = self.way().send(&frame).unwrap();
        assert_eq!(answer[6..10], [0; 4], "{code:#x}");
        answer[10..].to_vec()
    }

    /// Makes a root key by the template and gives its handle.
    fn root(&mut self, template: Writer) -> u32 {
        let params = Writer::default().sized(&[0; 4]).sized(&template.done()).sized(&[]).u32(0).done();
        Reader(&self.run(CREATE_PRIMARY, &[OWNER], true, &params)).u32().unwrap()
    }

    /// Keeps the root key in the chip, as a system does.
    fn keep(&mut self, template: Writer) {
        let root = self.root(template);
        self.run(0x120, &[OWNER, root], true, &KEPT.to_be_bytes());
        self.run(0x165, &[], false, &root.to_be_bytes());
    }

    /// Sets a password of the owner that nobody knows.
    fn lock(&mut self) {
        self.run(0x129, &[OWNER], true, &Writer::default().sized(b"random, forgotten").done());
    }

    /// As Windows leaves a chip: an RSA root key kept in it, and a password
    /// of the owner.
    pub fn as_windows(&mut self) {
        self.keep(rsa_root());
        self.lock();
    }

    fn clear(&mut self) {
        self.run(0x126, &[LOCKOUT], true, &[]);
    }

    /// The objects and sessions that the chip holds.
    pub fn holds(&mut self) -> Vec<u32> {
        let mut all = Vec::new();
        for first in [0x8000_0000u32, 0x0200_0000] {
            let params = Writer::default().u32(1).u32(first).u32(16).done();
            let answer = self.run(0x17A, &[], false, &params);
            let mut r = Reader(&answer[5..]);
            let n = r.u32().unwrap();
            all.extend((0..n).map(|_| r.u32().unwrap()));
        }
        all
    }
}

fn connect(dir: &std::path::Path, crossed: &Crossed) -> io::Result<Box<dyn Way>> {
    let to = UnixStream::connect(dir.join("socket"))?;
    Ok(Box::new(Tap(Simulator(to), crossed.clone())))
}

/// The template of an elliptic root key, with its empty unique part.
fn ecc_root() -> Writer {
    storage_key().sized(&[0; 32]).sized(&[0; 32])
}

/// TCG's template of an RSA root key, which Windows has.
fn rsa_root() -> Writer {
    let t = Writer::default().u16(1).u16(0xB).u32(0x30472).sized(&[]);
    t.u16(6).u16(128).u16(0x43).u16(0x10).u16(2048).u32(0).sized(&[0; 256])
}

fn has(crossed: &Crossed, what: &[u8]) -> bool {
    let holds = |b: &[u8]| b.windows(what.len()).any(|w| w == what);
    crossed.lock().unwrap().iter().any(|(c, a)| holds(c) || holds(a))
}

/// Seals and opens at another start of the program; gives what is kept.
fn there_and_back(chip: &mut Swtpm) -> Kept {
    chip.crossed.lock().unwrap().clear();
    let kept = chip.tpm().seal(&SECRET).unwrap();
    let json = serde_json::to_string(&kept).unwrap();
    let again = || serde_json::from_str(&json).unwrap();
    assert_eq!(chip.tpm().unseal(again()).unwrap()[..], SECRET);
    assert!(!has(&chip.crossed, &SECRET), "the secret crossed the wires in the clear");
    assert!(!has(&chip.crossed, &kept.password), "the password crossed the wires");
    assert_eq!(chip.holds(), [0; 0], "what the program loaded stays in the chip");
    again()
}

fn lost(tpm: &Tpm, kept: Kept) -> bool {
    match tpm.unseal(kept) {
        Err(Unopened::Lost(why)) => why.starts_with("another TPM: "),
        other => panic!("{other:?}"),
    }
}

fn refused(tpm: &Tpm, kept: Kept) -> String {
    match tpm.unseal(kept) {
        Err(Unopened::Now(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_chip_keeps_a_secret() {
    let Some(mut chip) = start() else { return };
    let (one, two) = (there_and_back(&mut chip), there_and_back(&mut chip));
    assert!(one.storage.is_none() && one.root == two.root, "one root key, made by its template");
    assert!(one.password.len() == 32 && one.password != two.password && one.sealed != two.sealed);
}

#[test]
fn a_chip_of_windows_keeps_a_secret() {
    let Some(mut chip) = start() else { return };
    chip.as_windows();
    let (one, two) = (there_and_back(&mut chip), there_and_back(&mut chip));
    assert!(one.storage.is_some() && one.storage != two.storage && one.root == two.root);
    // A key of the system that is not the kept one, as after a clear.
    chip.clear();
    chip.keep(ecc_root());
    assert!(lost(&chip.tpm(), one));
}

#[test]
fn another_chip_and_a_cleared_one_have_lost_the_key() {
    let (Some(mut chip), Some(mut other)) = (start(), start()) else { return };
    let kept = || there_and_back(&mut chip);
    let (one, two) = {
        let mut kept = kept;
        (kept(), kept())
    };
    assert!(lost(&other.tpm(), one));
    chip.clear();
    assert!(lost(&chip.tpm(), two));
}

#[test]
fn another_name_is_asked_for_once_more() {
    let (Some(mut chip), Some(mut other)) = (start(), start()) else { return };
    let kept = there_and_back(&mut chip);
    let (right, wrong, asked) = (chip.tpm(), other.tpm(), AtomicUsize::new(0));
    let tpm = with(move || {
        let first = asked.fetch_add(1, Ordering::SeqCst) == 0;
        if first { (wrong.open)() } else { (right.open)() }
    });
    assert_eq!(tpm.unseal(kept).unwrap()[..], SECRET);
}

#[test]
fn a_password_of_the_owner_comes_later() {
    let Some(mut chip) = start() else { return };
    let (one, two) = (there_and_back(&mut chip), there_and_back(&mut chip));
    // The system keeps the same root key: the secret opens with it.
    chip.keep(ecc_root());
    chip.lock();
    assert_eq!(chip.tpm().unseal(one).unwrap()[..], SECRET);
    // Without it the key is not lost: the password may go again.
    let Some(mut chip) = start() else { return };
    chip.lock();
    let why = refused(&chip.tpm(), two);
    assert!(why.contains("TPM2_CreatePrimary") && why.contains("TPM_RC_BAD_AUTH"), "{why}");
}

#[test]
fn an_owner_whom_the_firmware_switched_off() {
    let Some(mut chip) = start() else { return };
    let kept = there_and_back(&mut chip);
    chip.run(0x121, &[PLATFORM], true, &Writer::default().u32(OWNER).u8(0).done());
    let why = refused(&chip.tpm(), kept);
    assert!(why.contains("TPM_RC_HIERARCHY"), "{why}");
    let Err(Unsealed::Failed(why)) = chip.tpm().seal(&SECRET) else { panic!("sealed") };
    assert!(why.contains("TPM2_ReadPublic"), "{why}");
}

#[test]
fn a_damaged_blob_is_not_a_lost_key() {
    let Some(mut chip) = start() else { return };
    let mut kept = there_and_back(&mut chip);
    let last = kept.sealed.private.len() - 1;
    kept.sealed.private[last] ^= 1;
    match chip.tpm().unseal(kept) {
        Err(Unopened::Damaged(why)) => assert!(why.contains("TPM2_Load: TPM_RC_INTEGRITY"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_wrong_password_opens_nothing() {
    let Some(mut chip) = start() else { return };
    let mut kept = there_and_back(&mut chip);
    kept.password[0] ^= 1;
    let why = refused(&chip.tpm(), kept);
    assert!(why.contains("TPM2_Unseal"), "{why}");
    assert_eq!(chip.holds(), [0; 0]);
}

#[test]
fn a_chip_with_other_programs_keys_in_it() {
    let Some(mut chip) = start() else { return };
    // swtpm has room for three, and nobody here takes a key out of it, as a
    // resource manager does. CBB needs two.
    let theirs = chip.root(ecc_root());
    let kept = chip.tpm().seal(&SECRET).unwrap();
    assert_eq!(chip.tpm().unseal(kept).unwrap()[..], SECRET);
    chip.root(ecc_root());
    let Err(Unsealed::Failed(why)) = chip.tpm().seal(&SECRET) else { panic!("sealed") };
    assert!(why.contains("TPM_RC_OBJECT_MEMORY"), "{why}");
    assert_eq!(chip.holds().len(), 2, "theirs stay, {theirs:#x} too");
}

#[test]
fn a_chip_that_is_busy_for_a_while_seals_all_the_same() {
    let Some(mut chip) = start() else { return };
    let to = chip.tpm();
    let tpm = with(move || {
        let mut way = (to.open)()?;
        let mut turn = 0;
        Ok(Box::new(Fake(move |c: &[u8]| {
            turn += 1;
            if turn % 2 == 1 { Ok(refusal(0x90A)) } else { way.send(c) }
        })))
    });
    let kept = tpm.seal(&SECRET).unwrap();
    assert_eq!(tpm.unseal(kept).unwrap()[..], SECRET);
    assert_eq!(chip.holds(), [0; 0]);
}

#[test]
fn the_log_names_the_commands_and_no_secret() {
    let Some(mut chip) = start() else { return };
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let l = lines.clone();
    let tpm = Tpm { log: Arc::new(move |s| l.lock().unwrap().push(s.into())), ..chip.tpm() };
    tpm.unseal(tpm.seal(&SECRET).unwrap()).unwrap();
    let lines = lines.lock().unwrap();
    if crate::error::show_details() {
        assert!(lines.iter().any(|l| l.starts_with("cbb: the TPM: TPM2_Unseal: done, ")), "{lines:?}");
    } else {
        assert!(lines.is_empty(), "{lines:?}");
    }
}
