// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Where a computer keeps the key of its group's records: under a key of a
//! Mac's Secure Enclave (sekey.rs) or of the TPM, through cbb-helper
//! (helper.rs), else in a file that only the service and the system's
//! administrator read. It also tells the system to leave the records out of
//! its backups.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use cbb_core::bytes::b64;
use cbb_engine::cpb::disk::{Vault, Wrapped};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::control::Header;
use crate::helper::Helper;
use crate::sekey::{self, Enclave};

/// The answer may wait for the first start of the helper, and for a TPM that
/// is slow.
const PATIENCE: Duration = Duration::from_secs(60);

/// `off` keeps a new key in a file, not in the hardware.
const HARDWARE_ENV: &str = "CBB_TPM";

/// A secret of the helper's operations `seal` and `unseal`, or what the
/// hardware sealed it in (Go's helper.Sealed), as `key.json` keeps it.
#[derive(Default, Serialize, Deserialize)]
struct Sealed {
    #[serde(default, with = "b64", skip_serializing_if = "Vec::is_empty")]
    secret: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tpm: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    se: Option<serde_json::Value>,
    /// Why the TPM sealed nothing: the case (Go's group.TPMOff and the ones
    /// after it), and what failed.
    #[serde(default, skip_serializing)]
    reason: String,
    #[serde(default, skip_serializing)]
    why: String,
}

/// The hardware of this computer.
pub struct Hardware {
    /// A Mac's Secure Enclave, which cbb uses itself.
    pub enclave: Option<Enclave>,
    /// Whether a new key goes into a file all the same. The helper reads
    /// this for the TPM itself.
    pub off: bool,
    pub helper: Option<Arc<Helper>>,
    pub log: Arc<dyn Fn(&str) + Send + Sync>,
}

impl Hardware {
    pub fn here(helper: Option<Arc<Helper>>, log: Arc<dyn Fn(&str) + Send + Sync>) -> Hardware {
        let off = std::env::var_os(HARDWARE_ENV).is_some_and(|v| v == "off");
        Hardware { enclave: sekey::HERE, off, helper, log }
    }

    fn ask(&self, op: &str, helper: &Helper, sealed: &Sealed) -> Result<Sealed, String> {
        let payload = serde_json::to_vec(sealed).map_err(|e| e.to_string())?;
        let header = Header { op: op.into(), ..Default::default() };
        let answer = helper.call(header, payload, PATIENCE).map_err(|e| e.for_log())?;
        let answer = Zeroizing::new(answer.payload);
        serde_json::from_slice(&answer).map_err(|e| format!("the helper's answer to {op}: {e}"))
    }
}

impl Vault for Hardware {
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, String> {
        let in_file = |why: &str| {
            let why = if why.is_empty() { "this computer has no TPM or Secure Enclave" } else { why };
            (self.log)(&cbb_core::said!("cbb: the key of the group's records lies in a file: {}", why));
            Ok(None)
        };
        if let Some(enclave) = &self.enclave {
            if self.off {
                return in_file("CBB_TPM=off");
            }
            // An enclave that fails is an error, as a helper that does not
            // answer: the key goes into a file only where there is none.
            let Some(sealed) = (enclave.seal)(key).map_err(|e| e.for_log())? else { return in_file("") };
            let sealed = serde_json::from_slice(&sealed).map_err(|e| format!("what the Secure Enclave sealed: {e}"))?;
            let kept = Sealed { se: Some(sealed), ..Default::default() };
            let key = serde_json::to_vec(&kept).map_err(|e| e.to_string())?;
            return Ok(Some(Wrapped { by: "secure-enclave".into(), key }));
        }
        let Some(helper) = &self.helper else { return in_file("there is no cbb-helper") };
        // A helper that does not answer and a TPM that fails are errors: the
        // key never goes into a file because of one.
        let sealed = self.ask("seal", helper, &Sealed { secret: key.to_vec(), ..Default::default() })?;
        if sealed.tpm.is_none() {
            return match sealed.reason.as_str() {
                "off" | "none" | "denied" => in_file(&sealed.why),
                _ if sealed.why.is_empty() => Err("the helper sealed nothing and gave no reason".into()),
                _ => Err(sealed.why),
            };
        }
        let kept = Sealed { secret: Vec::new(), ..sealed };
        let key = serde_json::to_vec(&kept).map_err(|e| e.to_string())?;
        Ok(Some(Wrapped { by: "tpm".into(), key }))
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, String> {
        let kept: Sealed = serde_json::from_slice(&wrapped.key).map_err(|e| format!("the sealed key: {e}"))?;
        if let Some(sealed) = &kept.se {
            let enclave = self.enclave.ok_or("the Secure Enclave of a Mac sealed the key, and this is no Mac")?;
            let sealed = serde_json::to_vec(sealed).map_err(|e| e.to_string())?;
            return (enclave.unseal)(&sealed).map(Zeroizing::new).map_err(|e| e.for_log());
        }
        let helper = self.helper.as_ref().ok_or("there is no cbb-helper to ask")?;
        self.ask("unseal", helper, &kept).map(|s| Zeroizing::new(s.secret))
    }
}

/// Has the system leave `folder` out of its backups: a device that goes on
/// from older records looks to its group like a copied key. Time Machine
/// reads an attribute of the folder; the other systems have no such mark
/// (docs/bus.md, "Records on a disk").
#[cfg(target_os = "macos")]
pub fn leave_out_of_backups(folder: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    /// The property list Time Machine's own `tmutil addexclusion` writes:
    /// the string com.apple.backupd.
    const EXCLUDED: &[u8] = b"bplist00_\x10\x11com.apple.backupd\x08\
        \x00\x00\x00\x00\x00\x00\x01\x01\x00\x00\x00\x00\x00\x00\x00\x01\
        \x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x1c";
    const NAME: &std::ffi::CStr = c"com.apple.metadata:com_apple_backup_excludeItem";
    let path = std::ffi::CString::new(folder.as_os_str().as_bytes())?;
    // SAFETY: both strings end with a zero byte, and the value is as long as
    // it says.
    let set = unsafe { libc::setxattr(path.as_ptr(), NAME.as_ptr(), EXCLUDED.as_ptr().cast(), EXCLUDED.len(), 0, 0) };
    if set == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

#[cfg(not(target_os = "macos"))]
pub fn leave_out_of_backups(_: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(all(test, unix))]
mod tests;
