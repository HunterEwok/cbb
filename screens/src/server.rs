// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! SV: the server that the devices of the group reach each other through. The
//! main device changes it, and every other one follows.

use cbb_api::v1::response::Result as R;
use cbb_api::v1::screen::{Button, Content, wait::What};
use cbb_api::v1::screen_press::With;
use cbb_api::v1::server_screen::Next;
use cbb_api::v1::{self as api, request::Op};
use zeroize::Zeroizing;

use crate::names::{self, sv};
use crate::page::{Ask, Asks, Base, Page, button};
use crate::{Known, problem, unhex};

/// What the link of a server begins with (docs/mailbox.md).
const LINK: &str = "cbb://server?";

#[derive(Debug, Default)]
pub struct Server {
    server: Option<api::Endpoint>,
    main: bool,
    /// Where the group goes once the person says yes, and its link, which may
    /// have a secret path.
    next: Option<(Next, Zeroizing<String>)>,
    changed: bool,
    base: Base,
}

impl Server {
    /// A link only asks: nothing changes before the person says yes.
    pub fn open(link: String, known: &Known) -> (Server, Asks) {
        let mut screen = Server::default();
        let asks = screen.state(known);
        let link = Zeroizing::new(link);
        if !link.is_empty() && screen.main {
            screen.take(link);
        }
        (screen, asks)
    }

    /// Whether `text` is in the link that the person gave, for the yes to come.
    pub fn holds(&self, text: &str) -> bool {
        self.next.as_ref().is_some_and(|(_, link)| link.contains(text))
    }

    /// The engine reads the link whole once the person says yes; here it is
    /// the address that they see before.
    fn take(&mut self, link: Zeroizing<String>) {
        (self.next, self.changed, self.base.problem) = (None, false, None);
        let Some(fields) = link.trim().strip_prefix(LINK) else {
            self.base.problem = Some(problem("server_link/start", "This is no link of a server."));
            return;
        };
        let address =
            fields.split('&').find_map(|f| f.strip_prefix("addr=")).and_then(decoded).filter(|a| !a.is_empty());
        match address {
            Some(address) => self.next = Some((Next { address, project: false }, link)),
            None => self.base.problem = Some(problem("server_link/addr", "The link has no address.")),
        }
    }
}

/// The text of a field of a link; None for one that is no address to show.
fn decoded(s: &str) -> Option<String> {
    let mut out = Vec::new();
    let mut rest = s.as_bytes();
    while let [b, tail @ ..] = rest {
        rest = tail;
        if *b != b'%' {
            out.push(*b);
            continue;
        }
        let (two, tail) = rest.split_at_checked(2)?;
        out.extend(unhex(std::str::from_utf8(two).ok()?)?);
        rest = tail;
    }
    String::from_utf8(out).ok().filter(|t| t.chars().all(|c| c.is_ascii_graphic()))
}

impl Page for Server {
    fn buttons(&self) -> Vec<Button> {
        let can = self.base.free();
        if !self.main {
            return Vec::new();
        }
        if self.next.is_some() {
            return vec![button(sv::CHANGE, can, true), button(sv::STAY, can, false)];
        }
        let own = self.server.as_ref().is_some_and(|s| !s.project);
        let back = own.then(|| button(sv::PROJECT, can, false));
        std::iter::once(button(sv::LINK, can, false)).chain(back).collect()
    }

    fn press(&mut self, mut p: api::ScreenPress) -> Asks {
        match (p.button.as_str(), &mut p.with) {
            (sv::LINK, Some(With::Code(code))) => self.take(Zeroizing::new(std::mem::take(code))),
            (sv::PROJECT, _) => {
                (self.changed, self.base.problem) = (false, None);
                self.next = Some((Next { address: String::new(), project: true }, Zeroizing::default()));
            }
            (sv::CHANGE, _) => {
                let link = self.next.as_ref().map(|(_, link)| link.to_string()).unwrap_or_default();
                return self.base.ask(sv::CHANGE, Op::AwayServer(api::AwayServer { link, consent: true }));
            }
            (sv::STAY, _) => (self.next, self.base.problem) = (None, None),
            _ => {}
        }
        Vec::new()
    }

    fn answer(&mut self, ask: Ask, result: Option<R>) -> Asks {
        if self.base.answered(ask, result.as_ref()) {
            (self.next, self.changed) = (None, true);
            if let Some(R::Away(a)) = result {
                self.server = a.server;
            }
        } else if self.base.problem.as_ref().is_some_and(|e| e.code.starts_with("server_link/")) {
            self.next = None;
        }
        Vec::new()
    }

    fn state(&mut self, known: &Known) -> Asks {
        self.server = known.state.internet.as_ref().and_then(|i| i.server.clone());
        self.main = known.main && !known.closed;
        if !self.main {
            self.next = None;
        }
        Vec::new()
    }

    fn gone(&mut self, gone: bool) {
        self.base.went(gone);
    }

    fn shown(&mut self) -> Option<api::Screen> {
        let content = api::ServerScreen {
            server: self.server.clone(),
            main: self.main,
            next: self.next.as_ref().map(|(n, _)| n.clone()),
            changed: self.changed,
        };
        self.base.show(names::SV, self.buttons(), What::Server, Content::Server(content))
    }
}
