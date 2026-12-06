// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The group's records v3 in the state directory: the set file
//! (`cbb_core::setfile`) in group.cbor, pinned and marked under the
//! device's local key, which local.json keeps sealed by the hardware where
//! it can be (as seal.json keeps the secret for sealed messages), or, in an
//! app, wrapped by the key the app keeps in its system's key store
//! ([`wrap_local`]), so that the folder alone opens nothing. A state
//! directory of a group made before 0.6 moves aside to before-0.6 first
//! ([`leave_group_before_0_6`]): 0.6 reads no older group, and such a group
//! is made again.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use cbb_core::records::RecordSet;
use cbb_core::setfile;
use serde::{Deserialize, Serialize};

use crate::error::{Context, Error, Result};
use crate::files;

/// The set file in the state directory.
pub const FILE_NAME: &str = "group.cbor";

/// The file that keeps the device's local key, which marks the records the
/// device checked and pins the group's keys (docs/core-api.md, "The group
/// (records v3)").
pub const LOCAL_FILE: &str = "local.json";

/// Where a group made before 0.6 goes, in the state directory.
pub const OLD_GROUP_DIR: &str = "before-0.6";

/// The files of a group made before 0.6, as its member wrote them: the
/// identity and the records first among those whose presence says so.
const OLD_GROUP_FILES: [&str; 7] = [
    "identity.json",
    "credentials.json",
    "server-keys.json",
    "seal.json",
    "signed.json",
    "tunnel.json",
    "records.json",
];

#[derive(Serialize, Deserialize)]
struct LocalFile {
    v: i64,
    #[serde(flatten)]
    sealed: crate::keys::Sealed,
    /// The secret is wrapped by the app's key ([`wrap_local`]): a nonce and
    /// the AES-256-GCM box of the key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    app: bool,
}

/// The keys apps keep in their systems' key stores, by the folder whose
/// local key each wraps.
static APP_KEYS: Mutex<Option<HashMap<PathBuf, cbb_core::secret::Zeroizing<[u8; 32]>>>> = Mutex::new(None);

/// What local.json's wrapped key is bound to.
const WRAP_AAD: &[u8] = b"cbb local key v1";

/// Has dir's local key wrapped by key, which an app keeps in its system's
/// key store for this device only (the iPhone's keychain, Android's
/// Keystore), so that the folder alone, as a backup carries it, opens
/// nothing (docs/cryptography.md, "Keys"). A local key the file keeps in
/// the clear is wrapped at its next read; one the hardware sealed stays so.
pub fn wrap_local(dir: &Path, key: [u8; 32]) {
    APP_KEYS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(HashMap::new)
        .insert(dir.to_path_buf(), cbb_core::secret::Zeroizing::new(key));
}

fn app_key(dir: &Path) -> Option<cbb_core::secret::Zeroizing<[u8; 32]>> {
    APP_KEYS.lock().unwrap_or_else(PoisonError::into_inner).as_ref()?.get(dir).cloned()
}

fn wrap(app: &[u8; 32], key: &[u8; 32]) -> Result<Vec<u8>> {
    use aes_gcm::aead::{Aead, KeyInit, Payload};
    let mut nonce = [0u8; 12];
    getrandom::fill(&mut nonce)
        .map_err(|_| Error::msg(cbb_core::en!("cannot wrap the local key: the system has no randomness")))?;
    let boxed = aes_gcm::Aes256Gcm::new(app.into())
        .encrypt(&nonce.into(), Payload { msg: key, aad: WRAP_AAD })
        .map_err(|_| Error::msg(cbb_core::en!("cannot wrap the local key")))?;
    Ok([nonce.as_slice(), &boxed].concat())
}

fn unwrap_key(app: &[u8; 32], wrapped: &[u8]) -> Option<cbb_core::secret::Zeroizing<Vec<u8>>> {
    use aes_gcm::aead::{Aead, KeyInit, Payload};
    let (nonce, boxed) = wrapped.split_at_checked(12)?;
    let nonce: [u8; 12] = nonce.try_into().ok()?;
    aes_gcm::Aes256Gcm::new(app.into())
        .decrypt(&nonce.into(), Payload { msg: boxed, aad: WRAP_AAD })
        .ok()
        .map(cbb_core::secret::Zeroizing::new)
}

