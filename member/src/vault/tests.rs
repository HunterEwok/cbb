// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

use std::sync::Mutex;

use super::*;
use crate::helper::tests::fake;

type Lines = Arc<Mutex<Vec<String>>>;

fn hardware(helper: Option<Helper>) -> (Hardware, Lines) {
    let lines = Lines::default();
    let l = lines.clone();
    (Hardware { helper: helper.map(Arc::new), log: Arc::new(move |s| l.lock().unwrap().push(s.into())) }, lines)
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
    // The fake TPM seals no single zero byte.
    let (f, said) = hardware(Some(fake(Lines::default())));
    assert_eq!(f.wrap(&[0]).unwrap(), None);
    assert!(lines.lock().unwrap()[0].ends_with("lies in a file: there is no cbb-helper"));
    assert!(said.lock().unwrap()[0].ends_with("lies in a file: the TPM: gone"));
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
