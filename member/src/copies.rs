// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! This device's largest copy of images or files, on the local network and
//! over the internet (`cbb config max-copy`, `max-copy-away`), and sizes as
//! people write them.

use std::path::Path;

use cbb_core::media::MAX_MEDIA;
use serde::{Deserialize, Serialize};

use crate::error::{Context, Error, Result};

/// The file of this device's limits in its state, as Go's.
const LIMITS_FILE: &str = "limits";
const DEFAULT_MAX: i64 = 100 << 20;
const DEFAULT_MAX_AWAY: i64 = 25 << 20;
const MIN_MAX: i64 = 1 << 20;

/// This device's largest copy of images or files, in bytes.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    #[serde(rename = "max_copy")]
    pub home: i64,
    #[serde(rename = "max_copy_away")]
    pub away: i64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits { home: DEFAULT_MAX, away: DEFAULT_MAX_AWAY }
    }
}

impl Limits {
    /// The limits kept in the state folder, or the defaults.
    pub fn load(state_dir: &Path) -> Result<Limits> {
        let data = match std::fs::read(state_dir.join(LIMITS_FILE)) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Limits::default()),
            Err(e) => return Err(Error::with(cbb_core::en!("cannot read {}", LIMITS_FILE), e)),
        };
        let l: Limits = serde_json::from_slice(&data).context(cbb_core::en!("{} is damaged", LIMITS_FILE))?;
        l.check().map_err(|e| e.context(cbb_core::en!("{} holds limits out of range", LIMITS_FILE)))?;
        Ok(l)
    }

    fn check(&self) -> Result<()> {
        if self.home < MIN_MAX || self.home > MAX_MEDIA {
            return Err(Error::msg(cbb_core::en!(
                "max-copy must be from {} to {}",
                size_text(MIN_MAX),
                size_text(MAX_MEDIA)
            )));
        }
        if self.away < MIN_MAX || self.away > self.home {
            return Err(Error::msg(cbb_core::en!(
                "max-copy-away must be from {} to max-copy, {}",
                size_text(MIN_MAX),
                size_text(self.home)
            )));
        }
        Ok(())
    }

    /// Sets the setting name to value and keeps the limits; a lower
    /// max-copy lowers max-copy-away with it.
    pub fn set(state_dir: &Path, name: &str, value: &str) -> Result<Limits> {
        let n = parse_size(value)?;
        let mut l = Limits::load(state_dir)?;
        match name {
            "max-copy" => {
                l.home = n;
                l.away = l.away.min(n);
            }
            "max-copy-away" => l.away = n,
            _ => {
                return Err(Error::msg(cbb_core::en!(
                    "there is no setting {}; the settings are max-copy and max-copy-away",
                    format!("{:?}", name)
                )));
            }
        }
        l.check()?;
        let mut data = serde_json::to_vec(&l).context(cbb_core::en!("cannot encode the limits"))?;
        data.push(b'\n');
        crate::files::write_atomic(&state_dir.join(LIMITS_FILE), &data, 0o600).map_err(|e| {
            // A full disk says what to do.
            if e.message() == crate::files::FULL { e } else { e.context(cbb_core::en!("cannot save the setting")) }
        })?;
        Ok(l)
    }
}

/// Reads a size such as 100MiB, 100MB, 1GiB or 52428800 (bytes), as Go's
/// parseSize: MB and GB mean MiB and GiB, as most people mean them.
pub fn parse_size(s: &str) -> Result<i64> {
    let t = s.trim().to_ascii_uppercase();
    let mut num = t.as_str();
    let mut mul: i64 = 1;
    for (suffix, m) in [
        ("GIB", 1 << 30),
        ("MIB", 1 << 20),
        ("KIB", 1 << 10),
        ("GB", 1 << 30),
        ("MB", 1 << 20),
        ("KB", 1 << 10),
        ("G", 1 << 30),
        ("M", 1 << 20),
        ("K", 1 << 10),
        ("B", 1),
    ] {
        if let Some(rest) = t.strip_suffix(suffix) {
            num = rest.trim();
            mul = m;
            break;
        }
    }
    match num.parse::<i64>() {
        Ok(n) if n > 0 && n <= MAX_MEDIA / mul + 1 => Ok(n * mul),
        _ => Err(Error::msg(cbb_core::en!("{} is not a size such as 100MiB", format!("{:?}", s)))),
    }
}

/// Writes a size for people, as Go's SizeText: 100 MiB, 1 GiB, 512.0 KiB.
pub fn size_text(n: i64) -> String {
    if n >= 1 << 30 && n % (1 << 30) == 0 {
        format!("{} GiB", n >> 30)
    } else if n >= 1 << 20 && n % (1 << 20) == 0 {
        format!("{} MiB", n >> 20)
    } else if n >= 1 << 20 {
        format!("{:.1} MiB", n as f64 / (1 << 20) as f64)
    } else if n >= 1 << 10 {
        format!("{:.1} KiB", n as f64 / (1 << 10) as f64)
    } else {
        format!("{n} bytes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        for (s, n) in [("100MiB", 100 << 20), ("100 mb", 100 << 20), ("1G", 1 << 30), ("52428800", 52_428_800)] {
            assert_eq!(parse_size(s).unwrap(), n, "{s}");
        }
        for s in ["", "0", "-1", "3GiB", "lots", "1.5MiB"] {
            assert!(parse_size(s).is_err(), "{s}");
        }
        assert_eq!(size_text(100 << 20), "100 MiB");
        assert_eq!(size_text(1 << 30), "1 GiB");
        assert_eq!(size_text(1536), "1.5 KiB");
        assert_eq!(size_text(12), "12 bytes");
    }

    #[test]
    fn limits() {
        let dir = std::env::temp_dir().join(format!("cbb-limits-{}", crate::files::random_name()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(Limits::load(&dir).unwrap(), Limits::default());
        assert_eq!(Limits::set(&dir, "max-copy", "10MiB").unwrap(), Limits { home: 10 << 20, away: 10 << 20 });
        assert_eq!(Limits::set(&dir, "max-copy-away", "5MiB").unwrap(), Limits { home: 10 << 20, away: 5 << 20 });
        assert_eq!(Limits::load(&dir).unwrap(), Limits { home: 10 << 20, away: 5 << 20 });
        assert!(Limits::set(&dir, "max-copy-away", "20MiB").is_err());
        assert!(Limits::set(&dir, "max-copy", "1KiB").is_err());
        assert!(Limits::set(&dir, "colour", "1MiB").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
