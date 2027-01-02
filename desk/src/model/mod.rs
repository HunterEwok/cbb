// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the window and the icon in the tray show, and what they do: the state
//! of the engine as it sends it (docs/api.md, "The app's state"), the screens
//! of the shared logic, and the sheets over the window. Everything here runs
//! on the window's thread.
//!
//! A change shows at once, and what the engine has to do for it comes as a
//! future: `app.go(app.press(…))` lets it run.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use crate::api::{
    self, AppState, Device, DevicesArrange, DevicesViewResult, EngineBug, EngineBugAnswer, EngineHello,
    EngineHelloResult, Event, FilesScreen, GroupKeyLevel, GroupLifetimes, KeyLevel, Screen, ScreenFiles, ScreenOpen,
    SettingsGet, SettingsSet, StateGet, error, event, request::Op, response::Result as R, screen_input::Input,
    screen_press,
};
use crate::engine::{Away, Engine, Failure, Says, ask};
use crate::log::Log;
use crate::settings::Settings;
use crate::system::{PasteConsent, System};
use crate::{Later, aside, content, files, names, t, words};
use devices::Reads;
use logic::{Function, ScreenReads, done};
use sheet::{Kind, NewKey, Question, Sheet};
use shelves::Shelf;
use told::Teller;

pub mod devices;
pub mod joining;
pub mod logic;
pub mod sheet;
pub mod shelves;
pub mod told;
pub mod tray;

/// After so many defects of the shared logic its screens stay closed.
const MOST_DEFECTS: u32 = 10;
/// The engine is said to be away after so many tries, since a service that
/// only starts again is back before that.
const TRIES: u32 = 3;

/// Runs a future on the window's thread.
pub type Spawn = Box<dyn Fn(Later<()>)>;

pub struct App {
    me: Weak<App>,
    engine: Rc<dyn Engine>,
    function: RefCell<Box<dyn Function>>,
    spawn: Spawn,
    pub system: Rc<dyn System>,
    pub settings: Rc<Settings>,
    pub log: Rc<Log>,
    pub tell: Teller,
    changed: Listeners,
    window_asked: Listeners,

    screens: RefCell<HashMap<String, Rc<Screen>>>,
    opening: RefCell<HashSet<String>>,
    sheets: RefCell<Vec<Sheet>>,
    last_sheet: Cell<u64>,

    hello: RefCell<Option<Rc<EngineHelloResult>>>,
    state: RefCell<Option<Rc<AppState>>>,
    shelves: RefCell<Rc<Vec<Shelf>>>,
    devices: RefCell<Rc<Vec<Device>>>,
    custom_order: Cell<bool>,

    problem: RefCell<Option<String>>,
    message: RefCell<Option<String>>,
    covering: RefCell<Option<String>>,
    new_key: RefCell<Option<Rc<NewKey>>>,
    busy: Cell<bool>,
    highlights_add: Cell<bool>,

    /// How many times a defect of the logic closed the screens.
    defects: Cell<u32>,
    /// The tries that did not reach the engine, one after the other.
    gone: Cell<u32>,
    asking_bug: Cell<bool>,
    chosen: RefCell<Option<String>>,
    open_device: RefCell<Option<String>>,
    saving: Cell<bool>,
    /// The files that did not save: they wait for the app to start again, not for the next try.
    unsaved: RefCell<HashSet<Vec<u8>>>,
    /// How things stood when the last action failed, while its message shows.
    failed_in: RefCell<Option<String>>,
    link: RefCell<Option<String>>,
    /// A YubiKey takes the key: the sheet stays, to be printed too.
    seals: Cell<bool>,
    /// The administrator allowed all that this device needs in the group it joins.
    allowed_all: Cell<bool>,
    /// What follows once the engine left the group.
    leaving: RefCell<Option<futures_channel::oneshot::Receiver<()>>>,
}

/// Who hears of a change.
#[derive(Default)]
struct Listeners(RefCell<Vec<Rc<dyn Fn()>>>);

impl Listeners {
    fn add(&self, hears: impl Fn() + 'static) {
        self.0.borrow_mut().push(Rc::new(hears));
    }

    fn tell(&self) {
        let all = self.0.borrow().clone();
        all.iter().for_each(|hears| hears());
    }
}

