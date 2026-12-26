// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The owner key in this Mac's Secure Enclave (docs/bus-owner.md, "An owner key
//! born in the chip"). The service has no screen to ask at, so it asks through
//! `cbb agent` of the person at the screen (`crate::ownerkey`). The key belongs to
//! the person who made the group: its reference in the group's records names them,
//! and only their session is asked for a signature.

use std::cell::RefCell;
use std::sync::Weak;

use cbb_api::v1::{self as api, request::Op, response::Result as R};
use cbb_core::bytes::b64;
use cbb_engine::Engine as _;
use cbb_engine::cpb::chip::{ChipError, ChipKey, OwnerChip, Purpose};
use cbb_engine::error::{self, Details as _};
use serde::{Deserialize, Serialize};

use super::*;
use crate::ownerkey::{self, Answer, Ask, Do, For, Outcome};

/// How long the chip may take for a new key, which asks nobody.
const MAKES: Duration = Duration::from_secs(30);
/// How long the person has to confirm a signature.
const CONFIRMS: Duration = Duration::from_secs(300);

/// The agents that reach the chip.
pub(super) struct Agents {
    log: crate::tpm::Log,
    /// This computer passes for a Mac with such a chip and this person at its screen.
    #[cfg(test)]
    screen: Mutex<Option<Option<u32>>>,
    links: Mutex<Vec<Arc<Link>>>,
    /// The number of the last request. A mutex, as 32-bit MIPS has no 64-bit atomics.
    next: Mutex<u64>,
    /// The signature that the person is asked for.
    asked: Mutex<Option<(u64, Arc<Link>)>>,
}

/// The connection of one agent.
struct Link {
    uid: u32,
    out: Mutex<UnixStream>,
    waits: Mutex<HashMap<u64, mpsc::Sender<Answer>>>,
}

/// What the group's record keeps for the engine: the key as the chip gave it, and
/// whose it is.
#[derive(Serialize, Deserialize)]
struct Reference {
    uid: u32,
    key: String,
}

/// The request that a thread carries out, for the words of the question.
struct Request {
    action: String,
    /// It is one that is confirmed each time.
    each: bool,
}

thread_local! {
    static REQUEST: RefCell<Option<Request>> = const { RefCell::new(None) };
}

/// Runs `f`, which carries out the request `h` of a person.
pub(super) fn during<T>(h: &Header, f: impl FnOnce() -> T) -> T {
    // The answer to the question about a new device lets it in.
    let pair = Header { op: "pair".into(), ..Default::default() };
    let h = if h.op == control::op::PROCESS { &pair } else { h };
    let request = Request { action: crate::confirm::action(h), each: crate::confirm::each_time(&h.op) };
    let before = REQUEST.replace(Some(request));
    let done = f();
    REQUEST.set(before);
    done
}

impl Agents {
    pub(super) fn new(log: crate::tpm::Log) -> Agents {
        Agents {
            log,
            #[cfg(test)]
            screen: Mutex::default(),
            links: Mutex::default(),
            next: Mutex::default(),
            asked: Mutex::default(),
        }
    }

    /// Whether this computer keeps owner keys in its chip, or why not.
    fn here(&self) -> Result<(), String> {
        #[cfg(test)]
        if self.screen.lock().unwrap().is_some() {
            return Ok(());
        }
        if !cfg!(target_os = "macos") {
            return Err("cbb has a way to such keys only on a Mac".into());
        }
        if crate::vault::Hardware::here(self.log.clone()).off {
            return Err("the hardware is turned off for the tests".into());
        }
        let version = crate::admin::os_version();
        let major = version.split('.').next().and_then(|n| n.parse::<u32>().ok());
        if major.is_none_or(|n| n < 26) {
            return Err(format!("it needs macOS 26 or later, and this is {version}"));
        }
        ownerkey::beside().map(|_| ()).ok_or_else(|| format!("{} is not beside cbb", ownerkey::PROGRAM))
    }

    /// Who is at the screen.
    fn person(&self) -> Option<u32> {
        #[cfg(test)]
        if let Some(person) = *self.screen.lock().unwrap() {
            return person;
        }
        peer::person_at_screen()
    }

