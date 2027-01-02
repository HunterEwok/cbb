// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The requests to the servers between the engine and the app that sends them
//! (docs/mailbox-client.md, "Over the app").

use std::sync::Weak;

use cbb_api::v1::host_request::{Does as Shown, Field, Send};
use cbb_api::v1::host_request_answer::{Says as Told, Why};
use cbb_api::v1::{self as api, event::Event as E, request::Op};
use cbb_core::mailbox::answer::{Failure, Head};

use super::{Inner, done, route};
use crate::mailbox::api_error;
use crate::mailbox::app::{Does, Out, Says};
use crate::{Answer, error};

/// Hands each request to the app.
pub(super) fn out(engine: Weak<Inner>) -> Out {
    Box::new(move |request, does| {
        let does = match does {
            Does::Over => Shown::Over(true),
            Does::Send(s) => Shown::Send(Send {
                url: s.url.to_string(),
                method: s.method.into(),
                fields: s.fields.into_iter().map(|(n, v)| Field { name: n.into(), value: v.to_string() }).collect(),
                body: s.body,
            }),
        };
        if let Some(engine) = engine.upgrade() {
            engine.emit(E::HostRequest(api::HostRequest { request, does: Some(does) }));
        }
    })
}

fn said(says: Told) -> Option<Says> {
    Some(match says {
        Told::Sent(_) => Says::Sent,
        Told::Bytes(b) => Says::Bytes(b),
        Told::Head(h) => {
            let field = |name: &str| (name == "retry-after").then_some(h.retry_after.as_bytes());
            Says::Head(Head::of(u16::try_from(h.status).ok()?, field))
        }
        Told::End(end) => Says::End(match end.why() {
            Why::Done => None,
            Why::Unreachable => Some(Failure::unreachable(&end.details)),
            Why::Cut => Some(Failure::cut(&end.details)),
            Why::System => Some(Failure::system(&end.details)),
        }),
    })
}

impl Inner {
    /// What the app says of a request.
    pub(super) fn requested(&self, op: Op) -> Answer {
        let app = self.mail.app().ok_or_else(|| error::unavailable("the requests of the app"))?;
        match op {
            Op::HostRequestServer(s) => app.server(s.request, &s.certificates).map_err(|f| api_error(&f))?,
            Op::HostRequestAnswer(a) => {
                let says = a.says.and_then(said).ok_or_else(|| error::refused("api/args", "This says nothing."))?;
                if !app.answer(a.request, says) {
                    return Err(error::refused("host/request", "Nobody waits for this answer any more."));
                }
            }
            _ => return Err(route("the requests of the app")),
        }
        done()
    }
}
