// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! How far files are (docs/api.md, "Files on a phone"), for those whom it
//! concerns: files that come here are for whoever is at this computer, files that
//! go to another device only for the programs of the user who sends them. The
//! command that sends them may hear it as it waits.

use cbb_api::v1 as api;

use super::*;
use crate::control::Moved;

/// Gets the ID of files as they begin to go.
pub(super) type Began = Box<dyn FnOnce(&[u8]) + Send>;

/// The program that sends files.
#[derive(Default)]
pub(super) struct By {
    pub who: Option<peer::Who>,
    /// Its connection, when it wants to hear how far they are.
    pub hears: Option<UnixStream>,
}

/// Files on their way to another device.
struct Sending {
    id: Vec<u8>,
    who: Option<peer::Who>,
    tells: Option<SyncSender<Moved>>,
}

#[derive(Default)]
pub(super) struct Sendings(Mutex<Vec<Sending>>);

impl Sendings {
    /// Those of `moving` that a program of `who` hears of.
    pub fn heard_by(&self, who: Option<peer::Who>, moving: &[api::FilesMoving]) -> Vec<api::FilesMoving> {
        let sendings = self.0.lock().unwrap();
        let own = |f: &api::FilesMoving| {
            let of = sendings.iter().find(|s| s.id == f.id).and_then(|s| s.who);
            matches!((of, who), (Some(a), Some(b)) if peer::same_user(a, b))
        };
        moving.iter().filter(|f| f.incoming || own(f)).cloned().collect()
    }

    fn tell(&self, moving: &[api::FilesMoving]) {
        for s in self.0.lock().unwrap().iter() {
            if let (Some(tells), Some(f)) = (&s.tells, moving.iter().find(|f| !f.incoming && f.id == s.id)) {
                // One that reads slowly hears the next.
                let _ = tells.try_send(Moved { done: f.done, total: f.total });
            }
        }
    }
}

impl Service {
    /// Runs `send`, which sends files for `by` and waits for how that ends.
    pub(super) fn sending<T>(&self, by: By, send: impl FnOnce(Began) -> T) -> T {
        let (tells, moved) = mpsc::sync_channel(1);
        let (kept, named) = mpsc::channel();
        let (all, who) = (self.sendings.clone(), by.who);
        let tells = by.hears.is_some().then_some(tells);
        let began = Box::new(move |id: &[u8]| {
            all.0.lock().unwrap().push(Sending { id: id.to_vec(), who, tells });
            drop(kept.send(id.to_vec()));
        });
        std::thread::scope(|scope| {
            if let Some(mut out) = by.hears {
                let tell = move || {
                    for m in moved {
                        let m = control::reply(Header { moved: Some(m), ..Default::default() }, Vec::new());
                        if control::write(&mut out, &m).is_err() {
                            return;
                        }
                    }
                };
                if let Err(e) = std::thread::Builder::new().name("cbb-progress".into()).spawn_scoped(scope, tell) {
                    (self.log)(&cbb_core::said!("cbb: nobody hears how far files are: {e}"));
                }
            }
            let sent = send(began);
            // The thread ends with the last who tells it.
            if let Ok(id) = named.try_recv() {
                self.sendings.0.lock().unwrap().retain(|s| s.id != id);
            }
            sent
        })
    }

    /// Files went on. It may run on the group's thread.
    pub(super) fn files_moving(&self, m: &api::ClipFilesMoving) {
        self.sendings.tell(&m.moving);
        self.api.moving(|who| self.sendings.heard_by(who, &m.moving));
    }
}
