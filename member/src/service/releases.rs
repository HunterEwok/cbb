// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The release of CBB that this computer has for the group's other devices, and
//! gets from them (docs/protocol.md, section 16, "In the group"): the engine
//! carries the files, `crate::releases` checks and keeps them.

use super::*;

impl Service {
    /// Gets the archive sha of the release held from another device of the group,
    /// unless it is here or none of them has it.
    pub(super) fn archive_from_group(&self, sha: &str) -> Result<()> {
        let releases = &self.releases;
        // Two that want the same one wait for one transfer.
        let _one = self.archives.lock().unwrap();
        let now = uptime::wall_ms();
        let Some(a) = releases.file(sha, now).filter(|_| releases.held(sha, now).is_none() && self.in_group()) else {
            return Ok(());
        };
        let sum = crate::releases::unhex(&a.sha256).and_then(|s| s.try_into().ok());
        let (Some(sum), Ok(size)) = (sum, u64::try_from(a.size)) else { return Ok(()) };
        let tmp = releases.files_dir()?.join(format!(".part-{}", files::random_name()));
        let came = self.engine().archive(sum, size, &tmp).map_err(group::error);
        let kept =
            came.and_then(|came| if came { releases.keep_file(sha, &tmp, now).map(|()| true) } else { Ok(false) });
        let _ = std::fs::remove_file(&tmp);
        if kept? {
            self.engine().release_changed();
        }
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod tests;
