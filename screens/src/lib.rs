// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The shared logic of the apps' screens (docs/screens.md). An app hands
//! [`Screens`] what the person presses and what the engine says, sends the
//! engine the requests that come out, and draws the screens. Here is no
//! thread, no clock, no network and no disk: the same inputs make the same
//! outputs, which `examples/` has for every platform.
//!
//! Rights, reasons and what a device may do come from the engine; nothing
//! here works them out again. Keys pass through: a recovery key that the
//! person gives goes into the request, a new one from the engine into the
//! screen, and neither stays.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use cbb_api::v1::engine_hello_result::Role;
use cbb_api::v1::error::Kind;
use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen_input::Input;
use cbb_api::v1::send_screen::Row;
use cbb_api::v1::{self as api, event::Event as E, request::Op};

pub mod c;
mod copies;
mod create;
mod device;
mod files;
mod home;
mod joining;
mod leave;
mod mv;
pub mod names;
mod notices;
mod page;
mod send;
mod server;
mod wipe;

use page::Page;

pub use wipe::wipe;

/// The screens of one app.
#[derive(Debug, Default)]
pub struct Screens {
    known: Known,
    /// The ID of the last request.
    last: u64,
    /// The requests that the engine has not answered, and who asked.
    asked: BTreeMap<u64, For>,
    mv: Option<mv::Move>,
    /// The one of AD, IN, JN and JI that is open.
    joining: Option<joining::Joining>,
    cr: Option<create::Create>,
    lv: Option<leave::Leave>,
    fl: Option<files::Files>,
    sf: Option<send::Send>,
    dc: Option<device::Device>,
    ps: Option<device::Paste>,
    gc: Option<copies::Copies>,
    nt: Option<notices::Notices>,
    hm: Option<home::Home>,
    wh: Option<home::Why>,
    sv: Option<server::Server>,
}

/// The screens that stand on the state of the engine.
const PAGES: [&str; 7] = [names::DC, names::PS, names::GC, names::NT, names::HM, names::WH, names::SV];

