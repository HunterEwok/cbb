// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A remote invitation that an admin phone makes (docs/protocol.md,
//! section 12), with the admin key where the app keeps it. The phone's
//! member opens it (`Live::open_invitation`, a `cbb://join#` invitation),
//! its guest's pairing connections come to the phone, and each attempt runs
//! as a home window's does (`window::admit_on`) with the admin's answer
//! before anything is written; the key that admits is the app's admin key,
//! or the root's. The app shows the invitation's text as a QR code (or
//! shares it), waits for its next state off its main thread, and answers
//! whether to admit each device that uses it, by the fingerprint the device
//! shows.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use cbb_core::error::{Error, Result};
use cbb_core::identity::ExternalKey;
use cbb_core::records::Key;
use cbb_member::live::Live;
use serde::{Deserialize, Serialize};

use crate::join::{AppKey, ErrorAnswer, SignFn, answer};

#[derive(Deserialize)]
struct NewArgs {
    /// The public point of the key the phone issues with, SEC1
    /// uncompressed: its admin key, or the root's key when it holds the
    /// root.
    #[serde(with = "cbb_core::bytes::b64")]
    public: Vec<u8>,
    /// How long the invitation is valid, in seconds: an hour when 0, a day
    /// at most.
    #[serde(default)]
    expires: u64,
    /// The hub to open the guest tunnel on, a device ID; any connected hub
    /// of the group when empty.
    #[serde(default)]
    hub: String,
    /// The kind of device it is for: "computer" (the default) or
    /// "phone".
    #[serde(default)]
    kind: String,
}

#[derive(Serialize)]
struct NewAnswer {
    /// The invitation's text, cbb://join#..., for the QR code.
    invite: String,
    /// How long it is valid, in seconds.
    expires: u64,
    /// The QR code's modules, a row of '1' and '0' each.
    modules: Vec<String>,
}

/// A device that proved the invitation's secret and waits for the admin.
#[derive(Clone, Serialize)]
struct Joining {
    device: String,
    name: String,
    os: String,
    fingerprint: String,
}

#[derive(Clone, Serialize)]
struct StateAnswer {
    /// Grows with each change; next waits for one past the version it is
    /// given.
    version: u64,
    /// open, joining (the app asks the user about joining), done (a device
    /// joined: name) or failed (error).
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    joining: Option<Joining>,
    #[serde(skip_serializing_if = "String::is_empty")]
    name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    device: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<ErrorAnswer>,
}

struct Shared {
    st: Mutex<StateAnswer>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, StateAnswer> {
        self.st.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn set(&self, f: impl FnOnce(&mut StateAnswer)) {
        let mut st = self.lock();
        f(&mut st);
        st.version = st.version.saturating_add(1);
        self.changed.notify_all();
    }
}

/// An open invitation of an admin phone.
pub struct Invite {
    shared: Arc<Shared>,
    answers: mpsc::SyncSender<Answered>,
    closed: Arc<AtomicBool>,
    waiter: Option<JoinHandle<()>>,
}

/// The app's answer, and the fingerprint of the device it is about.
type Answered = (bool, String);

/// The app's answer about a device that proved the invitation's secret:
/// the state says joining with the device until the answer, or until the
/// admin's time or the invitation is up. Only an answer that names the
/// device's fingerprint counts.
fn ask(shared: &Shared, closed: &AtomicBool, asked: &mpsc::Receiver<Answered>, joining: Joining) -> bool {
    let about = joining.fingerprint.clone();
    // Drops an answer left from before.
    while asked.try_recv().is_ok() {}
    shared.set(|st| {
        st.state = "joining";
        st.joining = Some(joining);
    });
    let until = Instant::now().checked_add(cbb_member::pair::CONFIRM_WAIT);
    let yes = loop {
        if closed.load(Ordering::SeqCst) || until.is_none_or(|u| Instant::now() > u) {
            break false;
        }
        match asked.recv_timeout(Duration::from_millis(200)) {
            // An answer counts only for the device it names: a late answer
            // to a question that ended admits no other device.
            Ok((yes, of)) if of == about => break yes,
            Ok(_) => {}
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break false,
        }
    };
    shared.set(|st| {
        st.state = "open";
        st.joining = None;
    });
    yes
}

fn new_shared() -> Arc<Shared> {
    Arc::new(Shared {
        st: Mutex::new(StateAnswer {
            version: 1,
            state: "open",
            joining: None,
            name: String::new(),
            device: String::new(),
            error: None,
        }),
        changed: Condvar::new(),
    })
}

impl Invite {
    /// An invitation on the phone's member, from the app's request
    /// (NewArgs) and the admitting key's callback, with its answer.
    pub fn new_live(live: Arc<Live>, request: &[u8], sign: SignFn, ctx: usize) -> (Option<Invite>, Vec<u8>) {
        match Invite::make_live(live, request, sign, ctx) {
            Ok((i, ans)) => (Some(i), answer(Ok(ans))),
            Err(e) => (None, answer::<()>(Err(e))),
        }
    }

