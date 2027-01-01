// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Erases the keys and PINs of messages that are done with.

use cbb_api::v1::command_send::{Command, paste::What as Pastes};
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
            Some(Op::ClipSendMedia(m)) => of_parts(&mut m.parts),
            Some(Op::CommandSend(c)) => {
                if let Some(Command::Paste(p)) = &mut c.command
                    && let Some(Pastes::Text(t)) = &mut p.what
                {
                    t.zeroize();
                }
            }
            Some(Op::AwayServer(s)) => s.link.zeroize(),
            Some(Op::RecoveryErase(e)) => e.card.iter_mut().for_each(of_card),
            _ => {}
        }
    }
    for s in &mut out.screens {
        match &mut s.content {
            Some(Content::Move(m)) => m.key.iter_mut().for_each(of_recovery),
            Some(Content::Joining(j)) => j.code.iter_mut().for_each(of_code),
            Some(Content::Create(c)) => c.key.iter_mut().for_each(of_recovery),
            Some(Content::Files(f)) => f.opened.iter_mut().for_each(|o| of_parts(&mut o.parts)),
            Some(
                Content::Leave(_)
                | Content::Send(_)
                | Content::Device(_)
                | Content::Paste(_)
                | Content::Copies(_)
                | Content::Notices(_)
                | Content::Home(_)
                | Content::Why(_)
                | Content::Server(_),
            )
            | None => {}
        }
    }
}

/// Erases what a press that leads nowhere carries.
pub fn press(p: &mut api::ScreenPress) {
    #[cfg(test)]
    tests::ERASED.with(|n| n.set(n.get() + 1));
    match &mut p.with {
        Some(With::Sheet(s)) => of_sheet(s),
        Some(With::Card(c)) => of_card(c),
        Some(With::Code(c)) => c.zeroize(),
        Some(With::Files(f)) => of_parts(&mut f.parts),
        Some(With::Paste(p)) => {
            p.text.zeroize();
            of_parts(&mut p.parts);
        }
        Some(With::Notice(n)) => n.card.iter_mut().for_each(of_card),
        _ => {}
    }
}

/// Erases the new recovery key of a state that no screen shows.
pub fn state(s: &mut api::ProcessState) {
    #[cfg(test)]
    tests::ERASED.with(|n| n.set(n.get() + 1));
    if let Some(State::ShowRecovery(r)) = &mut s.state {
        of_recovery(r);
    }
}

