// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The names of the TPM's commands and response codes, for the errors and
//! the log (TPM 2.0 Library, Part 2, 6.5.2 and 6.6).

use std::fmt;

/// The commands CBB sends, by their codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Command {
    CreatePrimary = 0x131,
    Create = 0x153,
    Load = 0x157,
    Unseal = 0x15E,
    FlushContext = 0x165,
    ReadPublic = 0x173,
    StartAuthSession = 0x176,
}

impl Command {
    pub const ALL: [Command; 7] = [
        Command::CreatePrimary,
        Command::Create,
        Command::Load,
        Command::Unseal,
        Command::FlushContext,
        Command::ReadPublic,
        Command::StartAuthSession,
    ];
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TPM2_{self:?}")
    }
}

/// The errors about one handle, parameter or session (RC_FMT1), without what
/// they are about.
pub const HIERARCHY: u32 = 0x085;
pub const INTEGRITY: u32 = 0x09F;
pub const BAD_AUTH: u32 = 0x0A2;
/// The warnings after which the same command may go again.
const BUSY: [u32; 4] = [0x908, 0x90A, 0x920, 0x922];

const NAMES: &[(u32, &str)] = &[
    (0x081, "TPM_RC_ASYMMETRIC"),
    (0x082, "TPM_RC_ATTRIBUTES"),
    (0x083, "TPM_RC_HASH"),
    (0x084, "TPM_RC_VALUE"),
    (HIERARCHY, "TPM_RC_HIERARCHY"),
    (0x087, "TPM_RC_KEY_SIZE"),
    (0x089, "TPM_RC_MODE"),
    (0x08A, "TPM_RC_TYPE"),
    (0x08B, "TPM_RC_HANDLE"),
    (0x08C, "TPM_RC_KDF"),
    (0x08D, "TPM_RC_RANGE"),
    (0x08E, "TPM_RC_AUTH_FAIL"),
    (0x08F, "TPM_RC_NONCE"),
    (0x092, "TPM_RC_SCHEME"),
    (0x095, "TPM_RC_SIZE"),
    (0x096, "TPM_RC_SYMMETRIC"),
    (0x097, "TPM_RC_TAG"),
    (0x098, "TPM_RC_SELECTOR"),
    (0x09A, "TPM_RC_INSUFFICIENT"),
    (0x09C, "TPM_RC_KEY"),
    (INTEGRITY, "TPM_RC_INTEGRITY"),
    (0x0A1, "TPM_RC_RESERVED_BITS"),
    (BAD_AUTH, "TPM_RC_BAD_AUTH"),
    (0x0A5, "TPM_RC_BINDING"),
    (0x0A6, "TPM_RC_CURVE"),
    (0x0A7, "TPM_RC_ECC_POINT"),
    (0x100, "TPM_RC_INITIALIZE"),
    (0x101, "TPM_RC_FAILURE"),
    (0x120, "TPM_RC_DISABLED"),
    (0x121, "TPM_RC_EXCLUSIVE"),
    (0x124, "TPM_RC_AUTH_TYPE"),
    (0x125, "TPM_RC_AUTH_MISSING"),
    (0x12D, "TPM_RC_UPGRADE"),
    (0x12F, "TPM_RC_AUTH_UNAVAILABLE"),
    (0x130, "TPM_RC_REBOOT"),
    (0x142, "TPM_RC_COMMAND_SIZE"),
    (0x143, "TPM_RC_COMMAND_CODE"),
    (0x144, "TPM_RC_AUTHSIZE"),
    (0x153, "TPM_RC_NEEDS_TEST"),
    (0x901, "TPM_RC_CONTEXT_GAP"),
    (0x902, "TPM_RC_OBJECT_MEMORY"),
    (0x903, "TPM_RC_SESSION_MEMORY"),
    (0x904, "TPM_RC_MEMORY"),
    (0x905, "TPM_RC_SESSION_HANDLES"),
    (0x906, "TPM_RC_OBJECT_HANDLES"),
    (0x907, "TPM_RC_LOCALITY"),
    (0x908, "TPM_RC_YIELDED"),
    (0x909, "TPM_RC_CANCELED"),
    (0x90A, "TPM_RC_TESTING"),
    (0x910, "TPM_RC_REFERENCE_H0"),
    (0x918, "TPM_RC_REFERENCE_S0"),
    (0x920, "TPM_RC_NV_RATE"),
    (0x921, "TPM_RC_LOCKOUT"),
    (0x922, "TPM_RC_RETRY"),
    (0x923, "TPM_RC_NV_UNAVAILABLE"),
];

/// A response code that is not zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal(pub u32);

impl Refusal {
    /// The error without what it is about (6.6.2): bit 7 says that there is
    /// something, in bits 6 and 8 to 11.
    pub fn error(self) -> u32 {
        if self.0 <= 0xFFF && self.0 & 0x80 != 0 { self.0 & 0xBF } else { self.0 }
    }

    /// Whether the chip only wants the same command again, a little later.
    pub fn is_busy(self) -> bool {
        BUSY.contains(&self.0)
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some((error, name)) = NAMES.iter().find(|n| n.0 == self.error()) else {
            return write!(f, "{:#x}", self.0);
        };
        f.write_str(name)?;
        let n = self.0 >> 8 & 0xF;
        match (error & 0x80 != 0, self.0 & 0x40 != 0) {
            (false, _) => {}
            (true, true) => write!(f, ", parameter {n}")?,
            (true, false) if n > 8 => write!(f, ", session {}", n - 8)?,
            (true, false) if (1..8).contains(&n) => write!(f, ", handle {n}")?,
            (true, false) => {}
        }
        write!(f, " ({:#x})", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_response_code_is_taken_apart() {
        let says = |rc| Refusal(rc).to_string();
        assert_eq!(says(0x1DF), "TPM_RC_INTEGRITY, parameter 1 (0x1df)");
        assert_eq!(says(0x9A2), "TPM_RC_BAD_AUTH, session 1 (0x9a2)");
        assert_eq!(says(0x18B), "TPM_RC_HANDLE, handle 1 (0x18b)");
        assert_eq!(says(0x0A2), "TPM_RC_BAD_AUTH (0xa2)");
        assert_eq!(says(0x902), "TPM_RC_OBJECT_MEMORY (0x902)");
        assert_eq!(says(0x143), "TPM_RC_COMMAND_CODE (0x143)");
        // A code without a name, and one of the resource manager's own.
        assert_eq!(says(0x1BF), "0x1bf");
        assert_eq!(says(0xB_0143), "0xb0143");
        assert_eq!(Refusal(0x1DF).error(), INTEGRITY);
        assert_eq!((Refusal(0x9A2).error(), Refusal(0x185).error()), (BAD_AUTH, HIERARCHY));
        assert!(BUSY.iter().all(|&rc| Refusal(rc).is_busy() && says(rc).starts_with("TPM_RC_")));
        assert!(![0x902, 0x921, 0x9A2].iter().any(|&rc| Refusal(rc).is_busy()));
    }

    #[test]
    fn a_command_has_the_name_of_the_specification() {
        assert_eq!(Command::StartAuthSession.to_string(), "TPM2_StartAuthSession");
        assert!(Command::ALL.windows(2).all(|c| (c[0] as u32) < c[1] as u32));
    }
}
