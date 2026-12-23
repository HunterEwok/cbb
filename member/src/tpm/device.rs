// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The way to this computer's chip (docs/tpm.md, "The way to the chip"): the
//! kernel's resource manager on Linux, TPM Base Services on Windows. A build
//! for tests takes only the software TPM that CBB_TPM_SIMULATOR names, so
//! that no test touches the chip of the computer it runs on.

use super::chip::Way;

/// Why there is no way to a chip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoWay {
    /// This computer has no TPM 2.0.
    None(String),
    /// The system does not let this program use it.
    Denied(String),
    /// It is there and does not open.
    Failed(String),
}

pub type Opened = Result<Box<dyn Way>, NoWay>;

pub fn open() -> Opened {
    #[cfg(any(test, feature = "testhooks"))]
    return match crate::testbuild::env_os("CBB_TPM_SIMULATOR") {
        Some(at) => simulator::open(&at.to_string_lossy()),
        None => Err(NoWay::None("a build for tests uses only CBB_TPM_SIMULATOR".into())),
    };
    #[cfg(not(any(test, feature = "testhooks")))]
    system::open()
}

/// The longest answer that is read; a TPM's are shorter.
const LONGEST: usize = 4096;

#[cfg(unix)]
#[cfg_attr(any(test, feature = "testhooks"), allow(dead_code))]
mod system {
    use std::fs::File;
    use std::io::{self, ErrorKind, Read, Write};

    use super::{LONGEST, NoWay, Opened, Way};

    /// The TPM with the resource manager of Linux; no other Unix has this
    /// file. Never /dev/tpm0, where one program takes the chip from all the
    /// others.
    const DEVICE: &str = "/dev/tpmrm0";

    struct Device(File);

    pub fn open() -> Opened {
        match File::options().read(true).write(true).open(DEVICE) {
            Ok(f) => Ok(Box::new(Device(f))),
            Err(e) => Err(why(&e, std::path::Path::new("/dev/tpm0").exists())),
        }
    }

    pub fn why(e: &io::Error, bare: bool) -> NoWay {
        let says = format!("{DEVICE}: {e} ({:?})", e.kind());
        match e.kind() {
            ErrorKind::NotFound if bare => NoWay::None(format!("{says}; /dev/tpm0 alone cannot be shared")),
            ErrorKind::NotFound => NoWay::None(says),
            ErrorKind::PermissionDenied => NoWay::Denied(says),
            _ => NoWay::Failed(says),
        }
    }

    impl Way for Device {
        fn send(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
            // The driver takes a command in one write and gives the answer in
            // one read.
            self.0.write_all(command)?;
            let mut answer = vec![0; LONGEST];
            let n = self.0.read(&mut answer)?;
            answer.truncate(n);
            Ok(answer)
        }
    }

    #[cfg(test)]
    #[test]
    fn a_missing_device_and_a_closed_one_differ() {
        let e = |code| io::Error::from_raw_os_error(code);
        assert!(matches!(why(&e(libc::ENOENT), false), NoWay::None(w) if w.contains("/dev/tpmrm0")));
        assert!(matches!(why(&e(libc::ENOENT), true), NoWay::None(w) if w.contains("/dev/tpm0 alone")));
        assert!(matches!(why(&e(libc::EACCES), false), NoWay::Denied(_)));
        assert!(matches!(why(&e(libc::EPERM), true), NoWay::Denied(_)));
        assert!(matches!(why(&e(libc::EBUSY), true), NoWay::Failed(_)));
    }
}

#[cfg(windows)]
#[cfg_attr(any(test, feature = "testhooks"), allow(dead_code))]
mod system {
    use std::ffi::c_void;
    use std::io;
    use std::ptr;

    use windows_sys::Win32::System::TpmBaseServices::{
        TBS_COMMAND_LOCALITY_ZERO, TBS_COMMAND_PRIORITY_NORMAL, TBS_CONTEXT_PARAMS2, TBS_CONTEXT_PARAMS2_0,
        TPM_DEVICE_INFO, TPM_VERSION_20, Tbsi_Context_Create, Tbsi_GetDeviceInfo, Tbsip_Context_Close,
        Tbsip_Submit_Command,
    };

    use super::{LONGEST, NoWay, Opened, Way};

    /// What TPM Base Services answer, by the names of tbs.h.
    const NAMES: [(u32, &str); 16] = [
        (0x8028_4001, "TBS_E_INTERNAL_ERROR"),
        (0x8028_4002, "TBS_E_BAD_PARAMETER"),
        (0x8028_4003, "TBS_E_INVALID_OUTPUT_POINTER"),
        (0x8028_4004, "TBS_E_INVALID_CONTEXT"),
        (0x8028_4005, "TBS_E_INSUFFICIENT_BUFFER"),
        (0x8028_4006, "TBS_E_IOERROR"),
        (0x8028_4007, "TBS_E_INVALID_CONTEXT_PARAM"),
        (0x8028_4008, "TBS_E_SERVICE_NOT_RUNNING"),
        (0x8028_4009, "TBS_E_TOO_MANY_TBS_CONTEXTS"),
        (0x8028_400A, "TBS_E_TOO_MANY_RESOURCES"),
        (0x8028_400B, "TBS_E_SERVICE_START_PENDING"),
        (0x8028_400C, "TBS_E_PPI_NOT_SUPPORTED"),
        (0x8028_400D, "TBS_E_COMMAND_CANCELED"),
        (0x8028_400E, "TBS_E_BUFFER_TOO_LARGE"),
        (NOT_FOUND, "TBS_E_TPM_NOT_FOUND"),
        (DENIED, "TBS_E_ACCESS_DENIED"),
    ];
    const NOT_FOUND: u32 = 0x8028_400F;
    const DENIED: u32 = 0x8028_4012;