/// Erases a recovery key that the person has already.
pub fn recovery(mut r: api::process_state::ShowRecovery) {
    of_recovery(&mut r);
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

fn of_parts(parts: &mut [api::MediaPart]) {
    parts.iter_mut().for_each(|p| p.data.zeroize());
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

#[cfg(test)]
mod tests {
    use cbb_api::v1::process_open::{AddDevice, Join};
    use cbb_api::v1::process_state::{ShowCode, ShowRecovery};

    use super::*;
    use crate::{Screens, names};

    thread_local! {
        /// How many presses and states were erased: nobody sees it from outside.
        pub(super) static ERASED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    const KEY: &str = "made-up key of the tests";

    fn recovery_key() -> ShowRecovery {
        ShowRecovery { text: vec![KEY.into(), KEY.into()], qr: KEY.into(), modules: vec![KEY.into()] }
    }

    fn sheets() -> [Sheet; 2] {
        [sheet::Sheet::Text(KEY.into()), sheet::Sheet::Qr(KEY.into())].map(|s| Sheet { sheet: Some(s) })
    }

    fn card() -> Card {
        Card { pin: KEY.into(), management: KEY.into(), ..Default::default() }
    }

    fn parts() -> Vec<api::MediaPart> {
        vec![api::MediaPart { data: KEY.into(), ..Default::default() }]
    }

    /// Nothing of the key is left in `m`.
    fn erased<M: prost::Message + std::fmt::Debug>(m: &M) {
        let bytes = m.encode_to_vec();
        assert!(!bytes.windows(KEY.len()).any(|w| w == KEY.as_bytes()), "{m:?}");
    }

    #[test]
    fn a_request_keeps_no_key() {
        let answer = |a| Op::ProcessAnswer(api::ProcessAnswer { answer: Some(a), ..Default::default() });
        let open = |kind| Op::ProcessOpen(api::ProcessOpen { kind: Some(kind), ..Default::default() });
        let codes = [Code::Qr(KEY.into()), Code::Digits(KEY.into()), Code::Invite(KEY.into())];
        let joins = codes.map(|c| open(Kind::Join(Join { code: Some(c), ..Default::default() })));
        let adds = AddDevice { joiner: KEY.into(), digits: KEY.into(), ..Default::default() };
        let others = [
            answer(Answer::Card(card())),
            open(Kind::AddDevice(adds)),
            Op::ProcessReadInvite(api::ProcessReadInvite { invite: KEY.into() }),
            Op::ClipSendMedia(api::ClipSendMedia { parts: parts(), ..Default::default() }),
            Op::CommandSend(api::CommandSend {
                command: Some(Command::Paste(api::command_send::Paste {
                    what: Some(Pastes::Text(KEY.into())),
                    ..Default::default()
                })),
                ..Default::default()
            }),
            Op::AwayServer(api::AwayServer { link: KEY.into(), consent: true }),
            Op::RecoveryErase(api::RecoveryErase { card: Some(card()), ..Default::default() }),
        ];
        let ops = sheets().map(|s| answer(Answer::Sheet(s))).into_iter().chain(joins).chain(others);
        let requests = ops.map(|op| api::Request { op: Some(op), ..Default::default() }).collect();
        let mut out = api::ScreenOutput { requests, ..Default::default() };
        wipe(&mut out);
        out.requests.iter().for_each(erased);
    }

    #[test]
    fn a_screen_keeps_no_key() {
        let code = ShowCode {
            qr: KEY.into(),
            digits: KEY.into(),
            invite: KEY.into(),
            modules: vec![KEY.into()],
            ..Default::default()
        };
        let contents = [
            Content::Move(api::MoveScreen { key: Some(recovery_key()), ..Default::default() }),
            Content::Create(api::CreateScreen { key: Some(recovery_key()), ..Default::default() }),
            Content::Joining(api::JoiningScreen { code: Some(code), ..Default::default() }),
            Content::Files(api::FilesScreen {
                opened: Some(api::files_screen::Opened { parts: parts(), ..Default::default() }),
                ..Default::default()
            }),
        ];
        let screens = contents.map(|c| api::Screen { content: Some(c), ..Default::default() }).into();
        let mut out = api::ScreenOutput { screens, ..Default::default() };
        wipe(&mut out);
        out.screens.iter().for_each(erased);
    }

    /// Files go by where they lie: bytes that came along stay nowhere, whether their
    /// part goes on or not.
    #[test]
    fn files_on_their_way_keep_no_bytes() {
        let lies = api::MediaPart {
            path: "a.pdf".into(),
            file: "/outbox/a.pdf".into(),
            data: KEY.into(),
            size: 1,
            ..Default::default()
        };
        let folder = api::MediaPart { path: "Trip".into(), dir: true, data: KEY.into(), ..Default::default() };
        let mut files = api::ScreenFiles { parts: vec![lies, folder], ..Default::default() };
        files.parts.extend(parts());
        crate::files::only_files(&mut files);
        assert_eq!(files.parts.iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["a.pdf", "Trip"]);
        erased(&files);
    }

    #[test]
    fn a_press_that_leads_nowhere_keeps_no_key() {
        let [text, qr] = sheets().map(With::Sheet);
        let files = api::ScreenFiles { parts: parts(), ..Default::default() };
        let paste = api::screen_press::Paste { text: KEY.into(), parts: parts(), ..Default::default() };
        let notice = api::screen_press::OfNotice { id: "former_recovery_key/aa".into(), card: Some(card()) };
        let rest = [With::Code(KEY.into()), With::Files(files), With::Paste(paste), With::Notice(notice)];
        for with in [text, qr, With::Card(card())].into_iter().chain(rest) {
            let mut p = api::ScreenPress { with: Some(with), ..Default::default() };
            press(&mut p);
            erased(&p);
        }
    }

    /// How many messages the screens erase with this input.
    fn erases(screens: &mut Screens, input: api::screen_input::Input) -> u32 {
        let before = ERASED.get();
        screens.take(api::ScreenInput { input: Some(input) });
        ERASED.get() - before
    }

    /// A press for which no button is there, at each screen and at none, and a
    /// new key that comes while the screen looks at something else.
    #[test]
    fn the_screens_erase_what_they_do_not_take() {
        use api::screen_input::Input;
        for name in [names::MV, names::CR, names::JN, names::AD, names::FL, names::SF].into_iter().chain(crate::PAGES) {
            let mut screens = Screens::default();
            let press = || {
                let with = Some(With::Card(card()));
                Input::Press(api::ScreenPress {
                    screen: name.into(),
                    button: "none".into(),
                    with,
                    ..Default::default()
                })
            };
            assert_eq!(erases(&mut screens, press()), 1, "{name} is closed");
            screens.take(api::ScreenInput {
                input: Some(Input::Open(api::ScreenOpen { screen: name.into(), ..Default::default() })),
            });
            assert_eq!(erases(&mut screens, press()), 1, "{name} is open");
        }
        let mut screens = Screens::default();
        for name in [names::MV, names::CR] {
            screens.take(api::ScreenInput {
                input: Some(Input::Open(api::ScreenOpen { screen: name.into(), ..Default::default() })),
            });
        }
        let shows = api::ProcessState { state: Some(State::ShowRecovery(recovery_key())), ..Default::default() };
        let event = api::Event { event: Some(api::event::Event::Process(shows)) };
        assert_eq!(erases(&mut screens, Input::Event(event)), 2, "the process is of neither");
    }

    #[test]
    fn a_state_that_no_screen_shows_keeps_no_key() {
        let mut s = api::ProcessState { state: Some(State::ShowRecovery(recovery_key())), ..Default::default() };
        state(&mut s);
        erased(&s);
    }
}