/// What the engine said of the group last.
#[derive(Debug, Default, Clone)]
struct Known {
    in_group: bool,
    /// This device is the main one.
    main: bool,
    /// It is an admin.
    admin: bool,
    main_name: String,
    /// The group is closed.
    closed: bool,
    /// The names of the other devices.
    others: Vec<String>,
    /// Somebody kept the recovery key of the group.
    recovery: bool,
    /// The link of the group's server has a secret path.
    secret_path: bool,
    /// The new device that waits for the person of this main one.
    request: Option<String>,
    /// The names of all devices, by their IDs.
    names: BTreeMap<Vec<u8>, String>,
    /// The other devices that take files.
    takes: Vec<Row>,
    /// All of it.
    state: Arc<api::AppState>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum For {
    Mv(mv::Ask),
    Joining(joining::Ask),
    Cr(create::Ask),
    Lv(leave::Ask),
    Fl(files::Ask),
    /// One of [`PAGES`].
    Page(&'static str, page::Ask),
    /// A screen that was closed meanwhile: a process that begins ends at once.
    Nobody,
}

/// What a screen asks of the engine.
type Asks<A> = Vec<(A, Op)>;

fn bug(code: &str, message: &str, details: String) -> api::ScreenOutput {
    let kind = api::error::Kind::Bug as i32;
    let bug = api::Error { code: code.into(), kind, message: message.into(), details };
    api::ScreenOutput { bug: Some(bug), ..Default::default() }
}

impl Screens {
    /// Takes one input and says what follows from it.
    pub fn take(&mut self, input: api::ScreenInput) -> api::ScreenOutput {
        let Some(input) = input.input else { return api::ScreenOutput::default() };
        let mut asks = Vec::new();
        let known = self.known.clone();
        match input {
            Input::Open(o) if o.screen == names::MV => {
                self.leave(&mut asks);
                let (mv, first) = mv::Move::open(&known);
                self.mv = Some(mv);
                asks.extend(first.into_iter().map(|(ask, op)| (For::Mv(ask), op)));
            }
            Input::Open(o) if o.screen == names::CR => {
                self.leave_cr(&mut asks);
                self.cr = Some(create::Create::open(o.name));
            }
            Input::Open(o) if o.screen == names::LV => {
                self.leave_lv();
                self.lv = Some(leave::Leave::open(&known));
            }
            Input::Open(o) if o.screen == names::FL => self.open_fl(&mut asks),
            Input::Open(o) if o.screen == names::SF => {
                self.sf = Some(send::Send::open(o.files.unwrap_or_default(), &known));
            }
            Input::Open(o) if PAGES.contains(&o.screen.as_str()) => self.open_page(o, &mut asks),
            Input::Open(o) => {
                if let Some((screen, first)) = joining::Joining::open(o, known) {
                    self.leave_joining(&mut asks);
                    self.joining = Some(screen);
                    asks.extend(first.into_iter().map(|(ask, op)| (For::Joining(ask), op)));
                }
            }
            Input::Close(c) if c.screen == names::MV => self.leave(&mut asks),
            Input::Close(c) if c.screen == names::CR => self.leave_cr(&mut asks),
            Input::Close(c) if c.screen == names::LV => self.leave_lv(),
            Input::Close(c) if c.screen == names::FL => self.leave_fl(),
            Input::Close(c) if c.screen == names::SF => self.sf = None,
            Input::Close(c) if PAGES.contains(&c.screen.as_str()) => self.leave_page(&c.screen),
            Input::Close(c) if self.is_joining(&c.screen) => self.leave_joining(&mut asks),
            Input::Press(mut p) if !self.is_open(&p.screen) => wipe::press(&mut p),
            Input::Press(p) if p.screen == names::MV && p.button == names::mv::CANCEL => {
                if self.mv.as_ref().is_some_and(mv::Move::can_cancel) {
                    self.leave(&mut asks);
                }
            }
            Input::Press(p) if p.screen == names::MV => self.mv(&mut asks, |mv| mv.press(p)),
            Input::Press(p) if p.screen == names::CR && p.button == names::cr::CANCEL => {
                if self.cr.as_ref().is_some_and(create::Create::can_cancel) {
                    self.leave_cr(&mut asks);
                }
            }
            Input::Press(p) if p.screen == names::CR => self.cr(&mut asks, |cr| cr.press(p)),
            Input::Press(p) if p.screen == names::LV => self.lv(&mut asks, |lv| lv.press(&p)),
            Input::Press(p) if p.screen == names::FL => self.fl(&mut asks, |fl| fl.press(p, &known)),
            Input::Press(mut p) if p.screen == names::SF => match self.sf.as_mut().and_then(|sf| sf.press(&p)) {
                Some(files) => {
                    // FL shows them on their way.
                    if self.fl.is_none() {
                        self.open_fl(&mut asks);
                    }
                    self.fl(&mut asks, |fl| fl.send(files, &known));
                }
                None => wipe::press(&mut p),
            },
            Input::Press(p) if PAGES.contains(&p.screen.as_str()) => self.press_page(p, &mut asks),
            Input::Press(p) => self.joining(&mut asks, |j| j.press(p)),
            Input::Answer(a) => match self.asked.remove(&a.id) {
                Some(For::Mv(ask)) => self.mv(&mut asks, |mv| mv.answer(ask, a.result, &known)),
                Some(For::Joining(ask)) => self.joining(&mut asks, |j| j.answer(ask, a.result, &known)),
                Some(For::Cr(ask)) => self.cr(&mut asks, |cr| cr.answer(ask, a.result, &known)),
                Some(For::Lv(ask)) => self.lv(&mut asks, |lv| lv.answer(ask, a.result)),
                Some(For::Fl(ask)) => self.fl(&mut asks, |fl| fl.answer(ask, a.result)),
                Some(For::Page(name, ask)) => {
                    self.page(name, &mut asks, |page| page.answer(ask, a.result));
                    if let (true, Some(dc)) = (self.ps.as_ref().is_some_and(|ps| ps.done), &mut self.dc) {
                        dc.pasted();
                    }
                }
                Some(For::Nobody) => {
                    if let Some(R::ProcessOpen(o)) = a.result {
                        asks.push((For::Nobody, close(o.process)));
                    }
                }
                None => {}
            },
            Input::Event(e) => match e.event {
                Some(E::StateChanged(s)) => {
                    self.known = Known::of(&s);
                    if let Some(sf) = &mut self.sf {
                        sf.state(&self.known);
                    }
                    if let Some(dc) = &mut self.dc {
                        dc.pastes = self.ps.is_some();
                    }
                    let known = self.known.clone();
                    PAGES.iter().for_each(|name| self.page(name, &mut asks, |page| page.state(&known)));
                }
                Some(E::Process(p)) => {
                    self.joining(&mut asks, |j| j.event(p.clone()));
                    self.cr(&mut asks, |cr| cr.event(p.clone()));
                    self.mv(&mut asks, |mv| mv.event(p));
                }
                Some(e) => {
                    if let Some(fl) = &mut self.fl {
                        fl.event(e);
                    }
                }
                None => {}
            },
            Input::EngineGone(_) => {
                self.asked.clear();
                self.mv(&mut asks, mv::Move::gone);
                self.joining(&mut asks, joining::Joining::gone);
                self.cr(&mut asks, create::Create::gone);
                self.lv(&mut asks, leave::Leave::gone);
                self.fl(&mut asks, files::Files::gone);
                self.sf.iter_mut().for_each(|sf| sf.gone(true));
                self.pages().for_each(|(_, page)| page.gone(true));
            }
            Input::EngineBack(_) => {
                self.mv(&mut asks, mv::Move::back);
                self.joining(&mut asks, joining::Joining::back);
                self.cr(&mut asks, create::Create::back);
                self.lv(&mut asks, leave::Leave::back);
                self.fl(&mut asks, files::Files::back);
                self.sf.iter_mut().for_each(|sf| sf.gone(false));
                self.pages().for_each(|(_, page)| page.gone(false));
            }
            Input::Close(_) => {}
        }
        let requests = asks.into_iter().map(|(who, op)| self.request(who, op)).collect();
        let joining = self.joining.as_mut().and_then(joining::Joining::shown);
        let mv = self.mv.as_mut().and_then(mv::Move::shown);
        let cr = self.cr.as_mut().and_then(create::Create::shown);
        let lv = self.lv.as_mut().and_then(leave::Leave::shown);
        let sf = self.sf.as_mut().and_then(send::Send::shown);
        let fl = self.fl.as_mut().and_then(files::Files::shown);
        if let Some(nt) = &mut self.nt {
            nt.covered = self.dc.as_ref().map(|dc| dc.id.clone());
        }
        let pages: Vec<_> = self.pages().filter_map(|(_, page)| page.shown()).collect();
        let screens = [mv, joining, cr, lv, sf, fl].into_iter().flatten().chain(pages).collect();
        api::ScreenOutput { requests, screens, bug: None }
    }

    /// Takes one input, and says the defect that it ran into, if any.
    pub fn take_caught(&mut self, input: api::ScreenInput) -> api::ScreenOutput {
        self.caught(|s| s.take(input))
    }

    /// What `f` makes of the screens, or the defect that it ran into. The screens
    /// are closed then. What the engine said of the group stays, since it says it
    /// again only when it changes, and so does the count of the requests: an answer
    /// to one from before belongs to none of the later ones.
    fn caught(&mut self, f: impl FnOnce(&mut Self) -> api::ScreenOutput) -> api::ScreenOutput {
        catch_unwind(AssertUnwindSafe(|| f(self))).unwrap_or_else(|what| {
            *self = Screens { known: std::mem::take(&mut self.known), last: self.last, ..Screens::default() };
            let text = what.downcast_ref::<&str>().map(|s| (*s).to_owned());
            let text = text.or_else(|| what.downcast_ref::<String>().cloned());
            bug("screens/panic", "The screens had an error and closed.", text.unwrap_or_default())
        })
    }

    fn pages(&mut self) -> impl Iterator<Item = (&'static str, &mut dyn Page)> {
        fn one(page: &mut Option<impl Page + 'static>) -> Option<&mut dyn Page> {
            page.as_mut().map(|p| p as &mut dyn Page)
        }
        let all = [
            one(&mut self.dc),
            one(&mut self.ps),
            one(&mut self.gc),
            one(&mut self.nt),
            one(&mut self.hm),
            one(&mut self.wh),
            one(&mut self.sv),
        ];
        PAGES.into_iter().zip(all).filter_map(|(name, page)| Some((name, page?)))
    }

    fn page(&mut self, name: &str, asks: &mut Asks<For>, f: impl FnOnce(&mut dyn Page) -> page::Asks) {
        if let Some((name, page)) = self.pages().find(|(n, _)| *n == name) {
            asks.extend(f(page).into_iter().map(|(ask, op)| (For::Page(name, ask), op)));
        }
    }

    fn open_page(&mut self, o: api::ScreenOpen, asks: &mut Asks<For>) {
        /// Puts the new screen in its place.
        fn to<P>(place: &mut Option<P>, (page, first): (P, page::Asks)) -> page::Asks {
            *place = Some(page);
            first
        }
        self.leave_page(&o.screen);
        let known = self.known.clone();
        let (name, first) = match o.screen.as_str() {
            names::DC => (names::DC, to(&mut self.dc, device::Device::open(o.device, &known))),
            names::PS => (names::PS, to(&mut self.ps, device::Paste::open(o.device, &known))),
            names::GC => (names::GC, to(&mut self.gc, copies::Copies::open(&known))),
            names::NT => (names::NT, to(&mut self.nt, notices::Notices::open(o.closed, &known))),
            names::HM => (names::HM, to(&mut self.hm, home::Home::open(o.agreed, &known))),
            names::WH => (names::WH, to(&mut self.wh, home::Why::open(&known))),
            _ => (names::SV, to(&mut self.sv, server::Server::open(o.link, &known))),
        };
        asks.extend(first.into_iter().map(|(ask, op)| (For::Page(name, ask), op)));
    }

    /// The app leaves the screen: what it asked the engine goes on.
    fn leave_page(&mut self, name: &str) {
        match name {
            names::DC => self.dc = None,
            names::PS => self.ps = None,
            names::GC => self.gc = None,
            names::NT => self.nt = None,
            names::HM => self.hm = None,
            names::WH => self.wh = None,
            _ => self.sv = None,
        }
        let its = |who: &&mut For| matches!(who, For::Page(n, _) if *n == name);
        self.asked.values_mut().filter(its).for_each(|who| *who = For::Nobody);
    }

    fn press_page(&mut self, mut p: api::ScreenPress, asks: &mut Asks<For>) {
        let can = |page: &dyn Page, button: &str| page.buttons().iter().any(|b| b.can && b.name == button);
        if !self.pages().any(|(name, page)| name == p.screen && can(page, &p.button)) {
            return wipe::press(&mut p);
        }
        // The switches are those of HM.
        let (screen, button) = match p.button.as_str() {
            names::wh::ON => (names::HM, names::hm::ON),
            names::wh::INTERNET_ON => (names::HM, names::hm::INTERNET_ON),
            _ => {
                let screen = p.screen.clone();
                return self.page(&screen, asks, |page| page.press(p));
            }
        };
        let p = api::ScreenPress { screen: screen.into(), button: button.into(), ..Default::default() };
        if self.hm.as_ref().is_some_and(|hm| can(hm, button)) {
            self.page(names::HM, asks, |page| page.press(p));
        }
    }

    /// Whether `text`, which the person gave, is here still. Only the tests ask:
    /// it is hidden in what [`Debug`] writes.
    #[doc(hidden)]
    pub fn holds(&self, text: &str) -> bool {
        self.joining.as_ref().is_some_and(|j| j.holds(text)) || self.sv.as_ref().is_some_and(|sv| sv.holds(text))
    }

    fn mv(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut mv::Move) -> Asks<mv::Ask>) {
        if let Some(mv) = &mut self.mv {
            asks.extend(f(mv).into_iter().map(|(ask, op)| (For::Mv(ask), op)));
        }
    }

    fn cr(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut create::Create) -> Asks<create::Ask>) {
        if let Some(cr) = &mut self.cr {
            asks.extend(f(cr).into_iter().map(|(ask, op)| (For::Cr(ask), op)));
        }
    }

