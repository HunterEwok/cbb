// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! AD, IN, JN and JI: a device joins the group (docs/bus-joining.md). AD and IN
//! are the screens of the device that lets it in, JN and JI those of the new
//! one. They follow one process of the engine after another: a code that the
//! person gives begins one in place of the one before.
//!
//! One request is under way at a time, as on MV. What the person gave is held
//! only until the engine took it, or until they said yes to what it is.

use cbb_api::v1::joining_screen::Step;
use cbb_api::v1::process_answer::Answer;
use cbb_api::v1::process_open::{AddDevice, AdmitRequest, Invite, Join, Kind, join::Code};
use cbb_api::v1::process_state::{Carried, Confirm, ShowCode, State, carried::Stage};
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{self, Button, Content, wait::What};
use cbb_api::v1::screen_open::Camera;
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, request::Op};
use zeroize::Zeroizing;

use crate::names::{self, ad, r#in as invite, ji, jn};
use crate::{Asks as AsksOf, Followed, Known, close, problem, wipe};

/// The core's own file: the library of the Mac app is without the core, and
/// the screens read the digits exactly as it does.
#[path = "../../core/src/bus/joining/digits.rs"]
mod digits;

/// The code of the engine for an invitation that the person has not agreed to.
const CONSENT: &str = "away/consent";
/// The code of the engine for a process that is gone.
const UNKNOWN: &str = "process/unknown";
/// The code of the engine for a network that is none of the group's.
const STRANGE: &str = "join/strange_network";

/// What the screen asked the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ask {
    /// To begin a process.
    Open(Begins),
    /// To take what the person decided.
    Answer,
    /// How the process stands.
    Next,
    /// What an invitation is.
    Read,
    /// To take this network as one of the group's.
    Trust,
    /// To end a process that is of no more use here.
    Close,
}

/// What a process begins with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Begins {
    /// What this device shows: its code, or an invitation.
    Own,
    /// What the person gave.
    Given,
    /// The invitation that the person agreed to.
    Invited,
    /// The new device whose code an admin brought.
    Request,
}

type Asks = AsksOf<Ask>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    Add,
    Invite,
    Join,
    JoinInvited,
}

/// What the person gave. It is erased when it goes, and says nothing of itself.
struct Given(Zeroizing<String>);

impl std::fmt::Debug for Given {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Given")
    }
}

#[derive(Debug)]
pub struct Joining {
    way: Way,
    /// The camera that this device has, and whether it is on.
    camera: Camera,
    reads: bool,
    /// The app reaches a watch, and opens the connection to it now.
    watches: bool,
    carries: bool,
    /// The name of this device.
    name: String,
    known: Known,
    /// The new device that the screen asks about.
    request: Option<String>,
    step: Step,
    process: Option<Followed>,
    /// What the engine has not answered.
    asked: Option<Ask>,
    waits: Option<What>,
    gone: bool,
    problem: Option<api::Error>,
    /// The same of the request under way, shown once the process says how it
    /// stands.
    trouble: Option<api::Error>,
    given: Option<Given>,
    /// The process joins by an invitation that the person agreed to.
    invited: bool,
    /// What the process shows, while it does.
    code: Option<ShowCode>,
    asks: Option<Confirm>,
    /// The version of the screen that showed this question first.
    asked_at: u64,
    fingerprint: String,
    /// The name of the new device.
    other: String,
    /// New devices do not find this one on the network it is on.
    strange: bool,
    /// The app has the person confirm the step at once: they pressed its button
    /// already, or gave the code of this very watch.
    now: bool,
    version: u64,
    drawn: Option<api::Screen>,
}

impl Joining {
    /// The screen `o.screen`; None for another one.
    pub fn open(o: api::ScreenOpen, known: Known) -> Option<(Joining, Asks)> {
        let way = match o.screen.as_str() {
            names::AD => Way::Add,
            names::IN => Way::Invite,
            names::JN => Way::Join,
            names::JI => Way::JoinInvited,
            _ => return None,
        };
        let request = Some(o.request.clone()).filter(|r| !r.is_empty()).or_else(|| known.request.clone());
        let mut screen = Joining {
            way,
            camera: o.camera(),
            reads: false,
            watches: o.carries,
            carries: false,
            name: o.name,
            known,
            request: request.filter(|_| way == Way::Add),
            step: Step::Waits,
            process: None,
            asked: None,
            waits: None,
            gone: false,
            problem: None,
            trouble: None,
            given: None,
            invited: false,
            code: None,
            asks: None,
            asked_at: 0,
            fingerprint: String::new(),
            other: String::new(),
            strange: false,
            now: false,
            version: 0,
            drawn: None,
        };
        let asks = screen.begin();
        Some((screen, asks))
    }

