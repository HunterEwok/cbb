// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! cbb allow on a system that limits the service, as the person and as root.

use std::sync::{Arc, Mutex};

use super::*;
use crate::awaynet::{Grant, Limit, Net};
use crate::cli::is_usage;
use crate::control::{self, Header, Status};
use crate::tests::fake_service;

/// A computer whose installer limits the service, or does not.
#[derive(Clone)]
struct Computer {
    limits: bool,
    reaches: Arc<Mutex<Grant>>,
    /// The service has the rights of the actions.
    rights: bool,
    allowed: Arc<Mutex<Vec<Allow>>>,
}

impl Limit for Computer {
    fn present(&self) -> bool {
        self.limits
    }
    fn granted(&self) -> Grant {
        self.reaches.lock().unwrap().clone()
    }
    fn set(&self, g: &Grant) -> Result<()> {
        *self.reaches.lock().unwrap() = g.clone();
        Ok(())
    }
    fn restarts(&self) -> bool {
        false
    }
}

impl Computer {
    fn new(limits: bool, rights: bool) -> Computer {
        Computer { limits, reaches: Arc::default(), rights, allowed: Arc::default() }
    }

    fn system(&self, elevated: bool) -> System {
        let (allowed, rights) = (self.allowed.clone(), self.rights);
        System {
            net: Net {
                limit: Some(Box::new(self.clone())),
                elevated,
                resolve: Box::new(|h| h.parse().map(|a| vec![a]).map_err(std::io::Error::other)),
            },
            allows: Box::new(move |_, what| {
                allowed.lock().unwrap().push(what);
                true
            }),
            rights: Box::new(move |_| rights),
        }
    }

    fn reached(&self) -> Vec<String> {
        self.reaches.lock().unwrap().addrs.iter().map(ToString::to_string).collect()
    }

    fn allowed(&self) -> Vec<Allow> {
        std::mem::take(&mut *self.allowed.lock().unwrap())
    }
}

/// A service whose sync over the internet stands so.
fn service(name: &str, away: Option<Away>) -> Global {
    fake_service(name, move |_| {
        let group = if away.is_some() { "home" } else { "" };
        let s = Status { group: group.into(), away: away.clone(), ..Default::default() };
        vec![control::reply(Header { status: Some(s), ..Default::default() }, Vec::new())]
    })
}

fn on(server: &str) -> Option<Away> {
    Some(Away { on: true, address: format!("{server}:443"), servers: vec![server.into()], ..Default::default() })
}

/// After a joining the person is asked once: for what the service may reach and
/// for the rights of its actions, and for neither where the system has them.
#[test]
fn a_device_that_joined_asks_only_for_what_is_missing() {
    let g = service("allow-joined", on("198.51.100.9"));
    let here = Computer::new(true, true);
    let asked = |here: &Computer| asks(&g, &here.system(false), What::Joined, "").unwrap();
    assert_eq!(asked(&here).as_deref(), Some("joined"));
    let refused = allow_on(&g, &here.system(false), What::Joined, "").unwrap_err();
    assert_eq!(refused.message(), NEED_ROOT);
    assert!(here.reached().is_empty() && here.allowed().is_empty(), "the person's run changes nothing");
    assert!(allow_on(&g, &here.system(true), What::Joined, "").unwrap());
    assert_eq!((here.reached(), here.allowed()), (vec!["198.51.100.9".to_owned()], vec![Allow::Came]));
    assert_eq!(asked(&here), None);

    // An action was off before, which took its right.
    let here = Computer { rights: false, ..here };
    assert_eq!(asked(&here).as_deref(), Some("joined"));
    assert_eq!(asks(&g, &here.system(false), What::Internet, "").unwrap(), None, "that is not about the actions");
    assert_eq!(asked(&Computer::new(false, false)), None, "nothing of an installer is here");
    std::fs::remove_dir_all(&g.state).unwrap();
}

/// Sync over the internet turned on, or the group gone to another server: the
/// session's Enter is not touched. Turned off, it asks nobody.
#[test]
fn the_internet_asks_for_the_server_alone() {
    let g = service("allow-internet", on("198.51.100.9"));
    let here = Computer::new(true, true);
    assert_eq!(asks(&g, &here.system(false), What::Internet, "").unwrap().as_deref(), Some("internet"));
    assert!(allow_on(&g, &here.system(true), What::Internet, "").unwrap());
    assert_eq!((here.reached(), here.allowed()), (vec!["198.51.100.9".to_owned()], vec![Allow::Rights]));
    assert_eq!(asks(&g, &here.system(false), What::Internet, "").unwrap(), None);
    std::fs::remove_dir_all(&g.state).unwrap();
    let off = service("allow-off", Some(Away::default()));
    assert_eq!(asks(&off, &here.system(false), What::Internet, "").unwrap(), None);
    std::fs::remove_dir_all(&off.state).unwrap();
}

/// The server of an invitation or of a link is let through before the service
/// goes there, and the administrator gets its host and no secret of the text.
#[test]
fn the_server_comes_before_the_service_goes_there() {
    let (alone, text) = (service("allow-invited", None), crate::invite_cli::tests::text());
    let here = Computer::new(true, true);
    let asked = || asks(&alone, &here.system(false), What::Invitation, &text).unwrap();
    assert_eq!(asked().as_deref(), Some("invitation 203.0.113.7"));
    assert!(allow_on(&alone, &here.system(true), What::Invitation, "203.0.113.7").unwrap());
    assert_eq!((here.reached(), here.allowed()), (vec!["203.0.113.7".to_owned()], vec![Allow::Coming]));
    assert_eq!(asked(), None);
    let bad = asks(&alone, &here.system(false), What::Invitation, "cbb://join#x");
    assert!(bad.is_err(), "no invitation");
    std::fs::remove_dir_all(&alone.state).unwrap();

    // The server that the group has now stays until it is over there.
    let g = service("allow-server", on("198.51.100.9"));
    let here = Computer::new(true, true);
    let link = "cbb://server?addr=203.0.113.7:443&path=0123456789abcdefghjkmnpqrs";
    let asked = asks(&g, &here.system(false), What::Server, link).unwrap();
    assert_eq!(asked.as_deref(), Some("server 203.0.113.7"));
    assert!(allow_on(&g, &here.system(true), What::Server, "203.0.113.7").unwrap());
    assert_eq!((here.reached().len(), here.allowed()), (2, vec![]));
    std::fs::remove_dir_all(&g.state).unwrap();
}

#[test]
fn what_it_takes() {
    let g = service("allow-usage", None);
    for bad in [&[][..], &["all"], &["joined", "cbb.tools"], &["invitation"], &["-ask"], &["-ask", "all"]] {
        let words: Vec<String> = bad.iter().map(ToString::to_string).collect();
        assert!(allow(&g, &words).is_err_and(|e| is_usage(&e)), "{bad:?}");
    }
    std::fs::remove_dir_all(&g.state).unwrap();
}