impl App {
    pub fn new(
        engine: Rc<dyn Engine>,
        function: Box<dyn Function>,
        system: Rc<dyn System>,
        settings: Rc<Settings>,
        log: Rc<Log>,
        spawn: Spawn,
    ) -> Rc<App> {
        Rc::new_cyclic(|me| App {
            me: me.clone(),
            engine,
            function: RefCell::new(function),
            spawn,
            system,
            tell: Teller::new(settings.clone(), log.clone()),
            settings,
            log,
            changed: Listeners::default(),
            window_asked: Listeners::default(),
            screens: RefCell::default(),
            opening: RefCell::default(),
            sheets: RefCell::default(),
            last_sheet: Cell::default(),
            hello: RefCell::default(),
            state: RefCell::default(),
            shelves: RefCell::default(),
            devices: RefCell::default(),
            custom_order: Cell::default(),
            problem: RefCell::default(),
            message: RefCell::default(),
            covering: RefCell::default(),
            new_key: RefCell::default(),
            busy: Cell::default(),
            highlights_add: Cell::default(),
            defects: Cell::default(),
            gone: Cell::default(),
            asking_bug: Cell::default(),
            chosen: RefCell::default(),
            open_device: RefCell::default(),
            saving: Cell::default(),
            unsaved: RefCell::default(),
            failed_in: RefCell::default(),
            link: RefCell::default(),
            seals: Cell::default(),
            allowed_all: Cell::default(),
            leaving: RefCell::default(),
        })
    }

    fn shared(&self) -> Rc<App> {
        self.me.upgrade().expect("an app lives in its Rc")
    }

    /// Lets a future of the app run.
    pub fn go(&self, future: impl Future<Output = ()> + 'static) {
        (self.spawn)(Box::pin(future));
    }

    // MARK: What shows

    /// Something that shows changed.
    pub fn on_changed(&self, hears: impl Fn() + 'static) {
        self.changed.add(hears);
    }

    /// The window is asked for, by a link, a notification or the first start without a group.
    pub fn on_window_asked(&self, hears: impl Fn() + 'static) {
        self.window_asked.add(hears);
    }

    pub fn ask_window(&self) {
        self.window_asked.tell();
    }

    fn show(&self) {
        self.changed.tell();
    }

    /// What `engine.hello` said; nothing until the engine answered.
    pub fn hello(&self) -> Option<Rc<EngineHelloResult>> {
        self.hello.borrow().clone()
    }

    /// Whether the engine can do it (docs/api.md, "Capabilities").
    pub fn can(&self, capability: &str) -> bool {
        self.hello.borrow().as_ref().is_some_and(|h| h.capabilities.iter().any(|c| c == capability))
    }

    /// This device may hold a group: make one, or take it over with its
    /// recovery key. The engine of a sandbox holds none.
    pub fn may_hold(&self) -> bool {
        self.can("group.create")
    }

    /// The engine is in this app, not in the service.
    pub fn inside(&self) -> bool {
        self.hello.borrow().as_ref().is_some_and(|h| h.place == "inapp")
    }

    /// The state of the engine; nothing until it answered.
    pub fn state(&self) -> Option<Rc<AppState>> {
        self.state.borrow().clone()
    }

    /// Why the engine is out of reach; nothing while it answers.
    pub fn problem(&self) -> Option<String> {
        self.problem.borrow().clone()
    }

    /// What came of the last action.
    pub fn message(&self) -> Option<String> {
        self.message.borrow().clone()
    }

    /// An action runs, and no other begins.
    pub fn busy(&self) -> bool {
        self.busy.get()
    }

    /// What covers the window while a change of the whole of it runs, as "Leaving the group…".
    pub fn covering(&self) -> Option<String> {
        self.covering.borrow().clone()
    }

    /// The group was just made here: "+" is highlighted until it is pressed (CR6).
    pub fn highlights_add(&self) -> bool {
        self.highlights_add.get()
    }

    pub fn new_key(&self) -> Option<Rc<NewKey>> {
        self.new_key.borrow().clone()
    }

    pub fn sheets(&self) -> Vec<Sheet> {
        self.sheets.borrow().clone()
    }

    /// The tiles in the order of the person, this device first.
    pub fn shelves(&self) -> Rc<Vec<Shelf>> {
        self.shelves.borrow().clone()
    }

    /// Each device of the group once, in the order of the tiles.
    pub fn devices(&self) -> Rc<Vec<Device>> {
        self.devices.borrow().clone()
    }

    pub fn custom_order(&self) -> bool {
        self.custom_order.get()
    }

    pub fn in_group(&self) -> bool {
        self.state().is_some_and(|s| !group(&s).is_empty())
    }

    pub fn this(&self) -> Option<Device> {
        self.devices().iter().find(|d| d.self_).cloned()
    }

    pub fn others(&self) -> Vec<Device> {
        self.devices().iter().filter(|d| !d.self_).cloned().collect()
    }

    pub fn is_root(&self) -> bool {
        self.this().is_some_and(|d| d.root)
    }

    pub fn is_admin(&self) -> bool {
        self.this().is_some_and(|d| d.root || d.admin)
    }

