// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Where a computer keeps the key of its group's records: under a key of a
//! Mac's Secure Enclave (sekey.rs) or of the TPM (tpm.rs), else in a file
//! that only the service and the system's administrator read. It also tells
//! the system to leave the records out of its backups.

use std::path::Path;

use cbb_engine::cpb::disk::{Unopened, Vault, Wrapped};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::sekey::{self, Enclave};
use crate::tpm::{self, Log, Tpm, Unsealed};

/// `off` keeps a new key in a file, not in the hardware. Only a build for
/// development or for tests obeys it ([`OBEYS`]): a release keeps its keys in
/// the hardware wherever there is any.
const HARDWARE_ENV: &str = "CBB_TPM";
const OBEYS: bool = cfg!(debug_assertions) || crate::testbuild::HOOKS;

/// Whether a new key goes into a file for the value of [`HARDWARE_ENV`], in a
/// build that `obeys` it or not.
fn turned_off(value: Option<&std::ffi::OsStr>, obeys: bool, log: &Log) -> bool {
    let off = value.is_some_and(|v| v == "off");
    if off && !obeys {
        log(&cbb_core::said!(
            "cbb: {}=off is ignored\n  details: only a debug build keeps a new key in a file where there is hardware for it",
            HARDWARE_ENV
        ));
    }
    off && obeys
}

/// The key as the hardware sealed it, in `key.json`.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Sealed {
    Tpm(tpm::Kept),
    /// What sekey.rs made.
    Se(serde_json::Value),
}

/// The hardware of this computer.
pub struct Hardware {
    /// A Mac's Secure Enclave.
    pub enclave: Option<Enclave>,
    pub tpm: Tpm,
    /// Whether a new key goes into a file all the same.
    pub off: bool,
    pub log: Log,
}

impl Hardware {
    pub fn here(log: Log) -> Hardware {
        let off = turned_off(std::env::var_os(HARDWARE_ENV).as_deref(), OBEYS, &log);
        Hardware { enclave: sekey::HERE, tpm: Tpm::here(log.clone()), off, log }
    }

    /// Seals the key: with what, in a word for the log. Hardware that is
    /// there and fails is an error. The key goes into a file only where there
    /// is none that this program may use; the answer says why.
    fn seal(&self, key: &[u8]) -> Result<Result<(&'static str, Sealed), String>, String> {
        if self.off {
            return Ok(Err(format!("{HARDWARE_ENV}=off")));
        }
        if let Some(enclave) = &self.enclave {
            let Some(sealed) = (enclave.seal)(key).map_err(|e| e.for_log())? else {
                return Ok(Err("this Mac has no Secure Enclave".into()));
            };
            let sealed = serde_json::from_slice(&sealed).map_err(|e| format!("what the Secure Enclave sealed: {e}"))?;
            return Ok(Ok(("secure-enclave", Sealed::Se(sealed))));
        }
        match self.tpm.seal(key) {
            Ok(sealed) => Ok(Ok(("tpm", Sealed::Tpm(sealed)))),
            Err(Unsealed::NoWay(why)) => Ok(Err(format!("no TPM to use: {why}"))),
            Err(Unsealed::Failed(why)) => Err(why),
        }
    }
}

impl Vault for Hardware {
    fn wrap(&self, key: &[u8]) -> Result<Option<Wrapped>, Unopened> {
        match self.seal(key)? {
            Ok((by, sealed)) => {
                let key = serde_json::to_vec(&sealed).map_err(|e| e.to_string())?;
                Ok(Some(Wrapped { by: by.into(), key }))
            }
            Err(why) => {
                (self.log)(&cbb_core::said!("cbb: this computer keeps a key of the group in a file: {}", why));
                Ok(None)
            }
        }
    }

    fn unwrap(&self, wrapped: &Wrapped) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        let sealed = serde_json::from_slice(&wrapped.key);
        match sealed.map_err(|e| Unopened::Damaged(format!("the sealed key: {e}")))? {
            Sealed::Se(sealed) => {
                let enclave = self.enclave.as_ref();
                let enclave = enclave.ok_or("the Secure Enclave of a Mac sealed the key, and this is no Mac")?;
                let sealed = serde_json::to_vec(&sealed).map_err(|e| e.to_string())?;
                (enclave.unseal)(&sealed).map(Zeroizing::new)
            }
            Sealed::Tpm(kept) => self.tpm.unseal(kept),
        }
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
