// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Device keys that the machine's hardware holds, the TPM or a Mac's Secure
//! Enclave: the key never leaves the hardware, and the identity file keeps
//! the blob that loads it. A Mac's enclave cbb uses itself (sekey.rs); the
//! TPM through cbb-helper (docs/design.md, "The service and its helper"),
//! which makes the keys, loads them and signs with them.

use std::sync::Arc;
use std::time::Duration;

use cbb_core::bytes::b64;
use serde::{Deserialize, Serialize};

use crate::control::Header;
use crate::error::{Context, Error, Result};
use crate::helper::Helper;
use crate::identity::{ExternalKey, HeldKey};

/// How long the helper may take for a key: a TPM is slow, and the first
/// use loads the key.
const KEY_TIME: Duration = Duration::from_secs(30);

/// What the helper answers about a key, and what it takes to name one, as
/// the identity file keeps it.
#[derive(Serialize, Deserialize, Default)]
struct Wire {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key_tpm: Option<serde_json::Value>,
    #[serde(with = "b64::opt", default, skip_serializing_if = "Option::is_none")]
    key_se: Option<Vec<u8>>,
    #[serde(with = "b64::opt", default, skip_serializing_if = "Option::is_none")]
    public: Option<Vec<u8>>,
    #[serde(with = "b64::opt", default, skip_serializing_if = "Option::is_none")]
    digest: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    why: String,
}

impl Wire {
    fn of(held: &HeldKey) -> Wire {
        match held {
            HeldKey::Tpm(b) => Wire { key_tpm: Some(b.clone()), ..Wire::default() },
            HeldKey::SecureEnclave(b) => Wire { key_se: Some(b.clone()), ..Wire::default() },
        }
    }

    fn held(&self) -> Result<Option<HeldKey>> {
        Ok(match (&self.key_tpm, &self.key_se) {
            (Some(b), None) => Some(HeldKey::Tpm(b.clone())),
            (None, Some(b)) => Some(HeldKey::SecureEnclave(b.clone())),
            (None, None) => None,
            _ => return Err(Error::msg(cbb_core::en!("the helper named a key in two places"))),
        })
    }
}

fn call(helper: &Helper, op: &str, req: &Wire) -> Result<Wire> {
    let payload = serde_json::to_vec(req).context(cbb_core::en!("cannot encode a key request"))?;
    let ans = helper.call(Header { op: op.into(), ..Default::default() }, payload, KEY_TIME)?;
    serde_json::from_slice(&ans.payload).context(cbb_core::en!("the helper's answer about a key is not understood"))
}

/// A secret sealed by the TPM or the Secure Enclave, as Go's state files
/// keep it (keyseal.Blob): the blob in tpm or se, or the secret itself
/// where secrets stay in files.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
pub struct Sealed {
    #[serde(with = "b64", default, skip_serializing_if = "Vec::is_empty")]
    pub secret: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tpm: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub se: Option<serde_json::Value>,
}

/// Never the secret itself, should a Sealed be printed.
impl std::fmt::Debug for Sealed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sealed")
            .field("secret", &format_args!("<{} bytes>", self.secret.len()))
            .field("tpm", &self.tpm.is_some())
            .field("se", &self.se.is_some())
            .finish()
    }
}

impl Sealed {
    /// Whether the hardware holds the secret.
    pub fn is_sealed(&self) -> bool {
        self.tpm.is_some() || self.se.is_some()
    }
}

/// Seals secret with the device's hardware through cbb-helper, as Go's
/// group.Sealer; None where secrets stay in files: no helper beside cbb,
/// or no TPM or Secure Enclave that seals.
pub fn seal(secret: &[u8]) -> Result<Option<Sealed>> {
    #[cfg(test)]
    if FILES_ONLY.with(std::cell::Cell::get) {
        return Ok(None);
    }
    #[cfg(target_os = "macos")]
    {
        // As Go's group.Sealer: CBB_TPM=off keeps secrets in files, and an
        // enclave that cannot seal does too.
        if tpm_off() || !crate::sekey::available() {
            return Ok(None);
        }
        return Ok(crate::sekey::seal(secret)
            .ok()
            .map(|b| Sealed { se: Some(serde_json::Value::String(b64_std(&b))), ..Sealed::default() }));
    }
    #[allow(unreachable_code)]
    seal_by(crate::helper::shared(), secret)
}

