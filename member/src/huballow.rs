// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Whether the group's admins may make this computer a hub while sync away
//! from home is off here (docs/design.md, "Hubs"): a switch only its own
//! user turns on, as remote paste. On, a hub command turns sync away from
//! home on here with the user's consent given ahead; off, it is refused
//! with the word `hub_off` until the user turns sync over the internet on.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Context, Error, Result};
use crate::files;

/// The switch, kept in its own file of the state directory.
#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub on: bool,
}

/// The switch's file, which leaving the group deletes.
pub const FILE: &str = "hub-allow";

/// Reads the switch from dir: off when there is none.
pub fn load(dir: &Path) -> Result<Settings> {
    match std::fs::read(dir.join(FILE)) {
        Ok(b) => serde_json::from_slice(&b).context(FILE),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(Error::with(format!("cannot read {}", dir.join(FILE).display()), e)),
    }
}

/// Whether admins may make this computer a hub; a file that cannot be
/// read is off.
pub fn on(dir: &Path) -> bool {
    load(dir).is_ok_and(|s| s.on)
}

/// Writes the switch to dir.
pub fn save(dir: &Path, s: Settings) -> Result<()> {
    let mut b = serde_json::to_vec(&s).context("cannot encode whether admins may make this computer a hub")?;
    b.push(b'\n');
    files::write_atomic(&dir.join(FILE), &b, 0o600)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_until_its_user_turns_it_on() {
        let dir = std::env::temp_dir().join(format!("cbb-huballow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!on(&dir));
        save(&dir, Settings { on: true }).unwrap();
        assert!(on(&dir));
        save(&dir, Settings::default()).unwrap();
        assert!(!on(&dir));
        std::fs::write(dir.join(FILE), b"not json").unwrap();
        assert!(!on(&dir), "a damaged file is off");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
