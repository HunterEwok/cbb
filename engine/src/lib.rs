// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What every engine of the app API shares (docs/api.md, "Engines").
//!
//! An engine answers the API's operations; the [`Dispatcher`] in front of it
//! decodes a request, checks what every request must carry, answers
//! `engine.hello` with the version and the error mode, turns a panic into an
//! error of kind `BUG`, logs every error, and encodes the answer. The same
//! dispatcher stands behind the service's socket and behind ffi, so both
//! answer a malformed request the same way.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use cbb_api::v1::{self as api, request, response};
use prost::Message;

use error::Details;

#[cfg(feature = "cpb")]
pub mod cpb;
#[cfg(feature = "cpb")]
pub mod erase;
pub mod error;
pub mod fake;
#[cfg(feature = "json")]
pub mod json;
#[cfg(feature = "cpb")]
pub mod mailbox;
pub mod state;
#[cfg(feature = "cpb")]
pub mod whole;

pub use cbb_api::API;

/// Gets each event of the engine, from any of its threads.
pub type Events = Arc<dyn Fn(api::Event) + Send + Sync>;

/// Gets each line the engine logs.
pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

// The release workflow builds with CBB_RELEASE_BUILD=1: the cuts of
// `whole::faults` there are a mistake in the build, which stops here.
#[cfg(feature = "faults")]
const _: () = assert!(
    option_env!("CBB_RELEASE_BUILD").is_none(),
    "a build for tests only (feature faults) cannot be a release's"
);

/// What an operation answers: its result, or why not.
pub type Answer = Result<response::Result, api::Error>;

/// The capabilities an engine may list in `engine.hello` (docs/api.md,
/// "Capabilities"). A screen hides what its engine does not list.
pub mod capability {
    pub const MEDIA_SEND: &str = "media.send";
    pub const MEDIA_RECEIVE: &str = "media.receive";
    pub const PASTE_RECEIVE: &str = "paste.receive";
    pub const KEYBOARD_BLUETOOTH: &str = "keyboard.bluetooth";
    pub const TV_REMOTE: &str = "tv.remote";
    pub const ACTIONS_RUN: &str = "actions.run";
    pub const RELAY_SERVE: &str = "relay.serve";
    pub const PUSH: &str = "push";
    pub const ATTEST: &str = "attest";
    pub const RECOVERY_CARD: &str = "recovery.card";
    pub const QR_READ: &str = "qr.read";
    pub const ADMIN_CONFIRM: &str = "admin.confirm";
    pub const PRESENCE: &str = "presence";
    pub const GROUP_CREATE: &str = "group.create";
    /// Core 0.6: admins, their freezes and the resolution of two histories.
    pub const GROUP_ADMINS: &str = "group.admins";
}

/// An engine: the code that answers the API's operations.
pub trait Engine: Send + Sync {
    /// The answer to `engine.hello`; the dispatcher fills `api` and `errors`.
    fn hello(&self, hello: &api::EngineHello) -> api::EngineHelloResult;

    /// Answers one operation other than `engine.hello`.
    fn call(&self, op: request::Op) -> Answer;

    /// Gives the engine what it calls whenever something the app's state
    /// shows may have changed (a device came or went, a hub spoke, a
    /// command was answered), so that the state follows without asking
    /// (docs/api.md, "The app's state").
    fn watch(&self, _poke: state::Poke) {}

    /// Stops the engine: its threads end and it sends no more events.
    fn close(&self) {}
}

/// Decodes requests, checks them, hands them to the engine and encodes its
/// answers.
pub struct Dispatcher {
    engine: Arc<dyn Engine>,
    errors: api::ErrorMode,
    log: Log,
}

impl Dispatcher {
    pub fn new(engine: Arc<dyn Engine>, errors: api::ErrorMode, log: Log) -> Dispatcher {
        Dispatcher { engine, errors, log }
    }

    /// Stops the engine behind the dispatcher.
    pub fn close(&self) {
        self.engine.close();
    }

    /// The error mode `engine.hello` reports.
    pub fn errors(&self) -> api::ErrorMode {
        self.errors
    }

    /// Answers the bytes of a `Request` with the bytes of a `Response`.
    pub fn call_bytes(&self, request: &[u8]) -> Vec<u8> {
        let response = match api::Request::decode(request) {
            Ok(r) => self.call(r),
            Err(e) => {
                let err = error::refused("api/decode", "The request could not be read.").details(e.to_string());
                self.logged(0, &err);
                api::Response { id: 0, result: Some(response::Result::Error(err)) }
            }
        };
        response.encode_to_vec()
    }

    /// Answers one request.
    pub fn call(&self, r: api::Request) -> api::Response {
        let id = r.id;
        let answer = self.answer(r);
        let result = match answer {
            Ok(result) => result,
            Err(err) => {
                self.logged(id, &err);
                response::Result::Error(err)
            }
        };
        api::Response { id, result: Some(result) }
    }

    fn answer(&self, r: api::Request) -> Answer {
        if r.api == 0 || r.api > API {
            return Err(error::refused("api/version", "This app is newer than the engine; update cbb.")
                .details(format!("the request speaks API {}, the engine {API}", r.api)));
        }
        // A client newer than the engine may name an operation the engine
        // does not know; it decodes as no operation at all.
        let Some(op) = r.op else {
            return Err(error::unavailable("an operation this engine does not know, or none"));
        };
        let engine = &self.engine;
        let errors = self.errors;
        catch_unwind(AssertUnwindSafe(|| match op {
            request::Op::EngineHello(h) => {
                let mut answer = engine.hello(&h);
                answer.api = API;
                answer.errors = errors as i32;
                Ok(response::Result::EngineHello(answer))
            }
            op => engine.call(op),
        }))
        .unwrap_or_else(|panic| Err(error::bug("engine/panic", error::panic_text(&panic))))
    }