    fn lv(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut leave::Leave) -> Asks<leave::Ask>) {
        if let Some(lv) = &mut self.lv {
            asks.extend(f(lv).into_iter().map(|(ask, op)| (For::Lv(ask), op)));
        }
    }

    fn fl(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut files::Files) -> Asks<files::Ask>) {
        if let Some(fl) = &mut self.fl {
            asks.extend(f(fl).into_iter().map(|(ask, op)| (For::Fl(ask), op)));
        }
    }

    fn open_fl(&mut self, asks: &mut Asks<For>) {
        self.leave_fl();
        let (fl, first) = files::Files::open();
        self.fl = Some(fl);
        asks.extend(first.into_iter().map(|(ask, op)| (For::Fl(ask), op)));
    }

    /// The app leaves FL: what is on its way goes on, and nobody shows it.
    fn leave_fl(&mut self) {
        self.fl = None;
        self.asked.values_mut().filter(|who| matches!(who, For::Fl(_))).for_each(|who| *who = For::Nobody);
    }

    /// The person leaves CR: a process that makes a group ends without one.
    fn leave_cr(&mut self, asks: &mut Asks<For>) {
        let Some(cr) = self.cr.take() else { return };
        self.asked.values_mut().filter(|who| matches!(who, For::Cr(_))).for_each(|who| *who = For::Nobody);
        asks.extend(cr.closes().map(|op| (For::Nobody, op)));
    }

    /// The person leaves LV: nothing calls back what the engine does already.
    fn leave_lv(&mut self) {
        self.lv = None;
        self.asked.values_mut().filter(|who| matches!(who, For::Lv(_))).for_each(|who| *who = For::Nobody);
    }

    fn is_open(&self, screen: &str) -> bool {
        match screen {
            names::MV => self.mv.is_some(),
            names::CR => self.cr.is_some(),
            names::LV => self.lv.is_some(),
            names::FL => self.fl.is_some(),
            names::SF => self.sf.is_some(),
            _ if PAGES.contains(&screen) => match screen {
                names::DC => self.dc.is_some(),
                names::PS => self.ps.is_some(),
                names::GC => self.gc.is_some(),
                names::NT => self.nt.is_some(),
                names::HM => self.hm.is_some(),
                names::WH => self.wh.is_some(),
                _ => self.sv.is_some(),
            },
            _ => self.is_joining(screen),
        }
    }

    fn is_joining(&self, screen: &str) -> bool {
        self.joining.as_ref().is_some_and(|j| j.name() == screen)
    }

    fn joining(&mut self, asks: &mut Asks<For>, f: impl FnOnce(&mut joining::Joining) -> Asks<joining::Ask>) {
        if let Some(j) = &mut self.joining {
            asks.extend(f(j).into_iter().map(|(ask, op)| (For::Joining(ask), op)));
        }
    }

    /// The person leaves the screen of a device that joins.
    fn leave_joining(&mut self, asks: &mut Asks<For>) {
        let Some(j) = self.joining.take() else { return };
        self.asked.values_mut().filter(|who| matches!(who, For::Joining(_))).for_each(|who| *who = For::Nobody);
        asks.extend(j.closes().into_iter().map(|op| (For::Nobody, op)));
    }

    /// The person leaves MV: what it asks the engine meanwhile is nobody's.
    fn leave(&mut self, asks: &mut Asks<For>) {
        let Some(mv) = self.mv.take() else { return };
        self.asked.values_mut().filter(|who| matches!(who, For::Mv(_))).for_each(|who| *who = For::Nobody);
        asks.extend(mv.closes().map(|op| (For::Nobody, op)));
    }

    fn request(&mut self, who: For, op: Op) -> api::Request {
        self.last += 1;
        self.asked.insert(self.last, who);
        api::Request { api: cbb_api::API, id: self.last, op: Some(op), ..Default::default() }
    }
}