    fn make_live(live: Arc<Live>, request: &[u8], sign: SignFn, ctx: usize) -> Result<(Invite, NewAnswer)> {
        use cbb_core::records::body::{ROLE_MEMBER, ROLE_PHONE};
        let a: NewArgs = serde_json::from_slice(request)
            .map_err(|e| Error::msg(format!("the invite request does not decode: {e}")))?;
        let key: Arc<dyn ExternalKey> = Arc::new(AppKey { public: a.public, sign, ctx });
        let state = live.mesh.state();
        let hash = Key::es256(key.public()).hash();
        if state.roots.last() != Some(&hash) && !state.devices.iter().any(|d| d.admin == Some(hash)) {
            return Err(Error::msg(
                "only an admin makes an invitation: this key is neither the group's root nor an admin key",
            ));
        }
        let named = match a.hub.as_str() {
            "" => None,
            h => Some(cbb_member::writers::find(&state, h)?.id),
        };
        let role = match a.kind.as_str() {
            "" | "computer" => ROLE_MEMBER,
            "phone" => ROLE_PHONE,
            k => return Err(Error::msg(format!("an invitation is for a computer or a phone, not {k:?}"))),
        };
        let expires = (a.expires > 0).then(|| Duration::from_secs(a.expires));
        let mut o = live.open_invitation(named, role, expires)?;
        let text = o.open.invitation.text();
        let ans =
            NewAnswer { invite: text.clone(), expires: o.lifetime.as_secs(), modules: crate::join::modules(&text)? };
        let shared = new_shared();
        let closed = Arc::new(AtomicBool::new(false));
        let (answers, asked) = mpsc::sync_channel::<Answered>(1);
        let waiter = {
            let (shared, closed) = (shared.clone(), closed.clone());
            std::thread::spawn(move || {
                let mut admitted = None;
                let end = run_live(&live, key.as_ref(), &mut o, &shared, &closed, &asked, &mut admitted);
                live.invitation_ended(&o, admitted);
                shared.set(|st| {
                    st.joining = None;
                    match end {
                        Ok((device, name)) => {
                            st.state = "done";
                            st.name = name;
                            st.device = device;
                        }
                        Err(why) => {
                            st.state = "failed";
                            st.error = Some(ErrorAnswer::of(&why.context("the invitation ended")));
                        }
                    }
                });
            })
        };
        Ok((Invite { shared, answers, closed, waiter: Some(waiter) }, ans))
    }

    /// Waits up to timeout_ms for a state past version, and answers the
    /// state then, as StateAnswer.
    pub fn next(&self, version: u64, timeout_ms: u64) -> Vec<u8> {
        let mut st = self.shared.lock();
        let until = Instant::now().checked_add(Duration::from_millis(timeout_ms));
        while st.version <= version && !matches!(st.state, "done" | "failed") {
            let left = until.and_then(|u| u.checked_duration_since(Instant::now())).unwrap_or_default();
            if left.is_zero() {
                break;
            }
            st = self.shared.changed.wait_timeout(st, left).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0);
        }
        answer(Ok(st.clone()))
    }

    /// The admin's answer about the joining device with this fingerprint
    /// (the state's `joining`): yes admits it.
    pub fn answer(&self, yes: bool, fingerprint: &str) {
        let _ = self.answers.try_send((yes, fingerprint.to_string()));
    }

    /// Ends the invitation at once: it takes no more attempts and admits
    /// no one, whatever answer is still on its way.
    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }
}