/// Seals secret through helper, if there is one.
fn seal_by(helper: Option<Arc<Helper>>, secret: &[u8]) -> Result<Option<Sealed>> {
    let Some(helper) = helper else { return Ok(None) };
    let req = Sealed { secret: secret.to_vec(), ..Sealed::default() };
    let payload = serde_json::to_vec(&req).context(cbb_core::en!("cannot encode a sealing request"))?;
    let ans = helper.call(Header { op: "seal".into(), ..Default::default() }, payload, KEY_TIME)?;
    let b: Sealed =
        serde_json::from_slice(&ans.payload).context(cbb_core::en!("the helper's sealed secret is not understood"))?;
    Ok(b.is_sealed().then_some(Sealed { secret: Vec::new(), ..b }))
}

/// Opens what seal sealed, through cbb-helper.
pub fn unseal(b: &Sealed) -> Result<Vec<u8>> {
    unseal_by(b, crate::helper::shared)
}

/// Opens what seal sealed: a Mac's enclave itself, the TPM through the
/// helper that helper gives.
fn unseal_by(b: &Sealed, helper: impl FnOnce() -> Option<Arc<Helper>>) -> Result<Vec<u8>> {
    if let Some(se) = &b.se {
        let raw = se
            .as_str()
            .and_then(base64_decode)
            .ok_or_else(|| Error::msg(cbb_core::en!("the secret the Secure Enclave sealed is not understood")))?;
        #[cfg(target_os = "macos")]
        return crate::sekey::unseal(&raw);
        #[cfg(not(target_os = "macos"))]
        {
            let _ = raw;
            return Err(Error::msg(cbb_core::en!(
                "the secret is sealed by a Mac's Secure Enclave; was the state copied from a Mac?"
            )));
        }
    }
    let helper = helper().ok_or_else(|| {
        Error::msg(cbb_core::en!("the key is sealed by the TPM or the Secure Enclave, which cbb opens only through cbb-helper, and there is no cbb-helper beside cbb"))
    })?;
    let req = Sealed { secret: Vec::new(), ..b.clone() };
    let payload = serde_json::to_vec(&req).context(cbb_core::en!("cannot encode an unsealing request"))?;
    let ans = helper.call(Header { op: "unseal".into(), ..Default::default() }, payload, KEY_TIME)?;
    let open: Sealed = serde_json::from_slice(&ans.payload)
        .context(cbb_core::en!("the helper's unsealed secret is not understood"))?;
    if open.secret.is_empty() {
        return Err(Error::msg(cbb_core::en!("the helper unsealed no secret")));
    }
    Ok(open.secret)
}

/// A device key in the hardware, which the helper signs with.
pub struct HardwareKey {
    helper: Arc<Helper>,
    held: HeldKey,
    public: Vec<u8>,
}

impl HardwareKey {
    fn from(helper: Arc<Helper>, ans: Wire) -> Result<Option<HardwareKey>> {
        let Some(held) = ans.held()? else { return Ok(None) };
        let public = ans.public.unwrap_or_default();
        if public.len() != 65 || public[0] != 4 {
            return Err(Error::msg(cbb_core::en!("the helper's key is not a P-256 key")));
        }
        Ok(Some(HardwareKey { helper, held, public }))
    }
}

impl ExternalKey for HardwareKey {
    fn public(&self) -> Vec<u8> {
        self.public.clone()
    }

    fn sign_digest(&self, digest: &[u8; 32]) -> Result<Vec<u8>> {
        let req = Wire { digest: Some(digest.to_vec()), ..Wire::of(&self.held) };
        let payload = serde_json::to_vec(&req).context(cbb_core::en!("cannot encode a key request"))?;
        let ans = self.helper.call(Header { op: "key-sign".into(), ..Default::default() }, payload, KEY_TIME)?;
        Ok(ans.payload)
    }