    /// The group is closed and this device still in it, so that the devices that were off learn it.
    pub fn group_closed(&self) -> bool {
        self.in_group() && self.state().is_some_and(|s| s.why.iter().any(|w| w.code == "group_closed"))
    }

    /// Leaving means closing: this is the main device of a group with other devices.
    pub fn closes(&self) -> bool {
        self.is_root() && !self.group_closed() && !self.others().is_empty()
    }

    /// The version that the group passed around, when this device runs an older one; empty otherwise.
    pub fn update(&self) -> String {
        let state = self.state().filter(|_| self.system.updates_itself());
        state.and_then(|s| s.engine.as_ref().map(|e| e.update.clone())).unwrap_or_default()
    }

    /// The command with which the person updates, where a package manager installed CBB.
    pub fn update_command(&self) -> String {
        self.state().and_then(|s| s.engine.as_ref().map(|e| e.update_command.clone())).unwrap_or_default()
    }

    // MARK: The engine

    /// Begins the engine; what it says comes into the window's thread.
    pub fn start(&self) {
        let (send, mut said) = futures_channel::mpsc::unbounded();
        // The other end goes with the app.
        self.engine.start(Box::new(move |says| _ = send.unbounded_send(says)));
        let me = self.me.clone();
        self.go(async move {
            while let Ok(says) = said.recv().await {
                let Some(app) = me.upgrade() else { return };
                app.took(says);
            }
        });
    }

    fn took(&self, says: Says) {
        match says {
            Says::Back => {
                self.gone.set(0);
                let app = self.shared();
                self.go(async move { app.back().await });
            }
            Says::Gone(why) => {
                let before = self.gone.replace(self.gone.get() + 1);
                if before == 0 {
                    self.later(Input::EngineGone(api::screen_input::EngineGone {}));
                }
                if self.state().is_none() || before + 1 >= TRIES {
                    let why = why.unwrap_or_else(|| Failure::Away(Away::Broken, "the connection ended".into()));
                    // Said again after every try, and logged once.
                    let text = if self.problem().is_none() { self.tell.error(&why) } else { self.tell.again(&why) };
                    self.problem.replace(Some(text));
                }
            }
            Says::Came(e) => match *e {
                Event { event: Some(event::Event::StateChanged(state)) } => self.take_state(state),
                e => self.logic_event(e),
            },
        }
        self.show();
    }

    async fn back(&self) {
        self.refresh().await;
        // The screens go on with the state of now.
        self.later(Input::EngineBack(api::screen_input::EngineBack {}));
        self.open_files().await;
        self.show();
    }

    /// Reads the whole state anew: when the engine is there again, and after an action.
    pub async fn refresh(&self) {
        let problem = self.read().await.err().map(|e| self.tell.error(&e));
        self.problem.replace(problem);
        self.show();
    }

    async fn read(&self) -> Result<(), Failure> {
        let R::EngineHello(hello) = ask(&*self.engine, Op::EngineHello(EngineHello::default())).await? else {
            return Err(Failure::other_answer("engine.hello"));
        };
        self.hello.replace(Some(Rc::new(hello)));
        let R::State(state) = ask(&*self.engine, Op::StateGet(StateGet {})).await? else {
            return Err(Failure::other_answer("state.get"));
        };
        self.take_state(state);
        Ok(())
    }

    /// Shows a revision of the state; one older than the shown is dropped.
    fn take_state(&self, state: AppState) {
        let before = self.state();
        let old = before.as_ref().is_some_and(|shown| shown.epoch == state.epoch && shown.revision > state.revision);
        if self.hello().is_none() || old {
            return;
        }
        let state = Rc::new(state);
        self.state.replace(Some(state.clone()));
        self.logic_event(Event { event: Some(event::Event::StateChanged((*state).clone())) });
        if self.in_group() {
            self.arranged(&state.view.clone().unwrap_or_default());
        } else {
            self.arranged(&DevicesViewResult::default());
        }
        if self.failed_in.borrow().as_ref().is_some_and(|then| *then != self.situation()) {
            // A refusal says how things stood, as before the internet was on.
            self.message.replace(None);
            self.failed_in.replace(None);
        }
        self.stay();
        self.follow();
        self.notify_refusals();
        let bug = state.engine.as_ref().is_some_and(|e| e.bug);
        if bug && !self.asking_bug.get() && !self.sheets().iter().any(|s| matches!(*s.kind, Kind::Bug(_))) {
            self.asking_bug.set(true);
            let app = self.shared();
            self.go(async move { app.ask_bug().await });
        }
        if before.is_none() && !self.in_group() {
            self.ask_window();
        }
        if before.is_some_and(|b| !group(&b).is_empty()) && !self.in_group() {
            // What belongs to the group goes with it.
            self.close_where(|k| matches!(k, Kind::Settings | Kind::Server(_) | Kind::Copies | Kind::Why));
        }
        self.open_waiting_link();
        self.show();
    }