impl Known {
    fn of(s: &api::AppState) -> Known {
        let role = s.group.as_ref().map(|g| g.role());
        let asks = s.notices.iter().filter(|n| n.kind == "asks_to_join");
        Known {
            in_group: role.is_some(),
            main: role == Some(Role::Root),
            admin: role == Some(Role::Admin),
            main_name: s.group.as_ref().and_then(|g| g.root.as_ref()).map(|d| d.name.clone()).unwrap_or_default(),
            closed: s.why.iter().any(|w| w.code == "group_closed"),
            others: s.devices.iter().filter(|d| !d.self_ && !d.unlisted).map(shown_name).collect(),
            recovery: !s.notices.iter().any(|n| n.kind == "recovery_not_saved"),
            secret_path: s.internet.as_ref().and_then(|i| i.server.as_ref()).is_some_and(|s| s.secret_path),
            request: asks.filter_map(|n| n.args.get("request").cloned()).next(),
            names: s.devices.iter().map(|d| (d.id.clone(), shown_name(d))).collect(),
            takes: takes(s),
            state: Arc::new(s.clone()),
        }
    }

    /// What the engine says of an action on the device.
    fn allowed(&self, device: &[u8], action: &str) -> Option<&api::Allowed> {
        let all = self.state.can.as_ref()?.devices.iter().find(|c| c.device == device)?;
        all.actions.iter().find(|a| a.action == action)
    }