    pub fn name(&self) -> &'static str {
        match self.way {
            Way::Add => names::AD,
            Way::Invite => names::IN,
            Way::Join => names::JN,
            Way::JoinInvited => names::JI,
        }
    }

    /// What ends the process. The device that waits for the person hears a no,
    /// unless an admin brought its code: that one asks on in a notice.
    pub fn closes(self) -> Vec<Op> {
        let Some(Followed { id: process, version, .. }) = self.process else { return Vec::new() };
        let no = (self.step == Step::Asks && self.way == Way::Add && self.request.is_none())
            .then(|| answer(&process, version, Answer::Confirm(false)));
        no.into_iter().chain([close(process)]).collect()
    }

    fn admin(&self) -> bool {
        self.way == Way::Add && self.known.admin
    }

    fn ask(&mut self, ask: Ask, op: Op, waits: What) -> Asks {
        (self.asked, self.waits) = (Some(ask), Some(waits));
        vec![(ask, op)]
    }

    /// The screen as it opens, and after something ended.
    fn begin(&mut self) -> Asks {
        self.given = None;
        self.other.clear();
        let begins = match self.way {
            _ if self.request.is_some() => Begins::Request,
            Way::JoinInvited => return self.take(self.camera == Camera::First),
            Way::Add | Way::Join if self.camera == Camera::First && !self.admin() => return self.take(true),
            _ => Begins::Own,
        };
        self.start(begins)
    }

    /// The person gives a code next.
    fn take(&mut self, reads: bool) -> Asks {
        (self.step, self.waits, self.reads) = (Step::Take, None, reads);
        Vec::new()
    }

    /// Begins a process, in the place of the one before.
    fn start(&mut self, begins: Begins) -> Asks {
        let kind = match (self.way, begins) {
            (_, Begins::Request) => {
                Kind::AdmitRequest(AdmitRequest { request: self.request.clone().unwrap_or_default() })
            }
            (Way::Invite, _) => Kind::Invite(Invite::default()),
            (Way::Add, Begins::Own) => Kind::AddDevice(AddDevice::default()),
            (Way::Add, _) => {
                let given = self.text();
                let (joiner, digits) = if is_digits(&given) { (String::new(), given) } else { (given, String::new()) };
                Kind::AddDevice(AddDevice { joiner, digits, carries: self.watches, ..Default::default() })
            }
            (Way::Join | Way::JoinInvited, _) => {
                let code = match begins {
                    Begins::Own => Code::OwnCode(Default::default()),
                    Begins::Invited => Code::Invite(self.text()),
                    _ => Code::Qr(self.text()),
                };
                let consent = begins == Begins::Invited;
                Kind::Join(Join { name: self.name.clone(), consent, code: Some(code) })
            }
        };
        let replaces = self.process.as_ref().map(|p| p.id.clone()).unwrap_or_default();
        (self.step, self.code, self.invited, self.carries) = (Step::Waits, None, begins == Begins::Invited, false);
        self.other.clear();
        let waits = match begins {
            Begins::Given => What::Looks,
            Begins::Invited => What::Server,
            _ => What::Moment,
        };
        self.ask(Ask::Open(begins), Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), replaces }), waits)
    }

    /// What the person gave, for a request.
    fn text(&self) -> String {
        self.given.as_ref().map(|g| g.0.to_string()).unwrap_or_default()
    }

    /// Whether `text` is what the person gave, and it is not erased yet.
    pub fn holds(&self, text: &str) -> bool {
        self.given.as_ref().is_some_and(|g| *g.0 == text)
    }

    /// Asks how the process stands.
    fn stands(&mut self, waits: What) -> Asks {
        let Some(Followed { id: process, .. }) = self.process.clone() else { return self.begin() };
        self.ask(Ask::Next, Op::ProcessNext(api::ProcessNext { process, version: 0, timeout_ms: 0 }), waits)
    }

    fn give(&mut self, what: Answer) -> Asks {
        let Some(Followed { id: process, version, .. }) = self.process.clone() else { return Vec::new() };
        self.ask(Ask::Answer, answer(&process, version, what), What::Moment)
    }

    pub fn press(&mut self, mut p: api::ScreenPress) -> Asks {
        if !self.buttons().iter().any(|b| b.can && b.name == p.button) {
            wipe::press(&mut p);
            return Vec::new();
        }
        if matches!(p.button.as_str(), ad::ADD | invite::ACCEPT) && p.version < self.asked_at {
            self.problem = Some(problem("process/stale", "The question has changed. Look at it again."));
            return Vec::new();
        }
        self.problem = None;
        match (p.button.as_str(), p.with) {
            (ad::CODE | jn::CODE | ji::CODE, Some(With::Code(c))) => self.took(Zeroizing::new(c)),
            (ad::SCAN | jn::SCAN | ji::SCAN, _) => self.take(true),
            // It may show still.
            (ad::OWN_CODE | jn::OWN_CODE, _) if self.code.is_some() => {
                (self.step, self.reads) = (Step::Show, false);
                Vec::new()
            }
            (ad::OWN_CODE | jn::OWN_CODE, _) => {
                self.reads = false;
                self.start(Begins::Own)
            }
            (ad::SEND, _) => self.start(Begins::Given),
            (ji::JOIN, _) => self.start(Begins::Invited),
            (ji::DECLINE, _) => self.closed(),
            (jn::NEW_DIGITS, _) => self.give(Answer::Digits(true)),
            (ad::ADD | invite::ACCEPT, _) => self.give(Answer::Confirm(true)),
            (ad::REFUSE | invite::DECLINE, _) => self.give(Answer::Confirm(false)),
            (ad::TRUST, _) => self.ask(Ask::Trust, Op::NetworkHome(Default::default()), What::Moment),
            (ji::AGAIN | jn::AGAIN, _) if self.given.is_some() => self.start(Begins::Invited),
            (ad::AGAIN | jn::AGAIN | ji::AGAIN | invite::AGAIN, _) => self.begin(),
            _ => Vec::new(),
        }
    }

    /// The person gave `text`.
    fn took(&mut self, text: Zeroizing<String>) -> Asks {
        let text = Zeroizing::new(text.trim().to_owned());
        if text.is_empty() {
            return Vec::new();
        }
        if self.admin()
            && let Err(e) = of_new_device(&text)
        {
            // Nobody confirms what is no code.
            self.problem = Some(e);
            return Vec::new();
        }
        self.given = Some(Given(text));
        match self.way {
            Way::JoinInvited => {
                let read = api::ProcessReadInvite { invite: self.text() };
                self.ask(Ask::Read, Op::ProcessReadInvite(read), What::Moment)
            }
            _ if self.admin() => {
                (self.step, self.now) = (Step::Send, true);
                Vec::new()
            }
            _ => self.start(Begins::Given),
        }
    }

    pub fn answer(&mut self, ask: Ask, result: Option<R>, known: &Known) -> Asks {
        if ask == Ask::Close {
            // Nothing waits for it.
            return Vec::new();
        }
        self.asked = None;
        let waits = self.waits.unwrap_or(What::Moment);
        let result = match result {
            Some(R::Error(e)) => Err(e),
            other => Ok(other),
        };
        match (ask, result) {
            (Ask::Open(_), Ok(Some(R::ProcessOpen(o)))) => {
                self.process = Some(Followed::new(o.process));
                // It may be further already.
                self.stands(waits)
            }
            // The process before is over already.
            (Ask::Open(begins), Err(e)) if e.code == UNKNOWN && self.process.is_some() => {
                self.process = None;
                self.start(begins)
            }
            (Ask::Open(begins), Err(e)) => self.not_begun(begins, e),
            (Ask::Next, Ok(Some(R::ProcessState(s)))) => self.stand(s),
            (Ask::Next, Err(e)) if e.code == UNKNOWN => self.lost(known),
            (Ask::Next, Err(e)) => {
                self.trouble = None;
                self.ends(e)
            }
            (Ask::Read, Ok(_)) => {
                (self.step, self.waits) = (Step::Invitation, None);
                Vec::new()
            }
            (Ask::Read, Err(e)) => {
                (self.given, self.problem, self.waits) = (None, Some(e), None);
                Vec::new()
            }
            (Ask::Close, _) => Vec::new(),
            (Ask::Trust, Ok(_)) => self.start(Begins::Own),
            (Ask::Trust, Err(e)) if self.process.is_none() => {
                self.strange = true;
                self.over(Some(e))
            }
            (Ask::Answer | Ask::Trust, result) => {
                self.trouble = result.err();
                self.stands(What::Moment)
            }
            (Ask::Open(_) | Ask::Next, Ok(_)) => {
                self.ends(problem("engine/bug", "The engine's answer is not the one asked for."))
            }
        }
    }

    /// The engine began nothing. The process before may go on.
    fn not_begun(&mut self, begins: Begins, e: api::Error) -> Asks {
        match begins {
            Begins::Given if e.code == CONSENT => {
                (self.step, self.waits) = (Step::Invitation, None);
                Vec::new()
            }
            Begins::Given => {
                (self.given, self.problem) = (None, Some(e));
                self.take(self.reads)
            }
            _ => {
                self.request = None;
                self.strange = e.code == STRANGE;
                self.ends(e)
            }
        }
    }

    /// The screen gives up the process that it has.
    fn ends(&mut self, why: api::Error) -> Asks {
        let process = self.process.take();
        self.over(Some(why));
        process.into_iter().map(|p| (Ask::Close, close(p.id))).collect()
    }

    /// The engine has no such process any more, as after a restart.
    fn lost(&mut self, known: &Known) -> Asks {
        let why = self.trouble.take().filter(|e| e.code != UNKNOWN);
        if matches!(self.way, Way::Join | Way::JoinInvited) && known.in_group {
            (self.step, self.process, self.waits, self.given) = (Step::Done, None, None, None);
            return Vec::new();
        }
        let m = "This was interrupted. Begin again.";
        self.over(Some(why.unwrap_or_else(|| problem("join/interrupted", m))))
    }

    /// The process is over without the device.
    fn over(&mut self, why: Option<api::Error>) -> Asks {
        // Only an invitation that its server did not answer to is good still.
        if !self.invited || why.as_ref().is_none_or(|e| e.code.starts_with("join/")) {
            self.given = None;
        }
        (self.step, self.process, self.waits, self.problem) = (Step::Over, None, None, why);
        Vec::new()
    }

    fn closed(&mut self) -> Asks {
        (self.step, self.waits, self.given) = (Step::Closed, None, None);
        Vec::new()
    }

    fn only_waits(&mut self, what: What) -> Asks {
        (self.step, self.waits) = (Step::Waits, Some(what));
        Vec::new()
    }

    /// The process stands so now.
    fn stand(&mut self, s: api::ProcessState) -> Asks {
        if self.process.as_mut().is_some_and(|p| !p.stands_at(s.version)) {
            return self.stands(self.waits.unwrap_or(What::Moment));
        }
        (self.waits, self.code, self.strange) = (None, None, false);
        if let Some(State::Connecting(c)) = &s.state {
            self.carries = c.carried;
        }
        // The engine has it now, or told what was wrong with it.
        let unasked = matches!(&s.state, Some(State::Failed(f)) if f.error.as_ref().is_some_and(|e| e.code == CONSENT));
        if !self.invited && !unasked {
            self.given = None;
        }
        match s.state {
            Some(State::Starting(_)) => return self.only_waits(What::Moment),
            Some(State::Connecting(c)) if !c.name.is_empty() => {
                self.other = c.name;
                return self.only_waits(What::Adds);
            }
            Some(State::Connecting(_)) if self.invited => return self.only_waits(What::Server),
            Some(State::Connecting(_)) => return self.only_waits(What::Looks),
            Some(State::SentToRoot(_)) => return self.only_waits(What::MainAsks),
            Some(State::Carried(c)) => return self.carried(c),
            Some(State::ShowFingerprint(f)) => {
                (self.step, self.waits, self.fingerprint) = (Step::Fingerprint, Some(What::MainAsks), f.fingerprint);
                return Vec::new();
            }
            _ => {}
        }
        if let Some(trouble) = self.trouble.take() {
            self.problem = Some(trouble);
        }
        match s.state {
            Some(State::ShowCode(mut c)) => {
                if let Some(e) = c.digits_error.take() {
                    self.problem = Some(e);
                    c.digits.clear();
                }
                self.step = if self.reads { Step::Take } else { Step::Show };
                (self.strange, self.code) = (!c.strange.is_empty(), Some(c));
            }
            Some(State::Confirm(c)) => {
                if self.step != Step::Asks || self.asks.as_ref() != Some(&c) {
                    self.asked_at = self.version + 1;
                    // The engine knows the device by its key.
                    self.now = c.agreed;
                }
                self.other.clone_from(&c.name);
                (self.step, self.asks) = (Step::Asks, Some(c));
            }
            Some(State::NeedCode(_)) => return self.take(self.camera == Camera::First),
            Some(State::Done(d)) => {
                if let Some(device) = d.device.filter(|d| !d.name.is_empty()) {
                    self.other = device.name;
                }
                (self.step, self.problem, self.given) = (Step::Done, None, None);
            }
            Some(State::Failed(f)) => {
                let e = f.error.unwrap_or_else(|| problem("engine/bug", "It failed."));
                if unasked {
                    self.step = Step::Invitation;
                } else if f.retry {
                    self.problem = Some(e);
                    return self.take(self.reads);
                } else {
                    return self.over(Some(e));
                }
            }
            Some(State::Closed(c)) => {
                self.process = None;
                match c.reason.as_str() {
                    // The person said no.
                    "refused" if self.request.is_some() => return self.closed(),
                    "refused" if self.camera == Camera::First && self.way == Way::Add => return self.begin(),
                    "refused" => return self.over(None),
                    // Another program of this device, or its person there, goes on.
                    "replaced" => return self.closed(),
                    _ => {
                        let m = "This was interrupted. Begin again.";
                        return self.over(Some(api::Error { details: c.reason, ..problem("join/interrupted", m) }));
                    }
                }
            }
            _ => {
                return self.ends(problem("engine/bug", "The engine is at a step that this screen does not know."));
            }
        }
        Vec::new()
    }

    /// The code of an admin is so far.
    fn carried(&mut self, c: Carried) -> Asks {
        let what = match c.stage() {
            Stage::Waits => What::MainAway,
            Stage::Asks => What::MainAsks,
            Stage::Looks | Stage::Unspecified => What::MainLooks,
        };
        if let Some(main) = c.main.filter(|m| !m.name.is_empty()) {
            self.known.main_name = main.name;
        }
        self.other = c.name;
        self.only_waits(what)
    }

    pub fn event(&mut self, s: api::ProcessState) -> Asks {
        let newer = self.process.as_mut().is_some_and(|p| p.goes_on(&s));
        // What is under way ends with how the process stands.
        if newer && !self.gone && self.asked.is_none() { self.stand(s) } else { Vec::new() }
    }

    pub fn gone(&mut self) -> Asks {
        // A screen that ended has nothing to wait for.
        if !matches!(self.step, Step::Done | Step::Closed) {
            (self.gone, self.asked, self.waits) = (true, None, Some(What::Engine));
        }
        Vec::new()
    }

    pub fn back(&mut self) -> Asks {
        if !self.gone {
            return Vec::new();
        }
        (self.gone, self.waits) = (false, None);
        match self.step {
            Step::Done | Step::Closed | Step::Over => Vec::new(),
            _ if self.process.is_some() => self.stands(What::Moment),
            Step::Take | Step::Send | Step::Invitation => Vec::new(),
            _ => self.begin(),
        }
    }

    fn buttons(&self) -> Vec<Button> {
        let idle = self.asked.is_none() && self.waits.is_none();
        let one = |name: &str| Button { name: name.into(), can: idle, confirm: false };
        let confirmed = |name: &str| Button { confirm: true, ..one(name) };
        let (code, scan, own) = match self.way {
            Way::Add => (ad::CODE, ad::SCAN, (!self.admin()).then_some(ad::OWN_CODE)),
            Way::Join => (jn::CODE, jn::SCAN, Some(jn::OWN_CODE)),
            Way::JoinInvited | Way::Invite => (ji::CODE, ji::SCAN, None),
        };
        let scan = (self.camera != Camera::Unspecified && !self.reads).then(|| one(scan));
        let trust = (self.way == Way::Add && self.strange).then(|| one(ad::TRUST));
        match self.step {
            Step::Take => [Some(one(code)), own.map(one), scan].into_iter().flatten().collect(),
            Step::Show if self.way == Way::Invite => Vec::new(),
            Step::Show => {
                let none = self.code.as_ref().is_some_and(|c| c.digits.is_empty());
                let digits = (self.way == Way::Join && none).then(|| one(jn::NEW_DIGITS));
                [Some(one(code)), scan, digits, trust].into_iter().flatten().collect()
            }
            Step::Invitation => vec![one(ji::JOIN), one(ji::DECLINE)],
            Step::Send => vec![confirmed(ad::SEND), one(ad::CODE)],
            Step::Asks if self.way == Way::Invite => vec![confirmed(invite::ACCEPT), one(invite::DECLINE)],
            Step::Asks => vec![confirmed(ad::ADD), one(ad::REFUSE)],
            Step::Over => {
                let again = match self.way {
                    Way::Add => ad::AGAIN,
                    Way::Invite => invite::AGAIN,
                    Way::Join => jn::AGAIN,
                    Way::JoinInvited => ji::AGAIN,
                };
                [Some(one(again)), trust].into_iter().flatten().collect()
            }
            Step::Unspecified | Step::Waits | Step::Fingerprint | Step::Done | Step::Closed => Vec::new(),
        }
    }

    /// The screen, when it is another one than the app has.
    pub fn shown(&mut self) -> Option<api::Screen> {
        let step = self.step;
        let at = |is: Step| step == is;
        let content = api::JoiningScreen {
            step: step as i32,
            camera: at(Step::Take) && self.reads,
            admin: self.admin(),
            main: if self.admin() { self.known.main_name.clone() } else { String::new() },
            name: self.other.clone(),
            code: self.code.clone().filter(|_| at(Step::Show)),
            asks: self.asks.clone().filter(|_| at(Step::Asks)),
            fingerprint: if at(Step::Fingerprint) { self.fingerprint.clone() } else { String::new() },
            secret_path: at(Step::Show) && self.way == Way::Invite && self.known.secret_path,
            strange: self.strange && (at(Step::Show) || at(Step::Over)),
            carries: self.carries && (at(Step::Waits) || at(Step::Asks)),
        };
        let mut screen = api::Screen {
            name: self.name().into(),
            version: self.version,
            buttons: self.buttons(),
            problem: self.problem.clone(),
            wait: self.waits.map(|w| screen::Wait { what: w as i32 }),
            now: String::new(),
            content: Some(Content::Joining(content)),
        };
        let now = std::mem::take(&mut self.now);
        if !now && self.drawn.as_ref() == Some(&screen) {
            return None;
        }
        self.version += 1;
        screen.version = self.version;
        self.drawn = Some(screen.clone());
        if now {
            screen.now = if step == Step::Asks { ad::ADD } else { ad::SEND }.into();
        }
        Some(screen)
    }
}

fn answer(process: &str, version: u64, answer: Answer) -> Op {
    Op::ProcessAnswer(api::ProcessAnswer { process: process.into(), version, answer: Some(answer) })
}

/// Whether `text` has nothing but digits, by the core's own reading of them.
fn is_digits(text: &str) -> bool {
    digits::read(text).all(|d| d.is_some())
}

/// Whether `text` may be a new device's code or digits. The engine decides; this
/// is for an admin's person, who confirms it before the engine has it.
fn of_new_device(text: &str) -> Result<(), api::Error> {
    if is_digits(text) {
        let all = digits::read(text).count() == 8;
        let m = "These are not the digits of a new device. Type all that it shows.";
        return if all { Ok(()) } else { Err(problem("join/digits", m)) };
    }
    let text = text.get(..13).unwrap_or(text).to_ascii_lowercase();
    if text == "cbb://joiner?" {
        Ok(())
    } else if text.starts_with("cbb://watch?") {
        Err(problem("join/watch_main", "Only the main device adds a watch."))
    } else if text.starts_with("cbb://pair?") {
        Err(problem("join/group_code", "This is the code of a group. Scan it with the new device."))
    } else {
        Err(problem("join/not_code", "This is not a code of CBB."))
    }
}