    fn arranged(&self, view: &DevicesViewResult) {
        let state = self.state().filter(|_| self.in_group());
        let shelves = shelves::of(view, state.as_ref().map_or(&[], |s| &s.devices[..]));
        self.devices.replace(Rc::new(shelves::flat(&shelves)));
        self.shelves.replace(Rc::new(shelves));
        self.custom_order.set(view.custom);
    }

    // MARK: The screens

    /// Hands the press of a button to the logic. The future ends once the
    /// engine answered all that followed.
    pub fn press(&self, screen: &str, button: &str, with: Option<screen_press::With>) -> Later<()> {
        if self.screen(screen).is_some_and(|s| s.can(button)) { self.logic_press(screen, button, with) } else { done() }
    }

    /// The same for a press whose outcome shows in the screen, so that the last message goes.
    pub fn say(&self, screen: &str, button: &str, with: Option<screen_press::With>) -> Later<()> {
        self.message.replace(None);
        self.show();
        self.press(screen, button, with)
    }

    /// Why the last step of a screen did not work, in the app's words.
    pub fn problem_of(&self, screen: Option<&Screen>) -> Option<String> {
        let screen = screen?;
        let problem = screen.problem.as_ref()?;
        let text = match problem.code.strip_prefix("command/") {
            _ if screen.name == names::DC && problem.code == "api/args" => Some(t!("A name has 1 to 64 characters.")),
            Some(why) => {
                let stays = content!(Some(screen), Device).is_some_and(|d| d.stays);
                Some(told::command(if stays { "stays" } else { why }, &about(screen)))
            }
            None => None,
        };
        // The logic wrote the cause into the log.
        Some(self.tell.told(text, problem))
    }

    /// Why files did not go to this device.
    pub fn problem_to(&self, problem: &api::Error, device: &str) -> String {
        self.tell.told(problem.code.strip_prefix("command/").map(|why| told::command(why, device)), problem)
    }

    fn open_screen(&self, open: ScreenOpen) -> Later<()> {
        let name = open.screen.clone();
        self.opening.borrow_mut().insert(name.clone());
        let opens = self.logic_open(open);
        let app = self.shared();
        Box::pin(async move {
            opens.await;
            app.opening.borrow_mut().remove(&name);
        })
    }

    /// Whether a screen that is open all the time is to be opened.
    fn is_missing(&self, name: &str) -> bool {
        self.screen(name).is_none() && !self.opening.borrow().contains(name) && self.defects.get() < MOST_DEFECTS
    }

    fn screen_changed(&self, name: &str) {
        if let Some(screen) = self.screen(name) {
            match name {
                names::AD | names::IN | names::JN | names::JI => self.joining_changed(&screen),
                names::CR => self.create_changed(&screen),
                names::MV => self.move_changed(&screen),
                names::LV => self.leave_changed(&screen),
                names::HM => {
                    if let Some(home) = content!(Some(&*screen), Home) {
                        if home.agreed {
                            self.settings.set_agreed_internet(true);
                        }
                        self.ask_internet(home.asks);
                    }
                }
                names::NT => {
                    if let Some(notices) = content!(Some(&*screen), Notices) {
                        self.settings.set_closed_notices(notices.closed.clone());
                    }
                }
                names::WH if content!(Some(&*screen), Why).is_some_and(|w| w.over) => {
                    self.close_where(|k| matches!(k, Kind::Why));
                }
                names::FL => self.files_changed(&screen),
                _ => {}
            }
            if !screen.now.is_empty() {
                // The person pressed it already, by what they gave before.
                self.go(self.press(name, &screen.now, None));
            }
        }
        self.show();
    }

    /// A defect of the shared logic closed its screens: what shows them goes, and the person reads why.
    fn screens_broke(&self, why: &api::Error) {
        self.defects.set(self.defects.get() + 1);
        self.sheets.borrow_mut().retain(|s| s.kind.opens().is_none());
        self.covering.replace(None);
        self.new_key.replace(None);
        self.open_device.replace(None);
        self.message.replace(Some(self.tell.told(None, why)));
        if self.defects.get() < MOST_DEFECTS {
            let app = self.shared();
            self.go(async move {
                app.open_files().await;
                app.stay();
                app.follow();
                app.show();
            });
        }
        self.show();
    }

