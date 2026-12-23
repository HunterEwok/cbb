// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The TPM 2.0 of a Linux or Windows computer, which keeps the key of the
//! group's records (docs/tpm.md).

#[cfg(any(feature = "fuzzing", test))]
pub mod answers;
mod chip;
mod codes;
mod device;
mod session;
mod wire;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use cbb_engine::cpb::disk::Unopened;
use zeroize::Zeroizing;

pub use chip::Kept;
use chip::{Chip, Error, Watch};
use codes::Command;
pub use device::NoWay;

/// How long the chip has for one secret, with every command that goes again.
const PATIENCE: Duration = Duration::from_secs(60);

/// Why the TPM sealed nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsealed {
    /// There is no TPM that this program may use: the secret lies in a file.
    NoWay(String),
    /// The TPM is there and failed.
    Failed(String),
}

/// Takes a line for the log.
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

/// This computer's TPM.
#[derive(Clone)]
pub struct Tpm {
    open: Arc<dyn Fn() -> device::Opened + Send + Sync>,
    patience: Duration,
    log: Log,
}

impl Tpm {
    pub fn here(log: Log) -> Tpm {
        Tpm { open: Arc::new(device::open), patience: PATIENCE, log }
    }

    /// Runs `work` with the open chip on a thread of its own, since nothing
    /// ends a command that a chip has. A chip that does not answer in time is
    /// an error, and its thread stays behind.
    fn work<T: Send + 'static>(
        &self,
        work: impl FnOnce(&dyn Fn() -> Result<Chip, NoWay>) -> T + Send + 'static,
    ) -> Result<T, String> {
        let now = Arc::new(AtomicU32::new(0));
        let log = crate::error::show_details().then(|| self.log.clone());
        let watch = Watch { until: Instant::now() + self.patience, now: now.clone(), log };
        let open = self.open.clone();
        let (done, waits) = channel();
        std::thread::Builder::new()
            .name("cbb-tpm".into())
            .spawn(move || {
                let _ = done.send(work(&|| open().map(|way| Chip::new(way, watch.clone()))));
            })
            .map_err(|e| format!("no thread for the TPM: {e}"))?;
        waits.recv_timeout(self.patience).map_err(|e| match e {
            RecvTimeoutError::Timeout => {
                let code = now.load(Ordering::Relaxed);
                let at = Command::ALL.iter().find(|c| **c as u32 == code);
                let at = at.map_or_else(|| "the opening of the TPM".into(), Command::to_string);
                format!("{at}: no answer in {:?}", self.patience)
            }
            RecvTimeoutError::Disconnected => "the thread of the TPM panicked".into(),
        })
    }

    pub fn seal(&self, secret: &[u8]) -> Result<Kept, Unsealed> {
        let secret = Zeroizing::new(secret.to_vec());
        let sealed = self.work(move |open| match open() {
            Ok(mut chip) => chip.seal(&secret).map_err(|e| Unsealed::Failed(e.to_string())),
            Err(NoWay::None(why) | NoWay::Denied(why)) => Err(Unsealed::NoWay(why)),
            Err(NoWay::Failed(why)) => Err(Unsealed::Failed(why)),
        });
        sealed.unwrap_or_else(|why| Err(Unsealed::Failed(why)))
    }

    /// Gives back what `seal` sealed on this computer.
    pub fn unseal(&self, kept: Kept) -> Result<Zeroizing<Vec<u8>>, Unopened> {
        self.work(move |open| {
            let once = || match open() {
                Ok(mut chip) => chip.unseal(&kept).map_err(unopened),
                Err(NoWay::None(why) | NoWay::Denied(why) | NoWay::Failed(why)) => Err(Unopened::Now(why)),
            };
            // Another Name may be an answer that was changed on its way: a new
            // way to the chip, and the question once more.
            once().or_else(|e| if matches!(e, Unopened::Lost(_)) { once() } else { Err(e) })
        })?
    }
}

fn unopened(e: Error) -> Unopened {
    let says = e.to_string();
    match e {
        Error::Another { .. } => Unopened::Lost(says),
        // The root key is the right one, so the chip did not take the blob
        // for another chip's.
        Error::Refused(Command::Load, rc) if rc.error() == codes::INTEGRITY => Unopened::Damaged(says),
        _ => Unopened::Now(says),
    }
}

#[cfg(test)]
pub mod tests;
