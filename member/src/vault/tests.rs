// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::sync::Mutex;

use super::*;
use crate::helper::tests::fake;

type Lines = Arc<Mutex<Vec<String>>>;

fn hardware(helper: Option<Helper>) -> (Hardware, Lines) {
    let lines = Lines::default();
    let l = lines.clone();
    let log = Arc::new(move |s: &str| l.lock().unwrap().push(s.into()));
    (Hardware { enclave: None, off: false, helper: helper.map(Arc::new), log }, lines)
}

/// A Mac whose enclave is a key of the tests.
fn mac() -> (Hardware, Lines) {
    let (h, lines) = hardware(None);
    (Hardware { enclave: Some(crate::sekey::tests::SOFT), ..h }, lines)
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
    assert!(h.unwrap(&other).unwrap_err().contains("unknown version"));
    let (pc, _) = hardware(Some(fake(Lines::default())));
    assert!(pc.unwrap(&w).unwrap_err().contains("this is no Mac"));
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
    assert!(lines[0].ends_with("lies in a file: CBB_TPM=off"));
    assert!(lines[1].ends_with("lies in a file: this computer has no TPM or Secure Enclave"), "{lines:?}");
}

#[test]
fn an_enclave_that_fails_never_puts_the_key_into_a_file() {
    let (h, lines) = mac();
    let broken = Enclave {
        seal: |_| Err(crate::error::Error::msg("the Secure Enclave: making the key")),
        ..crate::sekey::tests::SOFT
    };
    let h = Hardware { enclave: Some(broken), ..h };
    assert!(h.wrap(&[7; 32]).unwrap_err().contains("making the key"));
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

#[test]
fn the_tpm_keeps_the_key_and_gives_it_back() {
    let (h, lines) = hardware(Some(fake(Lines::default())));
    let w = h.wrap(&[7; 32]).unwrap().unwrap();
    assert_eq!(w.by, "tpm");
    assert!(!String::from_utf8(w.key.clone()).unwrap().contains("secret"), "the key goes nowhere beside its seal");
    assert_eq!(h.unwrap(&w).unwrap().as_slice(), [7; 32]);
    assert!(lines.lock().unwrap().is_empty(), "nothing to say");
}

#[test]
fn a_computer_without_hardware_keeps_the_key_in_a_file_and_says_why() {
    let (h, lines) = hardware(None);
    assert_eq!(h.wrap(&[7; 32]).unwrap(), None);
    // The fake helper has no TPM for the byte 0, and no right to it for 1.
    let (f, said) = hardware(Some(fake(Lines::default())));
    assert_eq!(f.wrap(&[0]).unwrap(), None);
    assert_eq!(f.wrap(&[1]).unwrap(), None);
    assert!(lines.lock().unwrap()[0].ends_with("lies in a file: there is no cbb-helper"));
    let said = said.lock().unwrap();
    assert!(said[0].ends_with("lies in a file: this computer has no TPM or Secure Enclave"), "{said:?}");
    assert!(said[1].ends_with("lies in a file: the TPM: permission denied"), "{said:?}");
}

#[test]
fn a_tpm_that_fails_never_puts_the_key_into_a_file() {
    let (h, lines) = hardware(Some(fake(Lines::default())));
    assert_eq!(h.wrap(&[2]).unwrap_err(), "the TPM: gone");
    assert!(h.wrap(&[3]).unwrap_err().contains("gave no reason"));
    assert!(lines.lock().unwrap().is_empty(), "no word of a file");
}

#[test]
fn a_helper_that_does_not_run_never_puts_the_key_into_a_file() {
    let log: Arc<dyn Fn(&str) + Send + Sync> = Arc::new(|_| {});
    let (h, lines) = hardware(Some(Helper::new(Path::new("/nonexistent/cbb-helper"), log)));
    assert!(!h.wrap(&[7; 32]).unwrap_err().is_empty());
    assert!(lines.lock().unwrap().is_empty());
    let kept = Wrapped { by: "tpm".into(), key: br#"{"tpm":"BwcH"}"#.to_vec() };
    assert!(!h.unwrap(&kept).unwrap_err().is_empty());
    let (none, _) = hardware(None);
    assert!(none.unwrap(&kept).unwrap_err().contains("no cbb-helper"));
    let (f, _) = hardware(Some(fake(Lines::default())));
    assert!(f.unwrap(&Wrapped { by: "tpm".into(), key: b"{".to_vec() }).unwrap_err().contains("the sealed key"));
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