/// Writes local.json holding key: sealed by the hardware where it can be,
/// else wrapped by the app's key, else in the clear.
fn write_local(path: &Path, key: &[u8; 32], app: Option<&[u8; 32]>) -> Result<()> {
    let f = match app {
        Some(app) => {
            LocalFile { v: 1, sealed: crate::keys::Sealed { secret: wrap(app, key)?, ..Default::default() }, app: true }
        }
        None => {
            // A helper that fails leaves the key in the file, as a device
            // with no hardware keeps it.
            let sealed = match crate::keys::seal(key) {
                Ok(s) => s,
                Err(e) => {
                    crate::service::log_line(&cbb_core::said!("cbb: the local key stays in a file: {}", e.for_log()));
                    None
                }
            }
            .unwrap_or_else(|| crate::keys::Sealed { secret: key.to_vec(), ..Default::default() });
            LocalFile { v: 1, sealed, app: false }
        }
    };
    let data = cbb_core::secret::Zeroizing::new(
        serde_json::to_vec_pretty(&f).context(cbb_core::en!("cannot encode the local key"))?,
    );
    files::write_atomic(path, &data, 0o600)
}

/// Reads the device's local key from dir/local.json, making it on first
/// use.
pub fn local_key(dir: &Path) -> Result<[u8; 32]> {
    let path = dir.join(LOCAL_FILE);
    let app = app_key(dir);
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let mut key = [0u8; 32];
            getrandom::fill(&mut key)
                .map_err(|_| Error::msg(cbb_core::en!("cannot make the local key: the system has no randomness")))?;
            write_local(&path, &key, app.as_deref())?;
            return Ok(key);
        }
        Err(e) => return Err(Error::with(cbb_core::en!("cannot read {}", path.display()), e)),
    };
    let mut f: LocalFile = serde_json::from_slice(&data).context(cbb_core::en!("{} is damaged", path.display()))?;
    if f.v != 1 {
        return Err(Error::msg(cbb_core::en!("{} is of unknown version {}", path.display(), f.v)));
    }
    let secret = if f.app {
        let Some(app) = app.as_deref() else {
            return Err(Error::msg(cbb_core::en!(
                "{} is wrapped by the app's key, which the app did not give",
                path.display()
            )));
        };
        unwrap_key(app, &f.sealed.secret).ok_or_else(|| {
            Error::msg(cbb_core::en!("{} does not open with the app's key: the key store lost it", path.display()))
        })?
    } else if f.sealed.is_sealed() {
        cbb_core::secret::Zeroizing::new(
            crate::keys::unseal(&f.sealed).map_err(|e| e.context(path.display().to_string()))?,
        )
    } else {
        cbb_core::secret::Zeroizing::new(std::mem::take(&mut f.sealed.secret))
    };
    let key: [u8; 32] = secret
        .as_slice()
        .try_into()
        .map_err(|_| Error::msg(cbb_core::en!("{} is damaged: the key is not 32 bytes", path.display())))?;
    // A key in the clear, from before the app gave its key, is wrapped now.
    if let (false, false, Some(app)) = (f.app, f.sealed.is_sealed(), app.as_deref()) {
        write_local(&path, &key, Some(app))?;
    }
    Ok(key)
}

/// The group's set from dir/group.cbor, its records' marks and its pin
/// checked under local; None when the device is in no group.
pub fn load(dir: &Path, local: &[u8; 32]) -> Result<Option<RecordSet>> {
    let path = dir.join(FILE_NAME);
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Error::with(cbb_core::en!("cannot read {}", path.display()), e)),
    };
    setfile::load(&data, Some(local)).map(Some).map_err(|e| e.context(cbb_core::en!("cannot read {}", path.display())))
}

/// Writes the set to dir/group.cbor in one step, marked and pinned under
/// local.
pub fn save(dir: &Path, set: &RecordSet, local: &[u8; 32]) -> Result<()> {
    files::write_atomic(&dir.join(FILE_NAME), &setfile::save(set, Some(local)), 0o600)
}