    fn may(&self, device: &[u8], action: &str) -> bool {
        self.allowed(device, action).is_some_and(|a| a.allowed)
    }

    /// The name that screens show for the device; empty for a strange one.
    fn name(&self, device: &[u8]) -> String {
        self.names.get(device).cloned().unwrap_or_default()
    }
}

/// The other devices that take files, now or once what is in the way goes.
fn takes(s: &api::AppState) -> Vec<Row> {
    let can = |d: &api::Device| {
        let all = s.can.as_ref()?.devices.iter().find(|c| c.device == d.id)?;
        all.actions
            .iter()
            .find(|a| a.action == "send_files")
            .filter(|a| a.allowed || matches!(a.why.as_str(), "offline" | "waiting"))
    };
    let row = |d: &api::Device| {
        let a = can(d)?;
        let device = api::DeviceRef { id: d.id.clone(), name: shown_name(d) };
        Some(Row { device: Some(device), can: a.allowed, why: a.why.clone() })
    };
    s.devices.iter().filter(|d| !d.self_).filter_map(row).collect()
}

/// The name that screens show for a device.
fn shown_name(d: &api::Device) -> String {
    if d.display_name.is_empty() { d.name.clone() } else { d.display_name.clone() }
}

/// The bytes that `s` writes in hex.
fn unhex(s: &str) -> Option<Vec<u8>> {
    let two = |p: &[u8]| std::str::from_utf8(p).ok().and_then(|t| u8::from_str_radix(t, 16).ok());
    let (pairs, rest) = s.as_bytes().as_chunks::<2>();
    pairs.iter().map(|p| two(p)).collect::<Option<Vec<u8>>>().filter(|_| rest.is_empty())
}