    /// HM and NT are open for as long as this device is in a group; what the
    /// person said in them once the app keeps.
    fn stay(&self) {
        for name in [names::HM, names::NT] {
            if !self.in_group() {
                if self.screen(name).is_some() {
                    self.go(self.logic_close(name));
                }
            } else if self.is_missing(name) {
                self.go(self.open_screen(ScreenOpen {
                    screen: name.to_owned(),
                    agreed: self.settings.agreed_internet(),
                    closed: self.settings.closed_notices(),
                    ..Default::default()
                }));
            }
        }
    }

    /// The question before this device syncs over the internet for the first
    /// time (HM8), over whatever screen asked for it.
    fn ask_internet(&self, asks: bool) {
        let shown =
            self.sheets().into_iter().find(|s| matches!(&*s.kind, Kind::Question(q) if q.id == names::hm::AGREE));
        match shown {
            None if asks => {
                self.close_where(|k| matches!(k, Kind::Why));
                let (yes, no) = (self.shared(), self.shared());
                let question =
                    Question::new(names::hm::AGREE, t!("Turn sync over the internet on?"), t!("Turn on"), move |_| {
                        yes.go(yes.say(names::HM, names::hm::AGREE, None))
                    });
                let text = t!(
                    "When this device is not on the local network, it syncs through the group's server, encrypted end to end."
                );
                self.ask(question.text(text).or_else(move |_| no.go(no.say(names::HM, names::hm::DECLINE, None))));
                self.ask_window();
            }
            Some(shown) if !asks => _ = self.remove(shown.number),
            _ => {}
        }
    }

    // MARK: The sheets

    /// Opens a sheet over what shows.
    pub fn open(&self, kind: Kind) {
        if matches!(kind, Kind::Join(_) | Kind::JoinNotice(_)) {
            self.close_where(|k| matches!(k, Kind::Join(_) | Kind::JoinNotice(_)));
        }
        if matches!(&kind, Kind::Join(j) if matches!(j.screen, names::AD | names::IN)) {
            self.highlights_add.set(false);
        }
        if !matches!(kind, Kind::Question(_)) {
            // One of a kind: two would share a screen of the logic.
            self.close_where(|k| std::mem::discriminant(k) == std::mem::discriminant(&kind));
        }
        let opens = kind.opens();
        if opens.is_some() {
            self.message.replace(None);
        }
        self.last_sheet.set(self.last_sheet.get() + 1);
        let sheet = Sheet { number: self.last_sheet.get(), kind: Rc::new(kind) };
        self.sheets.borrow_mut().push(sheet.clone());
        self.show();
        let Some(opens) = opens else { return };
        let opened = self.open_screen(opens);
        let app = self.shared();
        self.go(async move {
            opened.await;
            if let Kind::Join(sheet::Join { screen, code: Some(code), .. }) = &*sheet.kind
                && app.has_sheet(sheet.number)
            {
                let button = if let Kind::Join(j) = &*sheet.kind { j.code_button() } else { "" };
                app.press(screen, button, Some(screen_press::With::Code(code.clone()))).await;
            }
            app.show();
        });
    }

    pub fn ask(&self, question: Question) {
        self.open(Kind::Question(question));
    }

    fn has_sheet(&self, number: u64) -> bool {
        self.sheets.borrow().iter().any(|s| s.number == number)
    }

    fn remove(&self, number: u64) -> bool {
        let before = self.sheets.borrow().len();
        self.sheets.borrow_mut().retain(|s| s.number != number);
        before != self.sheets.borrow().len()
    }

    /// The person said yes to a question, with what they typed.
    pub fn answer(&self, sheet: &Sheet, typed: &str) {
        if let Kind::Question(question) = &*sheet.kind
            && self.remove(sheet.number)
        {
            self.show();
            question.answer(typed.to_owned());
        }
    }

    /// The person leaves a sheet; one that may not be left now stays.
    pub fn leave(&self, sheet: &Sheet) {
        if !self.may_leave(&sheet.kind) || !self.has_sheet(sheet.number) {
            return;
        }
        match &*sheet.kind {
            Kind::Question(question) => {
                self.remove(sheet.number);
                self.show();
                question.decline();
            }
            Kind::Bug(_) => self.go(self.answer_bug(false, false)),
            _ => self.close(sheet),
        }
    }

    pub fn may_leave(&self, kind: &Kind) -> bool {
        let can = |screen, button| self.screen(screen).is_none_or(|s| s.can(button));
        match kind {
            // A recovery key goes only with the person's word that it is kept.
            Kind::Create => self.new_key().is_none() && can(names::CR, names::cr::CANCEL),
            Kind::Move => can(names::MV, names::mv::CANCEL),
            _ => true,
        }
    }