/// Moves a group made before 0.6 out of the state directory, so the device
/// starts in no group: 0.6 reads only records v3, with no migration, so
/// such a group is made again. The records go last, so that a start cut
/// short moves the rest at the next one; the device's settings stay.
/// Whether a group moved.
pub fn leave_group_before_0_6(dir: &Path) -> Result<bool> {
    if !OLD_GROUP_FILES.iter().any(|n| dir.join(n).exists()) {
        return Ok(false);
    }
    let to = dir.join(OLD_GROUP_DIR);
    std::fs::create_dir_all(&to).context(cbb_core::en!("cannot create {}", to.display()))?;
    for name in OLD_GROUP_FILES {
        match std::fs::rename(dir.join(name), to.join(name)) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(Error::with(cbb_core::en!("cannot move {}", dir.join(name).display()), e)),
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("cbb-set-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An empty set of a group whose keys are made from fixed bytes.
    fn empty() -> RecordSet {
        use cbb_core::records::{Key, Recovery, key::ALG_SLH_DSA, pq};
        let point = |k: &p256::SecretKey| {
            p256::ecdsa::SigningKey::from(k).verifying_key().to_sec1_point(false).as_bytes().to_vec()
        };
        let (k1, k2) = pq::recovery_keys(&[1; 32]).unwrap();
        let root = p256::SecretKey::from_slice(&[2; 32]).unwrap();
        let recovery = Recovery::new(Key::es256(point(&k1)), Key::new(ALG_SLH_DSA, k2.public())).unwrap();
        RecordSet::new(Key::es256(point(&root)), recovery)
    }

    #[test]
    fn the_local_key_is_made_once_and_kept() {
        let dir = temp("local");
        let a = local_key(&dir).unwrap();
        assert_eq!(local_key(&dir).unwrap(), a);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(dir.join(LOCAL_FILE)).unwrap().permissions().mode() & 0o777, 0o600);
        }
        std::fs::write(dir.join(LOCAL_FILE), br#"{"v":1,"secret":"AAAA"}"#).unwrap();
        assert!(local_key(&dir).is_err());
        std::fs::write(dir.join(LOCAL_FILE), br#"{"v":2,"secret":"AAAA"}"#).unwrap();
        assert!(local_key(&dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_apps_key_wraps_the_local_key() {
        let dir = temp("wrapped");
        // A key in the clear, as an app before its key store kept one.
        let clear = local_key(&dir).unwrap();
        let app = [7u8; 32];
        wrap_local(&dir, app);
        assert_eq!(local_key(&dir).unwrap(), clear);
        let text = std::fs::read_to_string(dir.join(LOCAL_FILE)).unwrap();
        let f: LocalFile = serde_json::from_str(&text).unwrap();
        assert!(f.app, "{text}");
        assert!(!f.sealed.secret.windows(32).any(|w| w == clear), "the key is no longer in the file");
        assert_eq!(local_key(&dir).unwrap(), clear);
        // Without the app's key, or with another, the folder opens nothing.
        wrap_local(&dir, [8u8; 32]);
        assert!(local_key(&dir).is_err());
        APP_KEYS.lock().unwrap().as_mut().unwrap().remove(&dir);
        assert!(local_key(&dir).unwrap_err().to_string().contains("did not give"));
        // A new folder's key is wrapped from the start.
        let fresh = temp("wrapped-new");
        wrap_local(&fresh, app);
        let k = local_key(&fresh).unwrap();
        let f: LocalFile = serde_json::from_slice(&std::fs::read(fresh.join(LOCAL_FILE)).unwrap()).unwrap();
        assert!(f.app && f.sealed.secret.len() == 12 + 32 + 16);
        assert_eq!(local_key(&fresh).unwrap(), k);
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::remove_dir_all(&fresh).unwrap();
    }

    #[test]
    fn a_set_is_saved_and_read_back_under_its_local_key() {
        let dir = temp("file");
        let local = local_key(&dir).unwrap();
        assert!(load(&dir, &local).unwrap().is_none());
        let set = empty();
        save(&dir, &set, &local).unwrap();
        let back = load(&dir, &local).unwrap().unwrap();
        assert_eq!(back.digest(), set.digest());
        assert_eq!(back.root(), set.root());
        // Under another local key the pin does not hold: refused whole.
        assert!(load(&dir, &cbb_core::bytes::sha256(b"another local key")).is_err());
        std::fs::write(dir.join(FILE_NAME), b"not cbor").unwrap();
        assert!(load(&dir, &local).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_group_before_0_6_moves_aside() {
        let dir = temp("old");
        assert!(!leave_group_before_0_6(&dir).unwrap());
        std::fs::write(dir.join("identity.json"), b"{}").unwrap();
        std::fs::write(dir.join("records.json"), br#"{"v":2,"records":[]}"#).unwrap();
        std::fs::write(dir.join("seal.json"), b"{}").unwrap();
        std::fs::write(dir.join("sync.json"), br#"{"off":true}"#).unwrap();
        assert!(leave_group_before_0_6(&dir).unwrap());
        for name in ["identity.json", "records.json", "seal.json"] {
            assert!(!dir.join(name).exists(), "{name} stayed");
            assert!(dir.join(OLD_GROUP_DIR).join(name).exists(), "{name} did not move");
        }
        assert!(dir.join("sync.json").exists());
        assert!(!leave_group_before_0_6(&dir).unwrap());
        // A start cut short after the identity moved: the records follow.
        std::fs::write(dir.join("records.json"), b"[]").unwrap();
        assert!(leave_group_before_0_6(&dir).unwrap());
        assert!(!dir.join("records.json").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
