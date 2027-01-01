// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Who does each operation that began as cbb-helper's: cbb itself, or the
//! helper (docs/design.md, "The service and its helper"). One table for
//! every system; the callers ask it instead of deciding on their own, and
//! an operation that moves into cbb changes its row and leaves the helper
//! in the same change.

/// Who does an operation on a system.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    /// cbb itself, in Rust.
    Cbb,
    /// cbb-helper, asked over its channel (helper.rs).
    Helper,
}

/// The session's agent: its clipboard, remote paste and quick actions.
pub const AGENT: &str = "agent";
/// The kernel keyboard of remote paste, `cbb paste-helper uinput`.
pub const UINPUT: &str = "uinput";

/// The systems cbb-helper is built for, by their names in Rust.
const EVERY: &[&str] = &["linux", "freebsd", "macos", "windows"];

/// A row: the operation, the systems where cbb does it and those where the
/// helper does.
struct Row {
    op: &'static str,
    cbb: &'static [&'static str],
    helper: &'static [&'static str],
}

const fn helpers_everywhere(op: &'static str) -> Row {
    Row { op, cbb: &[], helper: EVERY }
}

const TABLE: &[Row] = &[
    Row { op: AGENT, cbb: &["linux", "freebsd"], helper: &["macos", "windows"] },
    Row { op: UINPUT, cbb: &["linux"], helper: &[] },
    helpers_everywhere("attest-android"),
    helpers_everywhere("attest-tpm"),
    helpers_everywhere("tpm-evidence"),
    helpers_everywhere("tpm-activate"),
    helpers_everywhere("attest-status"),
    helpers_everywhere("keyboard"),
    helpers_everywhere("keyboard-layout"),
    helpers_everywhere("remote"),
    helpers_everywhere("peripheral-status"),
    helpers_everywhere("peripheral-paste"),
    helpers_everywhere("peripheral-stop"),
];

/// Who does op on the system os, a name as std::env::consts::OS has it;
/// None when nobody does.
pub fn on(op: &str, os: &str) -> Option<By> {
    let row = TABLE.iter().find(|r| r.op == op)?;
    if row.cbb.contains(&os) {
        Some(By::Cbb)
    } else if row.helper.contains(&os) {
        Some(By::Helper)
    } else {
        None
    }
}

/// Who does op on this system.
pub fn who(op: &str) -> Option<By> {
    on(op, std::env::consts::OS)
}

/// The operations the helper does on the system os, as its hello lists
/// them, in the table's order.
#[cfg(test)]
pub fn helpers(os: &str) -> Vec<&'static str> {
    TABLE.iter().filter(|r| r.helper.contains(&os)).map(|r| r.op).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_operation_has_one_row_and_one_doer() {
        for (i, r) in TABLE.iter().enumerate() {
            assert!(TABLE[..i].iter().all(|other| other.op != r.op), "{} twice", r.op);
            assert!(r.cbb.iter().all(|os| !r.helper.contains(os)), "{} by both", r.op);
        }
        assert_eq!(on(AGENT, "linux"), Some(By::Cbb));
        assert_eq!(on(AGENT, "macos"), Some(By::Helper));
        assert_eq!(on(UINPUT, "windows"), None);
        assert!(!helpers("freebsd").contains(&AGENT) && helpers("windows").contains(&AGENT));
    }
}