    fn close(&self, sheet: &Sheet) {
        if !self.remove(sheet.number) {
            return;
        }
        if matches!(*sheet.kind, Kind::Create | Kind::Move) {
            self.new_key.replace(None);
        }
        if let Some(open) = sheet.kind.opens() {
            self.go(self.logic_close(&open.screen));
        }
        self.show();
    }

    fn close_where(&self, which: impl Fn(&Kind) -> bool) {
        self.sheets().iter().filter(|s| which(&s.kind)).for_each(|s| self.close(s));
    }

    // MARK: A device

    /// The device whose card shows: the one chosen last while it is in the
    /// group, else this one.
    pub fn selected(&self) -> Option<String> {
        let chosen = self.chosen.borrow().clone().filter(|c| self.devices().iter().any(|d| d.id_hex() == *c));
        chosen.or_else(|| self.this().map(|d| d.id_hex()))
    }

    pub fn select(&self, device: &str) {
        self.chosen.replace(Some(device.to_owned()));
        self.follow();
        self.show();
    }

    /// DC is open for the selected device.
    fn follow(&self) {
        let id = self.selected().filter(|_| self.in_group());
        if *self.open_device.borrow() == id {
            return;
        }
        self.open_device.replace(id.clone());
        self.go(match id {
            None => self.logic_close(names::DC),
            Some(id) => self.open_screen(ScreenOpen {
                screen: names::DC.to_owned(),
                device: files::unhex(&id),
                ..Default::default()
            }),
        });
    }

    /// Mutes a device from its tile, for so long, 0 for until it is unmuted, or unmutes it (HM11).
    pub fn mute(&self, device: &str, on: bool, for_ms: u64) -> Later<()> {
        let mute = screen_press::Mute { device: files::unhex(device), on, for_ms };
        self.press(names::HM, names::hm::MUTE, Some(screen_press::With::Mute(mute)))
    }

    /// Changes the order of the tiles or the collections.
    pub fn arrange(&self, change: DevicesArrange) {
        let app = self.shared();
        self.go(async move {
            match ask(&*app.engine, Op::DevicesArrange(change)).await {
                Ok(R::DevicesView(view)) => app.arranged(&view),
                other => {
                    let e = other.err().unwrap_or_else(|| Failure::other_answer("devices.arrange"));
                    let text = t!("The tiles stay as they were: that change does not fit.");
                    app.message.replace(Some(app.tell.error_as(&e, Some(text))));
                }
            }
            app.show();
        });
    }

    // MARK: Files for another device (FL)

    fn open_files(&self) -> Later<()> {
        if !self.is_missing(names::FL) {
            return done();
        }
        self.open_screen(ScreenOpen { screen: names::FL.to_owned(), ..Default::default() })
    }

    /// Lets the person choose files for the device (DC8).
    pub async fn pick_for(&self, device: String, folder: bool) {
        let files = self.system.pick_files(folder).await;
        if !files.is_empty() {
            self.send(files, device).await;
        }
    }

    /// Sends files and folders to a device (FL10).
    pub async fn send(&self, paths: Vec<PathBuf>, device: String) {
        self.message.replace(None);
        match aside(move || files::tree::parts(&paths)).await {
            Ok(parts) => {
                let files = ScreenFiles { device: files::unhex(&device), parts, ..Default::default() };
                self.press(names::FL, names::fl::SEND, Some(screen_press::With::Files(files))).await;
            }
            Err(refused) => _ = self.message.replace(Some(self.tell.error(&Failure::Files(refused)))),
        }
        self.show();
    }

    /// The engine inside the app leaves files that came to the app, which puts
    /// them into Downloads at once; the service does that by itself.
    fn files_changed(&self, screen: &Screen) {
        if self.saving.get() || !self.inside() || !screen.can(names::fl::OPEN) {
            return;
        }
        let Some(files) = content!(Some(screen), Files) else { return };
        let Some(came) = files.came.iter().find(|c| !self.unsaved.borrow().contains(&c.id)) else { return };
        self.saving.set(true);
        let (app, came) = (self.shared(), came.clone());
        self.go(async move {
            let folder = app.system.incoming().join(format!("{}-{}", std::process::id(), files::hex(&came.id)));
            app.message.replace(Some(match app.save(&came, folder.clone()).await {
                Ok(names) => {
                    let from = came.origin.as_ref().map(Reads::shown).unwrap_or_default();
                    format!("{}\n{}", t!("Files from %@", from), words::list(names))
                }
                Err(e) => {
                    app.unsaved.borrow_mut().insert(came.id.clone());
                    app.press(names::FL, names::fl::CLOSE, None).await;
                    app.tell.error(&e)
                }
            }));
            if let Err(e) = aside(move || std::fs::remove_dir_all(folder)).await {
                app.log.write(&format!("the folder of files that came stays: {e}"));
            }
            app.saving.set(false);
            app.show();
            if let Some(now) = app.screen(names::FL) {
                app.files_changed(&now);
            }
        });
    }