impl Drop for Invite {
    /// Ends the invitation and waits until its window ended, so that its
    /// key's callback is not called after the app lets go of it.
    fn drop(&mut self) {
        self.close();
        if let Some(w) = self.waiter.take() {
            let _ = w.join();
        }
    }
}

/// The invitation's window on 0.6: takes its guest's pairing connections
/// until a device is admitted (noted in admitted), the invitation's time
/// is up, it closed after three failures, or the app freed it.
fn run_live(
    live: &Arc<Live>,
    key: &dyn ExternalKey,
    o: &mut cbb_member::live::invite::Opening,
    shared: &Shared,
    closed: &AtomicBool,
    asked: &mpsc::Receiver<Answered>,
    admitted: &mut Option<cbb_core::records::DeviceId>,
) -> Result<(String, String)> {
    use cbb_core::join::invitation::Network;
    let now = || cbb_member::uptime::wall_ms().max(0).unsigned_abs();
    let end = Instant::now().checked_add(o.lifetime).unwrap_or_else(Instant::now);
    let profile = o.open.invitation.profile;
    loop {
        if closed.load(Ordering::SeqCst) {
            return Err(Error::msg("the app closed the invitation"));
        }
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Error::msg("the invitation's time is over: no device joined with it"));
        }
        let p = match o.pairs.recv_timeout(left.min(Duration::from_secs(1))) {
            Ok(p) => p,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Error::msg("the hub let the invitation go")),
        };
        let mut device = None;
        let mut confirm = |a: &cbb_member::admitting::Asked<'_>| {
            device = Some(a.device);
            let joining = Joining {
                device: cbb_member::roster::id_text(&a.device),
                name: a.info.name.clone(),
                os: cbb_core::format::print::os_name(a.info.os).to_string(),
                fingerprint: a.fingerprint.clone(),
            };
            ask(shared, closed, asked, joining)
        };
        let way = cbb_member::join::Way { open: &mut o.open, network: Network::Guest };
        match crate::window::admit_on(live, key, way, p, Some(&profile), &mut confirm) {
            Ok(got) => {
                *admitted = device;
                return Ok(got);
            }
            Err(e) => {
                if let Err(closed) = o.open.may_use(Network::Guest, now()) {
                    let why = match closed {
                        cbb_core::join::PairError::TooMany => "the invitation closed after three failed attempts",
                        _ => "the invitation closed",
                    };
                    return Err(e.context(why));
                }
                shared.set(|st| st.error = Some(ErrorAnswer::of(&e)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joining(fingerprint: &str) -> Joining {
        Joining { device: String::new(), name: "Tablet".into(), os: String::new(), fingerprint: fingerprint.into() }
    }

    /// An answer counts only for the device whose fingerprint it names: a
    /// yes for another device admits no one.
    #[test]
    fn an_answer_counts_for_the_device_it_names() {
        let shared = new_shared();
        let closed = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::sync_channel::<Answered>(1);
        let answer = |sh: Arc<Shared>, tx: mpsc::SyncSender<Answered>, first: &'static str| {
            std::thread::spawn(move || {
                // Once the question is out.
                let mut st = sh.st.lock().unwrap();
                while st.state != "joining" {
                    st = sh.changed.wait(st).unwrap();
                }
                drop(st);
                tx.send((true, first.into())).unwrap();
                tx.send((true, "the device's".into())).unwrap();
            })
        };
        let t = answer(shared.clone(), tx.clone(), "another device's");
        assert!(ask(&shared, &closed, &rx, joining("the device's")), "the answer naming it");
        t.join().unwrap();
        // A yes for another device, and then the question ends: no one.
        let closed = Arc::new(AtomicBool::new(false));
        let sh = shared.clone();
        let c = closed.clone();
        let t = std::thread::spawn(move || {
            let mut st = sh.st.lock().unwrap();
            while st.state != "joining" {
                st = sh.changed.wait(st).unwrap();
            }
            drop(st);
            tx.send((true, "another device's".into())).unwrap();
            c.store(true, Ordering::SeqCst);
        });
        assert!(!ask(&shared, &closed, &rx, joining("the device's")), "a yes for another device");
        t.join().unwrap();
    }
}
