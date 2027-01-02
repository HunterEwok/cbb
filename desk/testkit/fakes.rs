// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What stands in for the system, the engine and the shared logic.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use cbb_desk::Later;
use cbb_desk::api::{
    self, AppState, Away, ClipFilesResult, Done, EngineHelloResult, Event, Notice, Request, Response, Screen,
    ScreenInput, ScreenOutput, Settings, Standing, event, request::Op, response::Result as R, screen_input::Input,
};
use cbb_desk::engine::{Engine, Failure, Says};
use cbb_desk::model::logic::Function;
use cbb_desk::system::{Allow, PasteConsent, Refused, System};

/// A folder of the tests' own that goes with it.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Folder {
        static LAST: AtomicU32 = AtomicU32::new(0);
        let name = format!("cbbt-{}-{}", std::process::id(), LAST.fetch_add(1, Ordering::Relaxed));
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).expect("a folder for the test");
        Folder(folder)
    }
}

impl std::ops::Deref for Folder {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        _ = std::fs::remove_dir_all(&self.0);
    }
}

fn now<T: 'static>(value: T) -> Later<T> {
    Box::pin(std::future::ready(value))
}

/// A system that only remembers what the app asked of it.
pub struct FakeSystem {
    pub asked: RefCell<Vec<String>>,
    pub consents: RefCell<Vec<PasteConsent>>,
    pub allows: RefCell<Vec<Allow>>,
    /// The administrator does not allow it.
    pub refuses: RefCell<Option<Refused>>,
    pub files: RefCell<Vec<PathBuf>>,
    pub invitation: RefCell<Option<PathBuf>>,
    pub copied: RefCell<String>,
    pub breaks: RefCell<Option<Failure>>,
    pub updates_itself: Cell<bool>,
    pub sign_in: Cell<Option<bool>>,
    /// A computer with a desktop has a camera and a printer, a terminal neither.
    pub desktop: Cell<bool>,
    pub keys_lie_open: Cell<bool>,
    pub folder: Folder,
}

impl FakeSystem {
    pub fn new() -> FakeSystem {
        FakeSystem {
            asked: RefCell::default(),
            consents: RefCell::default(),
            allows: RefCell::default(),
            refuses: RefCell::default(),
            files: RefCell::default(),
            invitation: RefCell::default(),
            copied: RefCell::default(),
            breaks: RefCell::default(),
            updates_itself: Cell::new(true),
            sign_in: Cell::new(Some(true)),
            desktop: Cell::new(true),
            keys_lie_open: Cell::default(),
            folder: Folder::new(),
        }
    }

    pub fn was_asked(&self, what: &str) -> bool {
        self.asked.borrow().iter().any(|a| a == what)
    }

    fn ask(&self, what: impl Into<String>) -> Later<Result<(), Failure>> {
        self.asked.borrow_mut().push(what.into());
        now(self.breaks.borrow().clone().map_or(Ok(()), Err))
    }
}

impl System for FakeSystem {
    fn allow(&self, what: Allow) -> Later<Result<bool, Refused>> {
        self.allows.borrow_mut().push(what);
        now(self.refuses.borrow().clone().map_or(Ok(true), Err))
    }

    fn allow_enter(&self, consent: PasteConsent) -> Result<(), String> {
        self.consents.borrow_mut().push(consent);
        self.breaks.borrow().as_ref().map_or(Ok(()), |e| Err(e.to_string()))
    }

    fn keys_lie_open(&self) -> bool {
        self.keys_lie_open.get()
    }

    fn pick_files(&self, folder: bool) -> Later<Vec<PathBuf>> {
        drop(self.ask(if folder { "folder" } else { "files" }));
        now(self.files.borrow().clone())
    }

    fn pick_invitation(&self) -> Later<Option<PathBuf>> {
        drop(self.ask("invitation"));
        now(self.invitation.borrow().clone())
    }

    fn save_invitation(&self, text: &str) -> Later<Result<(), Failure>> {
        self.ask(format!("save {text}"))
    }

    fn copy_text(&self, text: &str) {
        self.copied.replace(text.to_owned());
    }

    fn browse(&self, link: &str) {
        drop(self.ask(format!("browse {link}")));
    }

    fn has_camera(&self) -> bool {
        self.desktop.get()
    }

    fn prints(&self) -> bool {
        self.desktop.get()
    }

    fn updates_itself(&self) -> bool {
        self.updates_itself.get()
    }

    fn update(&self) -> Later<Result<(), Failure>> {
        self.ask("update")
    }

    fn opens_at_sign_in(&self) -> Option<bool> {
        self.sign_in.get()
    }

    fn set_opens_at_sign_in(&self, on: bool) -> Later<Result<(), Failure>> {
        if self.breaks.borrow().is_none() {
            self.sign_in.set(Some(on));
        }
        self.ask(format!("sign-in {on}"))
    }

    fn notify(&self, refusal: &Notice, text: &str, can_allow: bool) {
        drop(self.ask(format!("notify {} {can_allow}: {text}", refusal.id)));
    }