    /// Serves an agent until it hangs up. Why it does not is for the agent's log.
    pub(super) fn serve(&self, mut answers: impl std::io::Read, out: UnixStream) -> Result<()> {
        let refused = |why: String| Error::msg(format!("the owner key is not in a chip here: {why}"));
        self.here().map_err(refused)?;
        crate::clients::check(&out).map_err(refused)?;
        let uid = peer::uid(&out).ok_or_else(|| refused("nobody says whose agent it is".into()))?;
        let link = Arc::new(Link { uid, out: Mutex::new(out), waits: Mutex::default() });
        self.links.lock().unwrap().push(link.clone());
        while let Ok(Some(answer)) = ownerkey::read::<Answer>(&mut answers) {
            let waits = link.waits.lock().unwrap().remove(&answer.id);
            // Whoever waited may be gone.
            waits.map(|w| w.send(answer).ok());
        }
        // Whoever waits hears that nobody answers any more.
        self.links.lock().unwrap().retain(|l| !Arc::ptr_eq(l, &link));
        link.waits.lock().unwrap().clear();
        Ok(())
    }

    /// The agent of the person at the screen, who is `whose` if that is given.
    fn link(&self, whose: Option<u32>) -> Result<Arc<Link>, ChipError> {
        let nobody = |why: &str| {
            let m = "The owner key is confirmed at this Mac's screen, and nobody is signed in there with CBB running. Sign in there, then try again.";
            ChipError::Failed(error::refused("owner/nobody", m).details(why))
        };
        let person = self.person().ok_or_else(|| nobody("nobody is at the screen"))?;
        if whose.is_some_and(|uid| uid != person) {
            let m = "The owner key belongs to another user of this Mac. Sign in as that user, then try again.";
            let why = format!("the user {person} is at the screen");
            return Err(ChipError::Failed(error::refused("owner/other_person", m).details(why)));
        }
        let links = self.links.lock().unwrap();
        let link = links.iter().rev().find(|l| l.uid == person).cloned();
        link.ok_or_else(|| nobody(&format!("no cbb agent of the user {person} is connected")))
    }

    /// Sends `ask` down `link` and waits for its answer up to `most`; None: it did
    /// not come.
    fn ask(&self, link: &Arc<Link>, mut ask: Ask, most: Duration) -> Result<Option<Answer>, ChipError> {
        let (tells, hears) = mpsc::channel();
        let id = {
            let mut asked = self.asked.lock().unwrap();
            let mut next = self.next.lock().unwrap();
            *next += 1;
            ask.id = *next;
            if ask.what == Do::Sign {
                *asked = Some((ask.id, link.clone()));
            }
            link.waits.lock().unwrap().insert(ask.id, tells);
            let sent = ownerkey::write(&mut *link.out.lock().unwrap(), &ask);
            sent.map_err(|e| ChipError::now(format!("cbb agent is gone: {e}")))?;
            ask.id
        };
        let answer = match hears.recv_timeout(most) {
            Ok(answer) => Ok(Some(answer)),
            Err(RecvTimeoutError::Timeout) => {
                self.take_back(id);
                Ok(None)
            }
            Err(RecvTimeoutError::Disconnected) => Err(ChipError::now("cbb agent ended before it answered")),
        };
        self.asked.lock().unwrap().take_if(|(asked, _)| *asked == id);
        answer
    }

    /// Takes the question `id` away, if it is the one that the person sees.
    fn take_back(&self, id: u64) {
        let asked = self.asked.lock().unwrap().take_if(|(asked, _)| *asked == id);
        if let Some((id, link)) = asked {
            let declined = Answer { id, outcome: Outcome::Declined, ..Answer::default() };
            link.waits.lock().unwrap().remove(&id).map(|w| w.send(declined).ok());
            let cancel = Ask { id, what: Do::Cancel, ..Ask::default() };
            let _ = ownerkey::write(&mut *link.out.lock().unwrap(), &cancel);
        }
    }
}

/// What the answer gives, or why nothing.
fn outcome(answer: Answer) -> Result<Answer, ChipError> {
    let why = answer.cause.as_ref().map_or_else(|| "it says no cause".into(), ToString::to_string);
    match answer.outcome {
        Outcome::Done => Ok(answer),
        Outcome::Declined => Err(ChipError::declined()),
        Outcome::Lost => Err(ChipError::lost("the Secure Enclave does not have this key")),
        Outcome::Unsupported => Err(ChipError::Unsupported(why)),
        Outcome::Failed => Err(ChipError::now(why)),
    }
}