    /// Every error goes to the log with its code, kind and details, whatever
    /// the mode; details never hold keys or copies (docs/api.md, "Errors").
    fn logged(&self, id: u64, err: &api::Error) {
        let kind = api::error::Kind::try_from(err.kind).map(|k| k.as_str_name()).unwrap_or("?");
        let mut line = format!("request {id}: {} ({kind}): {}", err.code, err.message);
        if !err.details.is_empty() {
            line.push_str("\n  details: ");
            line.push_str(&err.details);
        }
        (self.log)(&line);
    }
}

/// The error mode: the app's own switch when it gives one, else `CBB_DEBUG`
/// (docs/reference/errors.md), else the build.
pub fn error_mode(app: api::ErrorMode) -> api::ErrorMode {
    error_mode_from(app, std::env::var("CBB_DEBUG").ok().as_deref(), cfg!(debug_assertions))
}

fn error_mode_from(app: api::ErrorMode, env: Option<&str>, debug_build: bool) -> api::ErrorMode {
    if app != api::ErrorMode::Unspecified {
        return app;
    }
    match env.map(str::to_ascii_lowercase).as_deref() {
        Some("1" | "true" | "yes") => api::ErrorMode::Debug,
        Some("0" | "false" | "no") => api::ErrorMode::Release,
        _ if debug_build => api::ErrorMode::Debug,
        _ => api::ErrorMode::Release,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Panics;

    impl Engine for Panics {
        fn hello(&self, _: &api::EngineHello) -> api::EngineHelloResult {
            api::EngineHelloResult { core: "test".into(), ..Default::default() }
        }

        fn call(&self, op: request::Op) -> Answer {
            match op {
                request::Op::ClipCurrent(_) => panic!("on purpose"),
                _ => Err(error::unavailable("test")),
            }
        }
    }

    fn dispatcher() -> (Dispatcher, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let l = lines.clone();
        let log: Log = Arc::new(move |s: &str| l.lock().unwrap().push(s.to_string()));
        (Dispatcher::new(Arc::new(Panics), api::ErrorMode::Release, log), lines)
    }

    fn error_of(r: api::Response) -> api::Error {
        match r.result {
            Some(response::Result::Error(e)) => e,
            other => panic!("not an error: {other:?}"),
        }
    }

    #[test]
    fn hello_carries_the_version_and_the_mode() {
        let (d, _) = dispatcher();
        let r = d.call(api::Request {
            api: API,
            id: 4,
            op: Some(request::Op::EngineHello(Default::default())),
            ..Default::default()
        });
        assert_eq!(r.id, 4);
        let Some(response::Result::EngineHello(h)) = r.result else { panic!("no hello") };
        assert_eq!((h.api, h.errors, h.core.as_str()), (API, api::ErrorMode::Release as i32, "test"));
    }

    #[test]
    fn a_panic_is_a_bug_and_logged() {
        let (d, lines) = dispatcher();
        let e = error_of(d.call(api::Request {
            api: API,
            id: 7,
            op: Some(request::Op::ClipCurrent(Default::default())),
            ..Default::default()
        }));
        assert_eq!((e.code.as_str(), e.kind), ("engine/panic", api::error::Kind::Bug as i32));
        assert!(e.details.contains("on purpose"));
        let lines = lines.lock().unwrap();
        assert!(lines[0].starts_with("request 7: engine/panic (BUG)"), "{lines:?}");
        assert!(lines[0].contains("details: "));
    }

    #[test]
    fn requests_without_a_known_operation_or_version_are_refused() {
        let (d, _) = dispatcher();
        let e = error_of(d.call(api::Request { api: API, id: 1, op: None, ..Default::default() }));
        assert_eq!((e.code.as_str(), e.kind), ("engine/unavailable", api::error::Kind::Unavailable as i32));
        let e = error_of(d.call(api::Request {
            api: API + 1,
            id: 1,
            op: Some(request::Op::HostPause(Default::default())),
            ..Default::default()
        }));
        assert_eq!((e.code.as_str(), e.kind), ("api/version", api::error::Kind::Refused as i32));
        let e = error_of(d.call(api::Request {
            api: 0,
            id: 1,
            op: Some(request::Op::HostPause(Default::default())),
            ..Default::default()
        }));
        assert_eq!(e.code, "api/version");
    }

    #[test]
    fn bytes_that_are_no_request_are_refused() {
        let (d, lines) = dispatcher();
        let r = api::Response::decode(d.call_bytes(&[0xff, 0xff, 0xff]).as_slice()).unwrap();
        assert_eq!(error_of(r).code, "api/decode");
        assert_eq!(lines.lock().unwrap().len(), 1);
    }

    #[test]
    fn the_mode_follows_the_app_then_the_switch_then_the_build() {
        use api::ErrorMode::{Debug, Release, Unspecified};
        assert_eq!(error_mode_from(Release, Some("1"), true), Release);
        assert_eq!(error_mode_from(Debug, None, false), Debug);
        assert_eq!(error_mode_from(Unspecified, Some("yes"), false), Debug);
        assert_eq!(error_mode_from(Unspecified, Some("0"), true), Release);
        assert_eq!(error_mode_from(Unspecified, None, true), Debug);
        assert_eq!(error_mode_from(Unspecified, Some("maybe"), false), Release);
    }
}
