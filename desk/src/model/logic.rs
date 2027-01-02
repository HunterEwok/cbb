// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The shared logic of the screens (docs/screens.md): it gets what the person
//! presses and what the engine says, sends the engine what follows, and has
//! the screens as they stand.

use std::rc::Rc;

use super::App;
use crate::Later;
use crate::api::{
    self, Error, Event, ProcessOpen, Request, Response, Screen, ScreenClose, ScreenInput, ScreenOpen, ScreenPress,
    error::Kind, event, process_open, request::Op, response::Result as R, screen, screen::wait::What,
    screen_input::Input, screen_press::With,
};
use crate::engine::{Failure, tell};
use crate::system::Allow;

/// What a view reads of a screen.
pub trait ScreenReads {
    /// Whether the screen has the button.
    fn has(&self, button: &str) -> bool;
    /// Whether it can be pressed now.
    fn can(&self, button: &str) -> bool;
    /// What the screen waits for; nothing when it waits for the person.
    fn waits(&self) -> What;
}

impl ScreenReads for Screen {
    fn has(&self, button: &str) -> bool {
        self.buttons.iter().any(|b| b.name == button)
    }

    fn can(&self, button: &str) -> bool {
        self.buttons.iter().any(|b| b.name == button && b.can)
    }

    fn waits(&self) -> What {
        self.wait.as_ref().map_or(What::Unspecified, screen::Wait::what)
    }
}

/// Takes the content of a screen, where it is of that kind.
#[macro_export]
macro_rules! content {
    ($screen:expr, $kind:ident) => {
        $screen.and_then(|s| match &s.content {
            Some($crate::api::screen::Content::$kind(c)) => Some(c),
            _ => None,
        })
    };
}

impl App {
    /// The screen as it stands, while it is open.
    pub fn screen(&self, name: &str) -> Option<Rc<Screen>> {
        self.screens.borrow().get(name).cloned()
    }

    pub(super) fn logic_open(&self, open: ScreenOpen) -> Later<()> {
        self.screens.borrow_mut().remove(&open.screen);
        self.take(Input::Open(open))
    }

    /// Hands the press of a button on. The future ends once the engine
    /// answered all that followed from it.
    pub(super) fn logic_press(&self, screen: &str, button: &str, with: Option<With>) -> Later<()> {
        let Some(shown) = self.screen(screen) else { return done() };
        let press = ScreenPress { screen: screen.to_owned(), version: shown.version, button: button.to_owned(), with };
        self.take(Input::Press(press))
    }

    /// The person left the screen.
    pub(super) fn logic_close(&self, screen: &str) -> Later<()> {
        self.screens.borrow_mut().remove(screen);
        self.take(Input::Close(ScreenClose { screen: screen.to_owned() }))
    }

    /// An event of the engine, in the order they came.
    pub(super) fn logic_event(&self, e: Event) {
        if let Some(
            event::Event::Process(_)
            | event::Event::StateChanged(_)
            | event::Event::ClipFilesArrived(_)
            | event::Event::ClipFilesMoving(_),
        ) = e.event
        {
            self.later(Input::Event(e));
        }
    }

    /// Takes the input at once, and sends what follows in its own time.
    pub(super) fn later(&self, input: Input) {
        let follows = self.take(input);
        self.go(follows);
    }

    /// Takes the input at once; the future sends what follows.
    fn take(&self, input: Input) -> Later<()> {
        let requests = self.given(input);
        if requests.is_empty() {
            return done();
        }
        let app = self.shared();
        Box::pin(async move {
            for request in requests {
                let (id, needs) = (request.id, needs(&request));
                let answer = match app.allowed_first(needs.first).await {
                    Ok(()) => app.engine.call(request).await,
                    Err(e) => Err(e),
                };
                let answer = match answer {
                    Ok(answer) => Response { id, ..answer },
                    Err(e) => Response { id, result: Some(R::Error(as_error(e))) },
                };
                let done = !matches!(answer.result, Some(R::Error(_)));
                app.take(Input::Answer(answer)).await;
                if done && needs.internet {
                    let app = app.clone();
                    app.clone().go(async move { app.allowed_then(Allow::Internet).await });
                }
            }
        })
    }

