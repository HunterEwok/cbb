// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::sync::{Arc, Mutex};

use super::*;
use crate::tpm::NoWay;
use crate::tpm::tests::{fake, none, refusal, with};

type Lines = Arc<Mutex<Vec<String>>>;

fn hardware(tpm: Tpm) -> (Hardware, Lines) {
    let lines = Lines::default();
    let l = lines.clone();
    let log = Arc::new(move |s: &str| l.lock().unwrap().push(s.into()));
    (Hardware { enclave: None, tpm, off: false, log }, lines)
}

/// A Mac whose enclave is a key of the tests.
fn mac() -> (Hardware, Lines) {
    let (h, lines) = hardware(none());
    (Hardware { enclave: Some(crate::sekey::tests::SOFT), ..h }, lines)
}

/// Why nothing opened: the key is there and does not open now.
fn now(h: &Hardware, w: &Wrapped) -> String {
    match h.unwrap(w) {
        Err(Unopened::Now(why)) => why,
        other => panic!("{other:?}"),
    }
}

fn damaged(h: &Hardware, w: &Wrapped) -> String {
    match h.unwrap(w) {
        Err(Unopened::Damaged(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_enclave_keeps_the_key_without_a_helper() {
    let (h, lines) = mac();
    let w = h.wrap(&[7; 32]).unwrap().unwrap();
    assert_eq!(w.by, "secure-enclave");
    let kept: serde_json::Value = serde_json::from_slice(&w.key).unwrap();
    assert_eq!(kept.as_object().unwrap().keys().collect::<Vec<_>>(), ["se"], "the key goes nowhere beside its seal");
    assert_eq!(kept["se"]["v"], 1, "the seal as Go's helper keeps it");
    assert_eq!(h.unwrap(&w).unwrap().as_slice(), [7; 32]);
    assert!(lines.lock().unwrap().is_empty(), "nothing to say");

    let mut other = kept.clone();
    other["se"]["v"] = 2.into();
    let other = Wrapped { by: w.by.clone(), key: serde_json::to_vec(&other).unwrap() };
    assert!(now(&h, &other).contains("unknown version"));
    let (pc, _) = hardware(none());
    assert!(now(&pc, &w).contains("this is no Mac"));
}

#[test]
fn a_mac_keeps_the_key_in_a_file_and_says_why() {
    let (h, lines) = mac();
    let off = Hardware { off: true, ..h };
    assert_eq!(off.wrap(&[7; 32]).unwrap(), None);
    let none = Enclave { seal: |_| Ok(None), ..crate::sekey::tests::SOFT };
    let without = Hardware { enclave: Some(none), off: false, ..off };
    assert_eq!(without.wrap(&[7; 32]).unwrap(), None);
    let lines = lines.lock().unwrap();
    assert!(lines[0].ends_with("a key of the group in a file: CBB_TPM=off"));
    assert!(lines[1].ends_with("a key of the group in a file: this Mac has no Secure Enclave"), "{lines:?}");
}

#[test]
fn an_enclave_that_fails_never_puts_the_key_into_a_file() {
    let (h, lines) = mac();
    let broken = Enclave {
        seal: |_| Err(crate::error::Error::msg("the Secure Enclave: making the key")),
        ..crate::sekey::tests::SOFT
    };
    let h = Hardware { enclave: Some(broken), ..h };
    let failed = Unopened::Now("the Secure Enclave: making the key".into());
    assert_eq!(h.wrap(&[7; 32]).unwrap_err(), failed);
    assert!(lines.lock().unwrap().is_empty(), "no word of a file");

    // The folder gets no key, so no group is saved, and the error says why.
    let dir = std::env::temp_dir().join(format!("cbb-broken-enclave-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let e = cbb_engine::cpb::disk::Disk::create(&dir, &h).err().unwrap();
    let files: Vec<_> = std::fs::read_dir(dir.join(cbb_engine::cpb::disk::FOLDER))
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.file_name())
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(e.code, "records/key");
    assert!(format!("{e:?}").contains("making the key"), "{e:?}");
    assert!(!files.iter().any(|f| f == "key.json"), "{files:?}");
}

/// The whole way: the folder's key in a chip of swtpm, and the folder in a
/// computer with another chip.
#[cfg(target_os = "linux")]
#[test]
fn the_tpm_keeps_the_key_and_gives_it_back() {
    use crate::tpm::tests::swtpm::start;
    use cbb_core::bus::records::{RecordName, Records as _};
    use cbb_engine::cpb::disk::{Disk, FOLDER};
    let (Some(mut chip), Some(mut other)) = (start(), start()) else { return };
    let (h, lines) = hardware(chip.tpm());
    let w = h.wrap(&[7; 32]).unwrap().unwrap();
    assert_eq!(w.by, "tpm");
    let kept: serde_json::Value = serde_json::from_slice(&w.key).unwrap();
    let parts: Vec<_> = kept["tpm"].as_object().unwrap().keys().collect();
    assert_eq!(parts, ["password", "private", "public", "root"], "the key goes nowhere beside its seal");
    assert_eq!(h.unwrap(&w).unwrap().as_slice(), [7; 32]);

    let dir = std::env::temp_dir().join(format!("cbb-tpm-folder-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut disk = Disk::create(&dir, &h).unwrap();
    let written = disk.write(RecordName::Local, true, b"a record");
    let stands = disk.stand();
    drop(disk);
    let opens = Disk::open(&dir, &h).map(|d| d.is_some());
    let moved = Disk::open(&dir, &hardware(other.tpm()).0).map(|_| ());
    let stays = dir.join(FOLDER).join("key.json").exists();
    let _ = std::fs::remove_dir_all(&dir);
    written.unwrap();
    stands.unwrap();
    assert!(opens.unwrap());
    assert_eq!(moved.unwrap_err().code, "records/key_lost");
    assert!(stays, "nothing is erased by itself: the disk may go back");
    assert!(lines.lock().unwrap().is_empty(), "nothing to say");
}

#[test]
fn a_computer_without_hardware_keeps_the_key_in_a_file_and_says_why() {
    let (h, lines) = hardware(none());
    assert_eq!(h.wrap(&[7; 32]).unwrap(), None);
    let (f, said) = hardware(with(|| Err(NoWay::Denied("/dev/tpmrm0: permission denied".into()))));
    assert_eq!(f.wrap(&[7; 32]).unwrap(), None);
    let (lines, said) = (lines.lock().unwrap(), said.lock().unwrap());
    assert!(lines[0].ends_with("a key of the group in a file: no TPM to use: /dev/tpmrm0: not found"), "{lines:?}");
    assert!(
        said[0].ends_with("a key of the group in a file: no TPM to use: /dev/tpmrm0: permission denied"),
        "{said:?}"
    );
}

#[test]
fn a_tpm_that_fails_never_puts_the_key_into_a_file() {
    let (h, lines) = hardware(fake(|_| Ok(refusal(0x101))));
    let failure = "the TPM refused TPM2_CreatePrimary: TPM_RC_FAILURE (0x101)";
    assert_eq!(h.wrap(&[7; 32]).unwrap_err(), Unopened::Now(failure.into()));
    assert!(lines.lock().unwrap().is_empty(), "no word of a file");
    let kept = br#"{"tpm":{"root":"AAsB","password":"AQ==","public":"AQ==","private":"AQ=="}}"#;
    let kept = Wrapped { by: "tpm".into(), key: kept.to_vec() };
    assert_eq!(now(&h, &kept), failure);
}

#[test]
fn a_sealed_key_that_does_not_read_is_damaged() {
    let (h, _) = hardware(none());
    for key in [&b"{"[..], br#"{"tpm":"BwcH"}"#, br#"{"tpm":{"root":"AAsB"}}"#, br#"{"other":{}}"#] {
        assert!(damaged(&h, &Wrapped { by: "tpm".into(), key: key.to_vec() }).starts_with("the sealed key: "));
    }
}

/// Time Machine's own tool says that the folder stays out of its backups.
#[cfg(target_os = "macos")]
#[test]
fn time_machine_leaves_the_folder_out() {
    let dir = std::env::temp_dir().join(format!("cbb-backup-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    leave_out_of_backups(&dir).unwrap();
    let out = std::process::Command::new("/usr/bin/xattr")
        .args(["-px", "com.apple.metadata:com_apple_backup_excludeItem"])
        .arg(&dir)
        .output()
        .unwrap();
    let says = std::process::Command::new("/usr/bin/tmutil").arg("isexcluded").arg(&dir).output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&says.stdout).contains("[Excluded]"), "{says:?}");
}

/// A release keeps its keys in the hardware whatever the variable says, and
/// tells the log so.
#[test]
fn only_a_debug_build_turns_the_hardware_off() {
    let lines = Arc::new(Mutex::new(Vec::<String>::new()));
    let l = lines.clone();
    let log: Log = Arc::new(move |s| l.lock().unwrap().push(s.into()));
    let off = |value: Option<&str>, obeys| turned_off(value.map(std::ffi::OsStr::new), obeys, &log);
    assert!(off(Some("off"), true));
    assert!(!off(Some("on"), true) && !off(None, true) && !off(None, false) && !off(Some("on"), false));
    assert!(lines.lock().unwrap().is_empty());
    assert!(!off(Some("off"), false));
    let lines = lines.lock().unwrap();
    assert!(lines.len() == 1 && lines[0].starts_with("cbb: CBB_TPM=off is ignored\n"), "{lines:?}");
    assert_eq!(OBEYS, cfg!(debug_assertions) || cfg!(any(feature = "testhooks", feature = "benchtime")));
}