/// A process of the engine, and how far the screen has followed it.
#[derive(Debug, Clone)]
struct Followed {
    id: String,
    /// The version of the state that the screen stands at.
    version: u64,
    /// The newest one that an event told of.
    told: u64,
}

impl Followed {
    fn new(id: String) -> Followed {
        Followed { id, version: 0, told: 0 }
    }

    /// Whether `s` is a later state of this process. An event of the service
    /// names it by the start of its ID alone (docs/api.md, "One process in
    /// several programs").
    fn goes_on(&mut self, s: &api::ProcessState) -> bool {
        let named = self.id.strip_prefix(&s.process).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
        let newer = named && !s.process.is_empty() && s.version > self.version;
        if newer {
            self.told = self.told.max(s.version);
        }
        newer
    }

    /// The screen stands at this version now. False when an event told of a later
    /// one meanwhile: an answer and an event do not come in their order.
    fn stands_at(&mut self, version: u64) -> bool {
        self.version = version;
        version >= self.told
    }
}

fn close(process: String) -> Op {
    Op::ProcessClose(api::ProcessClose { process })
}

/// Why a step did not work, where the engine has no word of it.
fn problem(code: &str, message: &str) -> api::Error {
    let kind = if code == "engine/bug" { Kind::Bug } else { Kind::Refused };
    api::Error { code: code.into(), kind: kind as i32, message: message.into(), details: String::new() }
}