    fn take_back(&self, ids: &[String]) {
        ids.iter().for_each(|id| drop(self.ask(format!("take back {id}"))));
    }

    fn print_recovery(&self, _: &[String], _: &[String]) -> Later<Result<(), Failure>> {
        self.ask("print")
    }

    fn downloads(&self) -> PathBuf {
        self.folder.join("downloads")
    }

    fn incoming(&self) -> PathBuf {
        self.folder.join("incoming")
    }
}

type Answers = Box<dyn Fn(&Op) -> Option<Result<R, Failure>>>;
type Hears = Box<dyn Fn(Says) + Send + Sync>;

/// An engine that answers what the test says, and keeps what it was asked.
#[derive(Default)]
pub struct FakeEngine {
    pub asked: RefCell<Vec<Op>>,
    pub state: RefCell<AppState>,
    pub hello: RefCell<EngineHelloResult>,
    /// Answers an operation before the usual answers; nothing leaves it to them.
    pub answers: RefCell<Option<Answers>>,
    says: RefCell<Option<Hears>>,
}

impl FakeEngine {
    pub fn new(state: AppState) -> Rc<FakeEngine> {
        let hello = EngineHelloResult {
            version: "0.7.0".into(),
            place: "service".into(),
            capabilities: vec!["group.create".into()],
            ..EngineHelloResult::default()
        };
        Rc::new(FakeEngine { state: RefCell::new(state), hello: RefCell::new(hello), ..FakeEngine::default() })
    }

    pub fn answer(&self, answers: impl Fn(&Op) -> Option<Result<R, Failure>> + 'static) {
        self.answers.replace(Some(Box::new(answers)));
    }

    /// What the operations of one kind had, in their order.
    pub fn of<T>(&self, which: impl Fn(&Op) -> Option<T>) -> Vec<T> {
        self.asked.borrow().iter().filter_map(which).collect()
    }

    pub fn say(&self, what: Says) {
        if let Some(says) = &*self.says.borrow() {
            says(what);
        }
    }

    pub fn event(&self, event: event::Event) {
        self.say(Says::Came(Box::new(Event { event: Some(event) })));
    }

    pub fn says(&self, state: AppState) {
        self.state.replace(state.clone());
        self.event(event::Event::StateChanged(state));
    }

    fn usual(&self, op: &Op) -> R {
        match op {
            Op::EngineHello(_) => R::EngineHello(self.hello.borrow().clone()),
            Op::StateGet(_) => R::State(self.state.borrow().clone()),
            Op::SettingsGet(_) | Op::SettingsSet(_) => {
                R::Settings(Settings { max_copy: 100 << 20, max_copy_away: 50 << 20 })
            }
            Op::ClipFiles(_) => R::ClipFiles(ClipFilesResult::default()),
            Op::ClipSync(s) => R::Standing(Standing { sync_off: !s.on, ..Standing::default() }),
            Op::AwaySet(a) => R::Away(Away { on: a.on, ..Away::default() }),
            _ => R::Done(Done {}),
        }
    }
}

impl Engine for FakeEngine {
    fn call(&self, request: Request) -> Later<Result<Response, Failure>> {
        let op = request.op.expect("an operation");
        if let Op::ClipMedia(media) = &op {
            assert!(!Path::new(&media.into).exists(), "the engine makes the folder {} itself", media.into);
        }
        self.asked.borrow_mut().push(op.clone());
        let own = self.answers.borrow().as_ref().and_then(|answers| answers(&op));
        let result = own.unwrap_or_else(|| Ok(self.usual(&op)));
        now(match result {
            Ok(R::Error(e)) => Err(Failure::Engine(e)),
            Ok(result) => Ok(Response { result: Some(result), ..Response::default() }),
            Err(e) => Err(e),
        })
    }

    fn start(&self, says: Box<dyn Fn(Says) + Send + Sync>) {
        says(Says::Back);
        self.says.replace(Some(says));
    }
}

/// The shared logic as an example says it: each screen that is opened stands as given.
#[derive(Default)]
pub struct FakeScreens {
    version: Cell<u64>,
    pub shown: RefCell<HashMap<String, Screen>>,
    /// Screens that changed by themselves: the next event brings them.
    pub coming: RefCell<VecDeque<Screen>>,
}

pub struct Told(pub Rc<FakeScreens>);

impl Function for Told {
    fn take(&mut self, input: ScreenInput) -> ScreenOutput {
        let mut output = ScreenOutput::default();
        match input.input {
            Some(Input::Event(Event { event: Some(event::Event::Process(_)), .. })) => {
                output.screens.extend(self.0.coming.borrow_mut().drain(..));
            }
            Some(Input::Open(open)) => {
                if let Some(screen) = self.0.shown.borrow().get(&open.screen) {
                    self.0.version.set(self.0.version.get() + 1);
                    output.screens.push(Screen { version: self.0.version.get() as _, ..screen.clone() });
                }
            }
            _ => {}
        }
        output
    }
}

pub fn refused(code: &str, kind: api::error::Kind, message: &str) -> R {
    R::Error(api::Error { code: code.into(), kind: kind as i32, message: message.into(), details: String::new() })
}