    fn given(&self, input: Input) -> Vec<Request> {
        let output = self.function.borrow_mut().take(ScreenInput { input: Some(input) });
        if let Some(bug) = &output.bug {
            self.log.write(&format!("the screens: {}", tell(bug)));
            self.screens.borrow_mut().clear();
            self.screens_broke(bug);
        }
        for screen in output.screens {
            let name = screen.name.clone();
            let before = self.screen(&name);
            let known = before.as_deref().map(problems).unwrap_or_default();
            for (_, problem) in problems(&screen).iter().filter(|p| !known.contains(p)) {
                self.log.write(&format!("{name}: {}", tell(problem)));
            }
            self.screens.borrow_mut().insert(name.clone(), Rc::new(screen));
            self.screen_changed(&name);
        }
        output.requests
    }
}

/// What the screen shows as not done: of its last step, and of each lot of files that did not go.
fn problems(screen: &Screen) -> Vec<(u64, &api::Error)> {
    let going = content!(Some(screen), Files).map_or(&[][..], |files| &files.going);
    let lots = going.iter().filter_map(|g| Some((g.number, g.problem.as_ref()?)));
    screen.problem.iter().map(|p| (0, p)).chain(lots).collect()
}

/// What a request needs of the system beside the service.
#[derive(Default)]
struct Needs {
    first: Option<Allow>,
    /// Once the engine did it.
    internet: bool,
}

fn needs(request: &Request) -> Needs {
    match &request.op {
        Some(Op::ProcessOpen(ProcessOpen { kind: Some(process_open::Kind::Join(join)), .. })) if join.consent => {
            let first = match &join.code {
                Some(process_open::join::Code::Invite(text)) => Some(Allow::Invitation(text.clone())),
                _ => None,
            };
            Needs { first, internet: false }
        }
        Some(Op::AwayServer(server)) => {
            let own = !server.link.is_empty();
            Needs { first: own.then(|| Allow::Server(server.link.clone())), internet: true }
        }
        Some(Op::AwaySet(away)) => Needs { first: None, internet: away.on },
        _ => Needs::default(),
    }
}

pub(super) fn done() -> Later<()> {
    Box::pin(std::future::ready(()))
}

/// What the screens hear of a call that did not work.
fn as_error(e: Failure) -> Error {
    match e {
        Failure::Engine(e) => e,
        Failure::Cancelled => {
            error("owner/declined", Kind::Refused, "You did not confirm it, so nothing changed.", String::new())
        }
        // The way to the engine, not the engine.
        e => error("host/unreachable", Kind::Failed, "CBB did not answer. Try again.", e.to_string()),
    }
}

fn error(code: &str, kind: Kind, message: &str, details: String) -> Error {
    api::Error { code: code.to_owned(), kind: kind as i32, message: message.to_owned(), details }
}

/// What the app does with an input: the shared logic, or what a test says instead.
pub trait Function {
    fn take(&mut self, input: ScreenInput) -> api::ScreenOutput;
}

impl Function for cbb_screens::Screens {
    fn take(&mut self, input: ScreenInput) -> api::ScreenOutput {
        self.take_caught(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{AwayServer, AwaySet, process_open::Join, process_open::join::Code};

    /// What goes to a server that the system may not know is allowed first, the rest once it is done.
    #[test]
    fn what_a_request_needs_of_the_system() {
        let of = |op| {
            let needs = needs(&Request { op: Some(op), ..Request::default() });
            (needs.first, needs.internet)
        };
        let join = |consent, code| {
            let join = Join { consent, code, ..Join::default() };
            of(Op::ProcessOpen(ProcessOpen { kind: Some(process_open::Kind::Join(join)), ..ProcessOpen::default() }))
        };
        let invite = || Some(Code::Invite("cbb://join#x".into()));
        assert_eq!(join(true, invite()), (Some(Allow::Invitation("cbb://join#x".into())), false));
        // Without the consent the engine only asks for it.
        assert_eq!(join(false, invite()), (None, false));
        assert_eq!(join(true, None), (None, false));
        let server = |link: &str| of(Op::AwayServer(AwayServer { link: link.into(), ..AwayServer::default() }));
        assert_eq!(server("cbb://server?x"), (Some(Allow::Server("cbb://server?x".into())), true));
        assert_eq!(server(""), (None, true));
        for on in [true, false] {
            assert_eq!(of(Op::AwaySet(AwaySet { on, ..AwaySet::default() })), (None, on));
        }
    }
}