    fn says(doing: &str, code: u32) -> String {
        match NAMES.iter().find(|n| n.0 == code) {
            Some((_, name)) => format!("{doing}: {name} ({code:#x})"),
            None => format!("{doing}: {code:#x}"),
        }
    }

    fn why(doing: &str, code: u32) -> NoWay {
        let says = says(doing, code);
        match code {
            NOT_FOUND => NoWay::None(says),
            DENIED => NoWay::Denied(says),
            _ => NoWay::Failed(says),
        }
    }

    struct Device(*mut c_void);

    // SAFETY: a context may be used from any thread, one call at a time.
    unsafe impl Send for Device {}

    pub fn open() -> Opened {
        let mut info = TPM_DEVICE_INFO::default();
        // SAFETY: the pointer is to a TPM_DEVICE_INFO, and the size is its own.
        let code = unsafe { Tbsi_GetDeviceInfo(size_of::<TPM_DEVICE_INFO>() as u32, (&raw mut info).cast()) };
        if code != 0 {
            return Err(why("Tbsi_GetDeviceInfo", code));
        }
        if info.tpmVersion != TPM_VERSION_20 {
            return Err(NoWay::None(format!("a TPM of version {}, not 2.0", info.tpmVersion)));
        }
        /// includeTpm20 of TBS_CONTEXT_PARAMS2.
        const INCLUDE_TPM_20: u32 = 1 << 2;
        let params = TBS_CONTEXT_PARAMS2 {
            version: TPM_VERSION_20,
            Anonymous: TBS_CONTEXT_PARAMS2_0 { asUINT32: INCLUDE_TPM_20 },
        };
        let mut context = ptr::null_mut();
        // SAFETY: the structure of version 2 begins as the one the call names,
        // and both pointers are to live values.
        match unsafe { Tbsi_Context_Create((&raw const params).cast(), &mut context) } {
            0 => Ok(Box::new(Device(context))),
            code => Err(why("Tbsi_Context_Create", code)),
        }
    }

    impl Way for Device {
        fn send(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
            let mut answer = vec![0; LONGEST];
            let mut len = LONGEST as u32;
            // SAFETY: the buffers live through the call, and the lengths are theirs.
            let code = unsafe {
                Tbsip_Submit_Command(
                    self.0,
                    TBS_COMMAND_LOCALITY_ZERO,
                    TBS_COMMAND_PRIORITY_NORMAL,
                    command.as_ptr(),
                    command.len() as u32,
                    answer.as_mut_ptr(),
                    &mut len,
                )
            };
            if code != 0 {
                return Err(io::Error::other(says("Tbsip_Submit_Command", code)));
            }
            answer.truncate(len as usize);
            Ok(answer)
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            // SAFETY: the context is this Device's, and is closed once.
            unsafe { Tbsip_Context_Close(self.0) };
        }
    }

    #[cfg(test)]
    #[test]
    fn a_missing_chip_and_a_closed_one_differ() {
        assert!(matches!(why("x", NOT_FOUND), NoWay::None(w) if w == "x: TBS_E_TPM_NOT_FOUND (0x8028400f)"));
        assert!(matches!(why("x", DENIED), NoWay::Denied(_)));
        assert!(matches!(why("x", 0x8028_4008), NoWay::Failed(w) if w.contains("SERVICE_NOT_RUNNING")));
        assert!(matches!(why("x", 5), NoWay::Failed(w) if w == "x: 0x5"));
    }
}

/// swtpm, which frames its messages as TCG's reference simulator does.
#[cfg(any(test, feature = "testhooks"))]
pub mod simulator {
    use std::io::{self, Read, Write};
    use std::net::TcpStream;

    use super::{LONGEST, NoWay, Opened, Way};

    pub struct Simulator<S>(pub S);

    pub fn open(at: &str) -> Opened {
        match TcpStream::connect(at) {
            Ok(s) => Ok(Box::new(Simulator(s))),
            Err(e) => Err(NoWay::Failed(format!("{at}: {e} ({:?})", e.kind()))),
        }
    }

    impl<S: Read + Write + Send> Way for Simulator<S> {
        fn send(&mut self, command: &[u8]) -> io::Result<Vec<u8>> {
            const SEND_COMMAND: u32 = 8;
            const LOCALITY: u8 = 0;
            let len = (command.len() as u32).to_be_bytes();
            let frame = [&SEND_COMMAND.to_be_bytes()[..], &[LOCALITY], &len, command].concat();
            self.0.write_all(&frame)?;
            let mut word = [0; 4];
            self.0.read_exact(&mut word)?;
            let len = u32::from_be_bytes(word) as usize;
            if len > LONGEST {
                return Err(io::Error::other(format!("an answer of {len} bytes")));
            }
            let mut answer = vec![0; len];
            self.0.read_exact(&mut answer)?;
            // The result of the platform, after each answer.
            self.0.read_exact(&mut word)?;
            Ok(answer)
        }
    }
}