fn bytes(text: &str) -> Result<Vec<u8>, ChipError> {
    b64::decode_str(text).ok_or_else(|| ChipError::now("the answer does not read"))
}

/// The chip, for the engine.
struct Chip(Weak<Service>);

impl Chip {
    fn service(&self) -> Result<Arc<Service>, ChipError> {
        self.0.upgrade().ok_or_else(ChipError::declined)
    }
}

impl OwnerChip for Chip {
    fn make(&self) -> Result<ChipKey, ChipError> {
        let agents = &self.service()?.agents;
        let link = agents.link(None)?;
        let made = agents.ask(&link, Ask { what: Do::Make, ..Ask::default() }, MAKES)?;
        let made = outcome(made.ok_or_else(|| ChipError::now("no key came in time"))?)?;
        let reference = serde_json::to_vec(&Reference { uid: link.uid, key: made.key.clone() });
        let reference = reference.map_err(|e| ChipError::now(e.to_string()))?;
        Ok(ChipKey { reference, public: bytes(&made.public_key)? })
    }

    fn sign(&self, reference: &[u8], content: &[u8], purpose: Purpose) -> Result<Vec<u8>, ChipError> {
        let s = self.service()?;
        let Reference { uid, key } = serde_json::from_slice(reference)
            .map_err(|e| ChipError::lost(format!("the reference of the key does not read: {e}")))?;
        let link = s.agents.link(Some(uid))?;
        let request = REQUEST.take();
        let each = request.as_ref().is_none_or(|r| r.each);
        let action = request.as_ref().map(|r| r.action.clone()).unwrap_or_default();
        REQUEST.set(request);
        let (purpose, action, ask_again) = match purpose {
            Purpose::Create => (For::Create, String::new(), true),
            Purpose::Move => (For::Move, String::new(), true),
            Purpose::Change => (For::Change, action, each),
        };
        let ask = Ask {
            what: Do::Sign,
            key,
            bytes: b64::encode(content),
            purpose: Some(purpose),
            action: action.clone(),
            ask_again,
            ..Ask::default()
        };
        // The pace of all prompts: a program that asks again and again wins nothing.
        let user = uid.to_string();
        let busy = |e: Error| ChipError::Failed(error::refused("owner/asking", e.message()));
        s.prompts.begin(&user, Instant::now()).map_err(busy)?;
        let signed =
            s.agents.ask(&link, ask, CONFIRMS).and_then(|a| a.map_or_else(|| Err(ChipError::declined()), outcome));
        let paced = match &signed {
            Err(ChipError::Failed(e)) if e.code == "owner/declined" => Err(Error::msg(crate::confirm::CANCELLED)),
            Err(_) => Err(Error::msg("the chip did not sign")),
            Ok(_) => Ok(()),
        };
        s.prompts.end(&user, &paced, Instant::now());
        let signature = bytes(&signed?.signature)?;
        let what = if action.is_empty() { "a change of the group".to_owned() } else { action };
        (s.log)(&cbb_core::said!("cbb: {} confirmed by the user {user} with the owner key at the screen", what));
        Ok(signature)
    }

    fn cancel(&self) {
        let Ok(s) = self.service() else { return };
        let asked = s.agents.asked.lock().unwrap().as_ref().map(|(id, _)| *id);
        asked.into_iter().for_each(|id| s.agents.take_back(id));
    }

    /// The chip keeps nothing itself: a key is gone with its reference.
    fn keep_only(&self, _: &[Vec<u8>]) {}
}

impl Service {
    /// The chip that makes owner keys here, or why there is none.
    pub(super) fn chip(self: &Arc<Self>) -> Result<Arc<dyn OwnerChip>, String> {
        self.agents.here()?;
        Ok(Arc::new(Chip(Arc::downgrade(self))))
    }

    /// Whether the owner key in the chip signs what `h` does, so that the person
    /// confirms it there and nowhere else.
    pub(super) fn chip_confirms(&self, h: &Header) -> bool {
        crate::confirm::owner_signs(&h.op) && self.owner_key() == cbb_engine::cpb::owner::IN_CHIP
    }

    /// Where the owner key is, on the main device.
    fn owner_key(&self) -> String {
        match self.engine().call(Op::GroupSnapshot(api::GroupSnapshot {})) {
            Ok(R::GroupSnapshot(g)) => g.owner_key,
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests;
