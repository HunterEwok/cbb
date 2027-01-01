// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The screens IN and JI of the apps (`screens/`) over the real engine and a
//! real server.

use cbb_api::v1::joining_screen::Step;
use cbb_api::v1::screen_open::Camera;
use cbb_api::v1::screen_press::With;
use cbb_screens::names::{self, r#in as invite, ji, jn};

use super::devices::app::App;
use super::*;

fn open(d: &Device, screen: &str) -> App {
    App::opens(d, api::ScreenOpen { screen: screen.into(), name: d.name.into(), ..Default::default() })
}

impl App {
    fn at(&self) -> (Step, &str) {
        (self.joining().step(), self.problem())
    }

    fn comes_to(&mut self, d: &Device, step: Step) {
        self.sees(d, &format!("{step:?}"), |a| a.joining().step() == step);
    }

    /// The text of the invitation that the screen shows.
    fn invitation(&self) -> String {
        assert_eq!(self.at(), (Step::Show, ""));
        self.joining().code.as_ref().unwrap().invite.clone()
    }
}

/// A no first, then a yes. Both people see the same fingerprint.
#[test]
fn a_device_joins_by_an_invitation_on_the_screens() {
    let own = Own::new(None);
    let (host, new) = (host("screen", &own), new("screen", "Pixel"));
    let mut invites = open(&host, names::IN);
    assert!(invites.joining().secret_path);
    let mut joins = open(&new, names::JI);
    joins.presses(&new, ji::CODE, Some(With::Code("hello".into())));
    assert_eq!(joins.at(), (Step::Take, "join/not_invite"));
    for yes in [false, true] {
        joins.presses(&new, ji::CODE, Some(With::Code(invites.invitation())));
        assert_eq!(joins.at(), (Step::Invitation, ""));
        joins.presses(&new, ji::JOIN, None);
        invites.comes_to(&host, Step::Asks);
        joins.comes_to(&new, Step::Fingerprint);
        assert_eq!(joins.joining().fingerprint, invites.joining().asks.as_ref().unwrap().fingerprint);
        if yes {
            invites.presses(&host, invite::ACCEPT, None);
            invites.comes_to(&host, Step::Done);
            joins.comes_to(&new, Step::Done);
        } else {
            invites.presses(&host, invite::DECLINE, None);
            invites.comes_to(&host, Step::Over);
            assert_eq!(invites.at(), (Step::Over, "join/invite_refused"));
            joins.comes_to(&new, Step::Over);
            assert_eq!(joins.at(), (Step::Over, "join/refused"));
            invites.presses(&host, invite::AGAIN, None);
            joins.presses(&new, ji::AGAIN, None);
            assert_eq!(joins.at(), (Step::Take, ""));
        }
    }
    assert!(new.hello().in_group && away(&new).on);
}

/// The invitation is read where a code is asked for. Its server is away, and the
/// person tries the same one again.
#[test]
fn an_invitation_outlives_a_server_that_is_away_on_the_screens() {
    let mut own = Own::new(None);
    let (host, new) = (host("screen-away", &own), new("screen-away", "Pixel"));
    let invites = open(&host, names::IN);
    let phone = api::ScreenOpen { screen: names::JN.into(), camera: Camera::First.into(), ..Default::default() };
    let mut joins = App::opens(&new, phone);
    joins.presses(&new, jn::CODE, Some(With::Code(invites.invitation())));
    assert_eq!(joins.at(), (Step::Invitation, ""));
    own.stop();
    joins.presses(&new, ji::JOIN, None);
    joins.comes_to(&new, Step::Over);
    assert!(joins.problem().starts_with("server/"), "{}", joins.problem());
    own.start();
    joins.presses(&new, jn::AGAIN, None);
    joins.comes_to(&new, Step::Fingerprint);
}
