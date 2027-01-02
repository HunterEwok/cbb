// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The engine behind the app API (docs/api.md, "Engines"): the one in the
//! service, or the one inside the app. The screens do not know which: they
//! read `engine.hello` and hide what its capabilities lack.

use std::fmt;
use std::time::Duration;

use crate::api::{self, Request, Response, error::Kind, request::Op, response::Result as R};
use crate::{Later, files};

pub use cbb_api::API;

pub mod service;

mod sender;

/// The other end of the app API.
pub trait Engine {
    /// Sends the operation and gives its answer, after the system's question
    /// where one is needed. An error answer is a [`Failure::Engine`], a
    /// question that the person closed [`Failure::Cancelled`].
    fn call(&self, request: Request) -> Later<Result<Response, Failure>>;

    /// Begins the engine and its events. They come on any thread, in their
    /// order; the ones of the engine begin after [`Says::Back`].
    fn start(&self, says: Box<dyn Fn(Says) + Send + Sync>);
}

/// What an engine says by itself.
#[derive(Debug)]
pub enum Says {
    /// It is there, for the first time or again.
    Back,
    /// It is out of reach; said again after each try that did not reach it.
    Gone(Option<Failure>),
    Came(Box<api::Event>),
}

/// Why the service is out of reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Away {
    /// Nothing listens on the socket.
    NotRunning,
    /// This user may not open the socket.
    Denied,
    /// The connection broke, or what came does not read.
    Broken,
}

/// Why something did not work.
#[derive(Debug, Clone)]
pub enum Failure {
    /// The engine's answer, or what the app says in the engine's form
    /// (docs/api.md, "Errors and logs"): the code for the app's own words, the
    /// details for the log and for the person who shows them.
    Engine(api::Error),
    /// The person closed the system's question.
    Cancelled,
    /// The way to the engine, not the engine.
    Away(Away, String),
    /// The files that a person picked do not go.
    Files(files::tree::Refused),
    /// A part of the app that has its own words already, with the cause.
    Said(String, String),
}

impl Failure {
    pub fn new(code: &str, kind: Kind, message: &str, details: impl Into<String>) -> Failure {
        Failure::Engine(api::Error {
            code: code.to_owned(),
            kind: kind as i32,
            message: message.to_owned(),
            details: details.into(),
        })
    }

    /// The engine answered something else than it was asked.
    pub fn other_answer(details: &str) -> Failure {
        Failure::new("engine/answer", Kind::Bug, "The engine answered something else.", details)
    }
}

impl fmt::Display for Failure {
    /// For the log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Engine(e) => f.write_str(&tell(e)),
            Failure::Cancelled => f.write_str("the person closed the system's question"),
            Failure::Away(why, message) => write!(f, "the service is away ({why:?}): {message}"),
            Failure::Files(refused) => write!(f, "{refused}"),
            Failure::Said(_, cause) => f.write_str(cause),
        }
    }
}

/// The code, the kind, the message and the details of an error, for the log.
pub fn tell(e: &api::Error) -> String {
    let kind = match e.kind() {
        Kind::Unspecified => String::new(),
        kind => format!(" ({kind:?})").to_uppercase(),
    };
    let details = if e.details.is_empty() { String::new() } else { format!("\n{}", e.details) };
    format!("{}{kind}: {}{details}", e.code, e.message)
}

/// A request with an operation; the engine's end gives it its number.
pub fn request(op: Op) -> Request {
    Request { api: API, op: Some(op), ..Default::default() }
}

/// Sends the operation and gives what the answer holds.
pub async fn ask(engine: &dyn Engine, op: Op) -> Result<R, Failure> {
    match engine.call(request(op)).await?.result {
        Some(R::Error(e)) => Err(Failure::Engine(e)),
        Some(result) => Ok(result),
        None => Err(Failure::other_answer("nothing")),
    }
}

/// Whether the operation only reads, and so needs no yes of the person.
pub fn reads(op: &Op) -> bool {
    matches!(
        op,
        Op::EngineHello(_)
            | Op::EngineStatus(_)
            | Op::EngineBug(_)
            | Op::DevicesList(_)
            | Op::DevicesView(_)
            | Op::DevicesWhy(_)
            | Op::GroupSnapshot(_)
            | Op::GroupNotices(_)
            | Op::AwayStatus(_)
            | Op::ClipCurrent(_)
            | Op::ClipFiles(_)
            | Op::ActionsList(_)
            | Op::ProcessNext(_)
            | Op::ProcessReadInvite(_)
            | Op::ProcessClose(_)
            | Op::HostAdminConfirm(_)
            | Op::StateWatch(_)
            | Op::StateGet(_)
            | Op::SettingsGet(_)
    )
}

/// How long an answer may take; nothing for as long as it takes. A read
/// answers at once, but `process.next` waits for the process, and what
/// changes the group may wait for another device.
pub fn patience(op: &Op) -> Option<Duration> {
    (reads(op) && !matches!(op, Op::ProcessNext(_) | Op::HostAdminConfirm(_))).then_some(Duration::from_secs(10))
}
