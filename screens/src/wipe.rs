// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Erases the keys and PINs of messages that are done with.

use cbb_api::v1::process_answer::{Answer, Card, Sheet, sheet};
use cbb_api::v1::process_open::{Kind, join::Code};
use cbb_api::v1::process_state::State;
use cbb_api::v1::screen_press::With;
use cbb_api::v1::{self as api, request::Op, screen::Content};
use zeroize::Zeroize;

/// Erases what `out` carries, once its bytes are written.
pub fn wipe(out: &mut api::ScreenOutput) {
    for r in &mut out.requests {
        match &mut r.op {
            Some(Op::ProcessAnswer(a)) => match &mut a.answer {
                Some(Answer::Sheet(s)) => of_sheet(s),
                Some(Answer::Card(c)) => of_card(c),
                _ => {}
            },
            Some(Op::ProcessOpen(o)) => match &mut o.kind {
                Some(Kind::AddDevice(a)) => {
                    a.joiner.zeroize();
                    a.digits.zeroize();
                }
                Some(Kind::Join(j)) => {
                    if let Some(Code::Qr(text) | Code::Digits(text) | Code::Invite(text)) = &mut j.code {
                        text.zeroize();
                    }
                }
                _ => {}
            },
            Some(Op::ProcessReadInvite(i)) => i.invite.zeroize(),
            _ => {}
        }
    }
    for s in &mut out.screens {
        match &mut s.content {
            Some(Content::Move(m)) => m.key.iter_mut().for_each(of_recovery),
            Some(Content::Joining(j)) => j.code.iter_mut().for_each(of_code),
            None => {}
        }
    }
}

/// Erases what a press that leads nowhere carries.
pub fn press(p: &mut api::ScreenPress) {
    match &mut p.with {
        Some(With::Sheet(s)) => of_sheet(s),
        Some(With::Card(c)) => of_card(c),
        Some(With::Code(c)) => c.zeroize(),
        _ => {}
    }
}

/// Erases the new recovery key of a state that no screen shows.
pub fn state(s: &mut api::ProcessState) {
    if let Some(State::ShowRecovery(r)) = &mut s.state {
        of_recovery(r);
    }
}

fn of_sheet(s: &mut Sheet) {
    if let Some(sheet::Sheet::Text(t) | sheet::Sheet::Qr(t)) = &mut s.sheet {
        t.zeroize();
    }
}

fn of_code(c: &mut api::process_state::ShowCode) {
    c.qr.zeroize();
    c.digits.zeroize();
    c.invite.zeroize();
    c.modules.zeroize();
}

fn of_card(c: &mut Card) {
    c.pin.zeroize();
    c.management.zeroize();
}

fn of_recovery(r: &mut api::process_state::ShowRecovery) {
    r.text.zeroize();
    r.qr.zeroize();
    r.modules.zeroize();
}