    async fn save(&self, came: &api::files_screen::Came, folder: PathBuf) -> Result<Vec<String>, Failure> {
        let not_saved = |e: String| Failure::new("clip/save", error::Kind::Failed, "The files did not save.", e);
        // The engine makes the folder for the files itself, in this one, which
        // no other user of the computer opens.
        let into = folder.join("files").to_string_lossy().into_owned();
        let made = aside(move || std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)).await;
        made.map_err(|e| not_saved(e.to_string()))?;
        let to = api::ClipMedia { copy: came.id.clone(), into, ..Default::default() };
        self.press(names::FL, names::fl::OPEN, Some(screen_press::With::Media(to))).await;
        let screen = self.screen(names::FL);
        let opened = content!(screen.as_deref(), Files).and_then(|f: &FilesScreen| f.opened.clone());
        let Some(opened) = opened.filter(|o| o.id == came.id) else {
            return Err(not_saved(self.problem_of(screen.as_deref()).unwrap_or_default()));
        };
        let downloads = self.system.downloads();
        let names = aside(move || files::downloads::take(&opened.parts, &downloads)).await;
        let names = names.map_err(|e| not_saved(e.to_string()))?;
        self.press(names::FL, names::fl::DELETE, None).await;
        Ok(names)
    }

    // MARK: Changes of the group and of this device

    fn situation(&self) -> String {
        let Some(state) = self.state() else { return String::new() };
        let why: Vec<&str> = state.why.iter().map(|w| w.code.as_str()).collect();
        let connected = state.internet.as_ref().map(|i| (i.on, i.server.as_ref().is_some_and(|s| s.connected)));
        format!("{why:?}{connected:?}")
    }

    /// Runs a change and says what came of it; true once it is done.
    async fn act(&self, work: impl Future<Output = Result<Option<String>, Failure>>) -> bool {
        if self.busy.replace(true) {
            return false;
        }
        self.failed_in.replace(None);
        self.show();
        let (done, message) = match work.await {
            Ok(message) => (true, message),
            Err(Failure::Cancelled) => (false, None),
            Err(e) => {
                self.failed_in.replace(Some(self.situation()));
                (false, Some(self.tell.error(&e)))
            }
        };
        self.message.replace(message);
        self.busy.set(false);
        self.refresh().await;
        done
    }

    async fn change(&self, op: Op, done: Option<String>) -> bool {
        self.act(async { ask(&*self.engine, op).await.map(|_| done) }).await
    }

    /// How long a copy and a secret live in the group; nothing keeps one as it is.
    pub async fn set_lifetimes(&self, copy_ms: Option<u64>, secret_ms: Option<u64>) {
        self.change(Op::GroupLifetimes(GroupLifetimes { copy_ms, secret_ms }), Some(saved())).await;
    }

    /// Requires attestation of the keys of the main device and the admins, or not.
    pub async fn set_attestation(&self, on: bool) {
        let level = if on { KeyLevel::KeyProven } else { KeyLevel::KeyHardware } as i32;
        self.change(Op::GroupKeyLevel(GroupKeyLevel { level }), Some(saved())).await;
    }

    /// Lets the devices that admins bring in without the question here, or not.
    pub async fn set_admins_alone(&self, on: bool) {
        self.change(Op::AdminsAlone(api::AdminsAlone { on }), Some(saved())).await;
    }

    /// Paste from other devices; what is not given stays.
    pub async fn set_paste(&self, on: bool, enter: Option<bool>, console: Option<bool>) {
        let now = self.state().and_then(|s| s.engine.as_ref().and_then(|e| e.paste)).unwrap_or_default();
        let paste = api::ComputerPasteReceive {
            on,
            enter: enter.unwrap_or(now.enter),
            console: console.unwrap_or(now.console),
            ..now
        };
        if self.change(Op::ComputerPasteReceive(paste), None).await {
            self.allow_enter(PasteConsent { enter: on && paste.enter, no_lock_check: on && paste.no_lock_check });
        }
    }

    /// Enter needs the person's own word in their session beside the service's switch.
    fn allow_enter(&self, consent: PasteConsent) {
        if let Err(cause) = self.system.allow_enter(consent) {
            let text = t!(
                "Enter and line breaks stay off: this computer did not save your choice. Turn them on again in Settings."
            );
            self.failed(&Failure::Said(text, cause));
        }
    }

    /// The settings of the engine, after it took the change.
    pub async fn engine_settings(&self, change: Option<SettingsSet>) -> Result<api::Settings, Failure> {
        let op = change.map_or(Op::SettingsGet(SettingsGet {}), Op::SettingsSet);
        match ask(&*self.engine, op).await? {
            R::Settings(settings) => Ok(settings),
            _ => Err(Failure::other_answer("settings")),
        }
    }

    /// Installs the newest release of the group. The new app opens by itself.
    pub async fn install_update(&self) {
        self.act(async { self.system.update().await.map(|()| Some(t!("CBB is updated."))) }).await;
    }

    // MARK: The refusals

    /// Turns on what this computer refused a command for.
    pub async fn allow(&self, why: &str) {
        match why {
            "paste_off" => self.set_paste(true, None, None).await,
            "enter_off" => self.set_paste(true, Some(true), None).await,
            "console_off" => self.set_paste(true, None, Some(true)).await,
            _ => {}
        }
    }

    pub fn device_names(&self) -> told::Names {
        self.devices().iter().map(|d| (d.id_hex(), d.shown())).collect()
    }

    /// A refusal that was no notification yet becomes one, since it needs the
    /// person. Nothing else of the app is a notification.
    fn notify_refusals(&self) {
        let state = self.state().filter(|_| self.in_group());
        let refused: Vec<_> = state.iter().flat_map(|s| &s.notices).filter(|n| n.kind == "refused").collect();
        let shown = self.settings.notified_refusals();
        let gone: Vec<String> = shown.iter().filter(|id| !refused.iter().any(|n| n.id == **id)).cloned().collect();
        let fresh: Vec<_> = refused.iter().filter(|n| !shown.contains(&n.id)).collect();
        if gone.is_empty() && fresh.is_empty() {
            return;
        }
        self.settings.set_notified_refusals(refused.iter().map(|n| n.id.clone()).collect());
        self.system.take_back(&gone);
        let names = self.device_names();
        for n in fresh {
            self.system.notify(n, &told::refused(n, &names), may_allow(n.args.get("why").map_or("", String::as_str)));
        }
    }

    // MARK: What broke in the engine

    /// Reads the report of the engine's panic before its last start
    /// (docs/core-api.md, "Bug reports"). With the error details on the message
    /// shows what broke and nothing is asked; without them the window asks,
    /// unless the core says to send or to skip it.
    async fn ask_bug(&self) {
        match ask(&*self.engine, Op::EngineBug(EngineBug {})).await {
            Ok(R::EngineBug(bug)) if !bug.report.is_empty() => {
                self.log.write(&format!("the engine broke and started again: {}", bug.details));
                if !self.tell.details() && bug.action == "ask" {
                    self.open(Kind::Bug(bug));
                } else {
                    if self.tell.details() {
                        let text = self.tell.shown(t!("Something in CBB broke. It started again."), &bug.details);
                        self.message.replace(Some(text));
                    }
                    self.answer_bug(false, false).await;
                }
            }
            Ok(_) => {}
            Err(e) => self.log.write(&format!("the bug report: {e}")),
        }
        self.asking_bug.set(false);
        self.show();
    }

    pub fn answer_bug(&self, allow: bool, always: bool) -> Later<()> {
        self.sheets.borrow_mut().retain(|s| !matches!(*s.kind, Kind::Bug(_)));
        self.show();
        let app = self.shared();
        Box::pin(async move {
            if let Err(e) = ask(&*app.engine, Op::EngineBugAnswer(EngineBugAnswer { allow, always })).await {
                app.message.replace(Some(app.tell.error(&e)));
                app.show();
            }
        })
    }

    /// The window says what came of something that it did itself, such as printing.
    pub fn says(&self, text: Option<String>) {
        self.message.replace(text);
        self.show();
    }

    /// The window says why something that it did itself did not work; one that
    /// the person called off is no error.
    pub fn failed(&self, e: &Failure) {
        self.says(if matches!(e, Failure::Cancelled) { None } else { Some(self.tell.error(e)) });
    }

    /// The window shows a choice of the person's settings at once.
    pub fn settings_changed(&self) {
        self.show();
    }
}

fn group(state: &AppState) -> &str {
    state.engine.as_ref().map_or("", |e| &e.group)
}

fn saved() -> String {
    t!("Saved. Every device of the group follows it.")
}

/// Whether Allow can turn on what a command was refused for.
pub fn may_allow(why: &str) -> bool {
    matches!(why, "paste_off" | "enter_off" | "console_off")
}

/// The name of the device that the screen is about.
pub fn about(screen: &Screen) -> String {
    let card = content!(Some(screen), Device).and_then(|d| d.device.as_ref()).map(Reads::shown);
    card.or_else(|| content!(Some(screen), Paste).and_then(|p| p.device.as_ref()).map(|d| d.name.clone()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