    fn held(&self) -> Option<HeldKey> {
        Some(self.held.clone())
    }
}

/// A key in this Mac's Secure Enclave, which cbb signs with itself.
#[cfg(target_os = "macos")]
struct EnclaveKey(crate::sekey::Key);

#[cfg(target_os = "macos")]
impl ExternalKey for EnclaveKey {
    fn public(&self) -> Vec<u8> {
        self.0.public()
    }

    fn sign_digest(&self, digest: &[u8; 32]) -> Result<Vec<u8>> {
        self.0.sign_digest(digest)
    }

    fn held(&self) -> Option<HeldKey> {
        Some(HeldKey::SecureEnclave(self.0.blob()))
    }
}

#[cfg(test)]
thread_local! {
    static FILES_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Keeps the secrets this test thread seals in files, as on a device
/// without the hardware: for a test of the files' own form (the tunnel's).
#[cfg(all(test, feature = "tunnel"))]
pub fn files_only_on_this_thread() {
    FILES_ONLY.with(|f| f.set(true));
}

/// Whether CBB_TPM=off keeps new keys and secrets out of the hardware, as
/// Go's group.TPMEnv.
#[cfg(target_os = "macos")]
fn tpm_off() -> bool {
    std::env::var("CBB_TPM").is_ok_and(|v| v == "off")
}

#[cfg(target_os = "macos")]
fn b64_std(b: &[u8]) -> String {
    #[derive(Serialize)]
    struct W<'a>(#[serde(with = "b64")] &'a [u8]);
    serde_json::to_value(W(b)).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    #[derive(Deserialize)]
    struct W(#[serde(with = "b64")] Vec<u8>);
    serde_json::from_value::<W>(serde_json::Value::String(s.to_string())).ok().map(|w| w.0)
}

/// Opens the key the identity file keeps as held: a Mac's enclave key
/// itself, a TPM key through this process's helper.
pub fn open(held: &HeldKey) -> Result<Arc<dyn ExternalKey>> {
    open_by(held, crate::helper::shared)
}

/// Opens the key held: a Mac's enclave key itself, a TPM key through the
/// helper that helper gives.
fn open_by(held: &HeldKey, helper: impl FnOnce() -> Option<Arc<Helper>>) -> Result<Arc<dyn ExternalKey>> {
    if let HeldKey::SecureEnclave(blob) = held {
        #[cfg(target_os = "macos")]
        return Ok(Arc::new(EnclaveKey(
            crate::sekey::Key::load(blob).map_err(|e| e.context(cbb_core::en!("cannot open this device's key")))?,
        )));
        #[cfg(not(target_os = "macos"))]
        {
            let _ = blob;
            return Err(Error::msg(cbb_core::en!(
                "this device's key is in a Mac's Secure Enclave; was the identity copied from a Mac?"
            )));
        }
    }
    let helper = helper().ok_or_else(|| {
        Error::msg(cbb_core::en!("this device's key is in the TPM or the Secure Enclave, which only cbb-helper opens, and there is no cbb-helper beside cbb"))
    })?;
    let ans = call(&helper, "key-public", &Wire::of(held))
        .map_err(|e| e.context(cbb_core::en!("cannot open this device's key")))?;
    let key = HardwareKey::from(helper, ans)?
        .ok_or_else(|| Error::msg(cbb_core::en!("the helper did not open this device's key")))?;
    Ok(Arc::new(key))
}

/// Makes a new device key in the hardware, where there is a helper and the
/// machine has a TPM or a Secure Enclave it may use; None otherwise, with
/// why when something failed, and the key then goes into the identity file.
pub fn new_device_key() -> (Option<Arc<dyn ExternalKey>>, String) {
    // A Mac has no TPM: its enclave, if it has one, takes the key.
    #[cfg(target_os = "macos")]
    {
        if tpm_off() {
            return (None, "CBB_TPM is off".into());
        }
        if !crate::sekey::available() {
            return (None, String::new());
        }
        return match crate::sekey::Key::new() {
            Ok(k) => (Some(Arc::new(EnclaveKey(k))), String::new()),
            Err(e) => (None, e.for_log()),
        };
    }
    #[allow(unreachable_code)]
    new_key_by(crate::helper::shared())
}

/// Makes a new device key through helper, if there is one.
fn new_key_by(helper: Option<Arc<Helper>>) -> (Option<Arc<dyn ExternalKey>>, String) {
    let Some(helper) = helper else { return (None, String::new()) };
    match call(&helper, "key-new", &Wire::default()) {
        Ok(ans) => {
            let why = ans.why.clone();
            match HardwareKey::from(helper, ans) {
                Ok(Some(k)) => (Some(Arc::new(k)), String::new()),
                Ok(None) => (None, why),
                Err(e) => (None, e.for_log()),
            }
        }
        Err(e) => (None, e.for_log()),
    }
}

/// [`open`] through helper, for the tests of the code that keeps a key in
/// a TPM (which run where the helper's simulator does, on Unix).
#[cfg(all(test, unix))]
pub(crate) fn open_by_for_tests(held: &HeldKey, helper: Arc<Helper>) -> Result<Arc<dyn ExternalKey>> {
    open_by(held, || Some(helper))
}

/// [`new_device_key`] through helper, for the same tests.
#[cfg(all(test, unix))]
pub(crate) fn new_key_for_tests(helper: Arc<Helper>) -> Option<Arc<dyn ExternalKey>> {
    new_key_by(Some(helper)).0
}

#[cfg(test)]
mod sealed_tests {
    use super::*;

    #[cfg(unix)]
    fn helper() -> Arc<Helper> {
        Arc::new(crate::helper::tests::fake(Arc::new(std::sync::Mutex::new(Vec::new()))))
    }

    /// A key the helper makes and opens in the TPM signs through it; its
    /// answers that name no key, a key in two places or no P-256 key are
    /// refused, and without a helper there is no key.
    #[cfg(unix)]
    #[test]
    fn keys_in_the_tpm_through_the_helper() {
        let (key, why) = new_key_by(Some(helper()));
        let key = key.unwrap_or_else(|| panic!("no key: {why}"));
        assert_eq!(key.public().len(), 65);
        let held = key.held().unwrap();
        assert!(matches!(&held, HeldKey::Tpm(b) if b["blob"] == "new"));
        assert_eq!(key.sign_digest(&[7; 32]).unwrap(), b"signed");
        assert!(new_key_by(None).0.is_none());

        let opened = open_by(&held, || Some(helper())).unwrap();
        assert_eq!(opened.public(), key.public());
        let tpm = |s: &str| HeldKey::Tpm(serde_json::Value::String(s.into()));
        let err = |held: &HeldKey| open_by(held, || Some(helper())).err().map(|e| e.message().to_string());
        assert_eq!(err(&tpm("two")).as_deref(), Some("the helper named a key in two places"));
        assert_eq!(err(&tpm("short")).as_deref(), Some("the helper's key is not a P-256 key"));
        assert_eq!(err(&tpm("none")).as_deref(), Some("the helper did not open this device's key"));
        assert!(open_by(&held, || None).err().unwrap().message().contains("no cbb-helper beside cbb"));
        #[cfg(not(target_os = "macos"))]
        assert!(open_by(&HeldKey::SecureEnclave(vec![1]), || Some(helper())).err().unwrap().message().contains("Mac"));
    }

    /// Secrets the helper seals open through it; one it does not seal stays
    /// in the file, and one sealed elsewhere does not open here.
    #[cfg(unix)]
    #[test]
    fn secrets_sealed_through_the_helper() {
        let sealed = seal_by(Some(helper()), b"secret").unwrap().unwrap();
        assert!(sealed.is_sealed() && sealed.secret.is_empty(), "{sealed:?}");
        assert_eq!(unseal_by(&sealed, || Some(helper())).unwrap(), b"opened");
        assert!(seal_by(Some(helper()), &[0]).unwrap().is_none(), "nothing sealed");
        assert!(seal_by(None, b"secret").unwrap().is_none());
        let empty = Sealed { tpm: Some(serde_json::Value::String("empty".into())), ..Sealed::default() };
        assert_eq!(unseal_by(&empty, || Some(helper())).err().unwrap().message(), "the helper unsealed no secret");
        assert!(unseal_by(&sealed, || None).err().unwrap().message().contains("no cbb-helper beside cbb"));
        let se = |v: &str| Sealed { se: Some(serde_json::Value::String(v.into())), ..Sealed::default() };
        assert!(unseal_by(&se("%%"), || None).err().unwrap().message().contains("not understood"));
        #[cfg(not(target_os = "macos"))]
        assert!(unseal_by(&se("AQ=="), || None).err().unwrap().message().contains("Mac"));
        assert_eq!(base64_decode("b3BlbmVk").unwrap(), b"opened");
    }

    /// A key cbb-helper makes in a real TPM (tools/devtpm's swtpm) is a
    /// P-256 key (docs/design.md, "Keys in hardware"): its public point is
    /// uncompressed, 65 bytes from 04, and its signature of a digest is
    /// ECDSA's, which the point verifies; opened again from what the
    /// identity file keeps, it is the same key. A secret sealed in the TPM
    /// is not kept in the file and opens to what was sealed.
    #[cfg(unix)]
    #[test]
    fn keys_and_secrets_in_a_real_tpm() {
        use p256::ecdsa::signature::hazmat::PrehashVerifier as _;
        let log = Arc::new(std::sync::Mutex::new(Vec::new()));
        let Some(tpm) = crate::helper::tests::tpm(Arc::clone(&log)) else { return };
        let (key, why) = new_key_by(Some(Arc::clone(&tpm.helper)));
        let key = key.unwrap_or_else(|| panic!("no key in the TPM: {why}"));
        let public = key.public();
        assert_eq!((public.len(), public[0]), (65, 4));
        let held = key.held().expect("a key in the TPM is held");
        assert!(matches!(held, HeldKey::Tpm(_)));
        let digest = [0x5a; 32];
        let der = key.sign_digest(&digest).unwrap();
        let point = p256::ecdsa::VerifyingKey::from_sec1_bytes(&public).unwrap();
        let sig = p256::ecdsa::Signature::from_der(&der).unwrap();
        assert!(point.verify_prehash(&digest, &sig).is_ok(), "the TPM's signature verifies");
        assert!(point.verify_prehash(&[0xa5; 32], &sig).is_err(), "and only of its digest");

        let opened = open_by(&held, || Some(Arc::clone(&tpm.helper))).unwrap();
        assert_eq!(opened.public(), public);
        let sig = p256::ecdsa::Signature::from_der(&opened.sign_digest(&digest).unwrap()).unwrap();
        assert!(point.verify_prehash(&digest, &sig).is_ok());

        let sealed = seal_by(Some(Arc::clone(&tpm.helper)), b"the tunnel's key").unwrap().expect("sealed in the TPM");
        assert!(sealed.is_sealed() && sealed.secret.is_empty(), "{sealed:?}");
        assert_eq!(unseal_by(&sealed, || Some(Arc::clone(&tpm.helper))).unwrap(), b"the tunnel's key");
        assert!(log.lock().unwrap().iter().any(|l| l.contains("cbb-helper runs")), "{:?}", log.lock().unwrap());
    }

    /// A Sealed printed shows how long its secret is, never the secret.
    #[test]
    fn debug_keeps_the_secret() {
        let s = Sealed { secret: b"very-secret-bytes".to_vec(), tpm: None, se: None };
        let out = format!("{s:?}");
        assert!(!out.contains("very") && !out.contains("118"), "{out}");
        assert!(out.contains("<17 bytes>"), "{out}");
    }
}
