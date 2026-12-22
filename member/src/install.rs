// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb install, which runs the installer beside this copy.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{Error, Result};

/// cbb install, on Windows after winget: runs the installer beside this
/// copy, packaging/windows/install.ps1, with args, and ends with its exit
/// code.
pub(crate) fn run(args: &[String]) -> Result<()> {
    if !cfg!(windows) {
        eprintln!(
            "{}",
            tr!(
                "cbb: cbb install is for Windows; on Linux and macOS run packaging/<os>/install.sh from the release archive, or use Homebrew"
            )
        );
        std::process::exit(2);
    }
    let exe = std::env::current_exe().map_err(|e| Error::msg(cbb_core::en!("cannot find this program: {}", e)))?;
    let script = installer(&crate::files::real_path(&exe))?;
    let st = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .args(args)
        .status()
        .map_err(|e| Error::msg(cbb_core::en!("running {}: {}", script.display(), e)))?;
    std::process::exit(st.code().unwrap_or(1))
}

/// The installer beside exe, packaging/windows/install.ps1, or why there is
/// none.
fn installer(exe: &Path) -> Result<PathBuf> {
    let script = exe.with_file_name("packaging").join("windows").join("install.ps1");
    if !script.is_file() {
        return Err(Error::msg(cbb_core::en!(
            "this copy of cbb has no installer beside it ({}); install from the release's zip",
            script.display()
        )));
    }
    Ok(script)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The installer is found only beside cbb, and cbb says where to get one
    /// that is not there.
    #[test]
    fn the_installer_beside_cbb() {
        let dir = std::env::temp_dir().join(format!("cbb-install-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("cbb");
        let err = installer(&exe).unwrap_err();
        assert!(err.message().contains("no installer beside it"), "{}", err.message());
        let script = dir.join("packaging").join("windows");
        std::fs::create_dir_all(&script).unwrap();
        std::fs::write(script.join("install.ps1"), b"").unwrap();
        assert_eq!(installer(&exe).unwrap(), script.join("install.ps1"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
