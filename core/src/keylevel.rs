// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Where an admin's key must live (docs/design.md, "Keys in hardware";
//! D-151): every device keeps its keys in the best store it has, and only
//! a key in hardware is ever an admin's; a group that requires attestation
//! takes only a key that attestation proves is in hardware. A hub needs no
//! such key: it forwards only what is encrypted end to end. One rule for
//! `cbb` and the phones' apps, with the message a person reads when it says
//! no.

use alloc::format;

use crate::error::{Error, Result};

/// Whether a device whose key is in store may be the group's admin, or its
/// root when the root turns on `proven` (attestation required): never a
/// rootless install (D-79) nor a key in a file; with attestation required
/// only a key that attestation proves is in hardware. `name` names the
/// device in the message.
pub fn allows(proven: bool, store: &str, name: &str) -> Result<()> {
    let msg = match () {
        _ if store == "rootless" => format!(
            "{name} is installed without root, so every program of its user can read its keys; such a device is never the group's root or an admin (D-79)"
        ),
        _ if proven && store != "proven" => format!(
            "attestation does not prove that {name} keeps its key in hardware, which a group that requires attestation asks of its root and admins"
        ),
        _ if store == "file" || store.is_empty() => format!(
            "{name} keeps its keys in a file, which a thief with it can copy, so it is never an admin; it can still be a hub, which forwards only what is encrypted"
        ),
        _ => return Ok(()),
    };
    Err(Error::msg(msg))
}

#[cfg(test)]
mod tests {
    use super::allows;

    #[test]
    fn only_keys_in_hardware_are_admins() {
        assert!(allows(false, "hardware", "a").is_ok());
        assert!(allows(false, "proven", "a").is_ok());
        assert!(allows(false, "file", "a").unwrap_err().to_string().contains("hub"));
        assert!(allows(false, "", "a").is_err());
        assert!(allows(true, "file", "a").unwrap_err().to_string().contains("attestation"));
        assert!(allows(true, "hardware", "a").unwrap_err().to_string().contains("attestation"));
        assert!(allows(true, "proven", "a").is_ok());
        assert!(allows(false, "rootless", "a").unwrap_err().to_string().contains("without root"));
        assert!(allows(true, "rootless", "a").is_err());
        assert!(allows(false, "file", "the phone").unwrap_err().to_string().contains("the phone"));
    }
}
