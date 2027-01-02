// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The sheet of AD, IN, JN and JI: a device joins the group, with the
//! camera, the digits or an invitation. The steps come from the shared logic.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use crate::api::joining_screen::Step;
use crate::api::screen::{self, wait::What};
use crate::api::screen_press::With;
use crate::api::{JoiningScreen, Screen};
use crate::grid::SeenCode;
use crate::look::shapes;
use crate::model::devices::{self, Reads};
use crate::model::joining::read_invitation;
use crate::model::logic::ScreenReads;
use crate::model::sheet::{Join, Sheet};
use crate::{clock, names, qr, t};

use super::parts::{LARGE, MEDIUM, SMALL, dim, link, press_as, problem, waiting, waits};
use super::{Ui, keys, sheets};
use crate::kids;
use crate::ui::touch;
use crate::ui::{Act, Align, Look, Node, button, column, field, label, paint, picture, space, wrap};

/// What the person typed, and the code that the camera read last.
#[derive(Default)]
struct Own {
    typed: RefCell<String>,
    seen: RefCell<SeenCode>,
    /// Why a file with an invitation does not read, and the screen it was so on.
    unread: RefCell<Option<(u64, String)>>,
    /// The code that the sheet shows, and its QR code, which is made once.
    made: RefCell<(String, Vec<String>)>,
    step: Cell<Option<Step>>,
}

struct Steps<'a> {
    ui: &'a Rc<Ui>,
    sheet: &'a Sheet,
    join: &'a Join,
    screen: &'a Screen,
    at: &'a JoiningScreen,
    own: Rc<Own>,
    /// What the Enter key does.
    enter: RefCell<Option<Act>>,
}

pub fn title(screen: &str) -> String {
    match screen {
        names::AD => t!("Add a device"),
        names::IN => t!("Send an invitation"),
        names::JI => t!("Join with an invitation"),
        _ => t!("Join a group"),
    }
}

pub fn view(ui: &Rc<Ui>, sheet: &Sheet, join: &Join) -> Node {
    let screen = ui
        .app
        .screen(join.screen)
        .unwrap_or_else(|| Rc::new(Screen { name: join.screen.to_owned(), ..Default::default() }));
    let none = JoiningScreen::default();
    let at = match &screen.content {
        Some(screen::Content::Joining(at)) => at,
        _ => &none,
    };
    let own = ui.of(sheet, "own", Own::default);
    Steps { ui, sheet, join, screen: &screen, at, own, enter: RefCell::default() }.draw()
}

impl Steps<'_> {
    fn is(&self, name: &str) -> bool {
        self.join.screen == name
    }

    fn adds(&self) -> bool {
        self.is(names::AD)
    }

    fn invites(&self) -> bool {
        self.is(names::IN)
    }

    fn by_invitation(&self) -> bool {
        self.is(names::JI)
    }

    fn id(&self, part: &str) -> String {
        format!("{}.{part}", self.join.screen)
    }

    /// The field shows. Before a code is sent only a link may bring another.
    fn takes(&self) -> bool {
        matches!(self.at.step(), Step::Take | Step::Show) && !self.invites() && self.screen.has(self.join.code_button())
    }

    fn draw(self) -> Node {
        let app = &self.ui.app;
        if self.own.step.replace(Some(self.at.step())) != Some(self.at.step()) && self.at.step() == Step::Take {
            // The camera opens, maybe on the same code.
            self.own.seen.borrow_mut().again(Instant::now());
        }
        let again = [names::ad::AGAIN, names::r#in::AGAIN, names::jn::AGAIN, names::ji::AGAIN];
        let again = again.into_iter().find(|name| self.screen.has(name));
        let unread = self.own.unread.borrow().as_ref().filter(|u| u.0 == self.screen.version).map(|u| u.1.clone());
        let why = unread.or_else(|| app.problem_of(Some(self.screen)));
        let mut kids = self.step();
        kids.extend([
            problem(&self.id("problem"), why).map(Node::centred),
            self.screen.wait.as_ref().map(|_| waits(&self.id("wait"), self.waiting(), None)),
            self.at.strange.then(|| self.network()),
            again.and_then(|name| {
                let text = if self.invites() { t!("New invitation") } else { t!("Try again") };
                self.press(name, text, true)
            }),
            self.press(names::jn::NEW_DIGITS, t!("Show new digits"), true),
            self.takes().then(|| self.field()),
        ]);
        let far = (self.adds() && app.is_root() && self.screen.has(names::ad::CODE)).then(|| {
            // For a device that cannot come near this one.
            let app = app.clone();
            link("AD.invite", t!("Device far away? Send an invitation"), move || app.join(names::IN))
        });
        // Where leaving takes nothing back, it is no cancel.
        let forwarded = self.at.asks.as_ref().is_some_and(|a| a.accepted_by.is_some());
        let kept = self.invites() || self.at.admin || forwarded;
        let text = if kept { t!("Close") } else { t!("Cancel") };
        let close = sheets::close(self.ui, self.sheet, "joining.close", text, !self.takes());
        let title = title(self.join.screen);
        let enter = self.enter.take();
        sheets::frame(self.ui, self.sheet, "joining", title, column(LARGE, kids), kids![far, space(), close], enter)
            .width(460.0)
    }

    // MARK: The steps

    fn step(&self) -> Vec<Option<Node>> {
        match self.at.step() {
            Step::Take => self.take(),
            Step::Show if self.invites() => self.invitation(),
            Step::Show => self.code(),
            Step::Invitation => self.invited(),
            Step::Send => vec![Some(self.goes_to_main()), self.press(names::ad::SEND, t!("Send the code"), true)],
            Step::Asks => self.asks(),
            Step::Fingerprint => vec![
                Some(heading(t!("Key fingerprint"))),
                Some(self.compared(&self.at.fingerprint)),
                Some(hint(t!(
                    "Whoever invited you sees the same fingerprint on their device. Read it to them, so that they accept this device. Keep this screen open."
                ))),
            ],
            _ => Vec::new(),
        }
    }

    /// The person gives a code: the camera, and the field under it.
    fn take(&self) -> Vec<Option<Node>> {
        let camera = self.at.camera;
        let text = match (self.join.screen, camera) {
            (names::JI, true) => t!("Point the camera at the invitation's QR code."),
            (names::JI, false) => t!("Paste the invitation's text, or open its file."),
            (names::AD, true) => t!("Scan the code the new device shows: on it, choose Join a group."),
            (names::AD, false) => t!("On the new device, choose Join a group, then type the digits that it shows."),
            _ => t!("Add the device on the group's main device."),
        };
        let reads = {
            let (ui, join, own) = (self.ui.clone(), self.join.clone(), self.own.clone());
            move |text: &str| {
                let can = ui.app.screen(join.screen).is_some_and(|s| s.can(join.code_button()));
                if can && own.seen.borrow_mut().takes(text, Instant::now()) {
                    given(&ui, &join, &own, text.to_owned());
                }
            }
        };
        let mut kids = kids![
            camera.then(|| keys::camera(self.ui, Rc::new(reads))),
            hint(text),
            self.at.admin.then(|| self.goes_to_main()),
        ];
        kids.extend(self.others());
        kids
    }

    fn goes_to_main(&self) -> Node {
        label(t!("The code goes to %@: confirm the device there.", self.at.main)).id(self.id("main")).centred()
    }

    /// The camera and this device's own code, where the other one shows.
    fn others(&self) -> [Option<Node>; 2] {
        let (own, scan) = match self.join.screen {
            names::AD => (names::ad::OWN_CODE, names::ad::SCAN),
            names::JI => (names::jn::OWN_CODE, names::ji::SCAN),
            _ => (names::jn::OWN_CODE, names::jn::SCAN),
        };
        [self.press(own, t!("Show QR Code"), false), self.press(scan, t!("Scan QR Code"), false)]
    }

    /// This device's own code, and a new one's digits while they are of use.
    fn code(&self) -> Vec<Option<Node>> {
        let code = self.at.code.clone().unwrap_or_default();
        let minutes = code.expires_ms.saturating_sub(clock::now_ms()).div_ceil(60_000);
        let text = if self.adds() {
            t!("On the new device, choose Join a group, then scan this code there. If it shows digits, type them here.")
        } else {
            t!(
                "On the group's main device, choose Add a device, then scan this code or type these digits. Keep this screen open."
            )
        };
        let digits = (!code.digits.is_empty()).then(|| {
            let said = code.digits.chars().map(String::from).collect::<Vec<_>>().join(" ");
            label(grouped(&code.digits)).id(self.id("digits")).size(34.0).bold().mono().selects().centred().name(said)
        });
        let valid = || dim(t!("The code is valid for %lld more min.", minutes), 12.0).centred();
        let mut kids = kids![
            self.picture(&code.qr, t!("QR code to join the group")),
            digits,
            hint(text),
            (code.expires_ms > 0).then(valid),
        ];
        kids.extend(self.others());
        kids
    }

    /// The invitation that this device sends.
    fn invitation(&self) -> Vec<Option<Node>> {
        let code = self.at.code.clone().unwrap_or_default();
        let until =
            || t!("It works once, until %@, while this screen is open.", clock::time(clock::local(code.expires_ms)));
        let secret = || {
            let text = t!(
                "The invitation holds the secret path of your group's own server too: whoever has it can use that server."
            );
            label(text).id("IN.secret").centred()
        };
        let (shares, copies, own) = (self.ui.app.clone(), self.ui.app.clone(), self.own.clone());
        let (shared, copied) = (code.invite.clone(), code.invite.clone());
        let version = self.screen.version;
        let share = move || {
            let (app, own, text) = (shares.clone(), own.clone(), shared.clone());
            shares.go(async move {
                if let Err(e) = app.system.save_invitation(&text).await {
                    own.unread.replace(Some((version, app.tell.error(&e))));
                    touch();
                }
            });
        };
        let buttons = kids![
            button("IN.share", t!("Share the invitation"), Look::Normal, share),
            button("IN.copy", t!("Copy"), Look::Normal, move || copies.system.copy_text(&copied)),
        ];
        kids![
            self.picture(&code.invite, t!("The invitation's QR code")),
            hint(t!(
                "On the new device, open CBB, choose Join with an invitation and scan the code or paste its text. Show or send it only to the person who joins."
            )),
            (code.expires_ms > 0).then(|| hint(until())),
            self.at.secret_path.then(secret),
            wrap(SMALL, buttons).across(Align::Middle),
        ]
    }

    /// The person has an invitation in hand: nothing was sent yet.
    fn invited(&self) -> Vec<Option<Node>> {
        kids![
            picture(shapes::ENVELOPE, 44.0, paint().accent).across(Align::Middle),
            heading(t!("You are invited to a group")),
            hint(t!(
                "Join only if you asked for this invitation. Whoever made it accepts this device once they have compared its fingerprint."
            )),
            hint(t!("The device syncs through the group's server, so sync over the internet is turned on here.")),
            self.press(names::ji::JOIN, t!("Join"), true),
            self.press(names::ji::DECLINE, t!("Decline"), false),
        ]
    }

    /// Who wants to join: what the admin and the device itself say stands over the buttons.
    fn asks(&self) -> Vec<Option<Node>> {
        let asks = self.at.asks.clone().unwrap_or_default();
        let by = asks.accepted_by.as_ref().map(Reads::shown).unwrap_or_default();
        let who = if self.invites() { t!("Accept %@?", asks.name) } else { t!("Add %@?", asks.name) };
        let forwarded = || label(t!("Forwarded by %@", by)).id("AD.by").centred();
        let alone =
            || label(t!("The next devices from %@ come in without this question.", by)).id("AD.alone").centred();
        let prints = !asks.fingerprint.is_empty();
        let refuse = if by.is_empty() { t!("Cancel") } else { t!("Don't add") };
        kids![
            heading(who),
            (!by.is_empty()).then(forwarded),
            hint(devices::says(asks.kind(), asks.key())),
            prints
                .then(|| hint(t!("It used the invitation. Accept it only if that device shows the same fingerprint:"))),
            prints.then(|| self.compared(&asks.fingerprint)),
            asks.then_alone.then(alone),
            self.press(names::r#in::ACCEPT, t!("Accept"), true),
            self.press(names::r#in::DECLINE, t!("Decline"), false),
            self.press(names::ad::ADD, t!("Add"), true),
            self.press(names::ad::REFUSE, refuse, false),
        ]
    }

    /// New devices on a network of this computer do not find it; the person may trust that network.
    fn network(&self) -> Node {
        // As a failure, it says so already.
        let says = (self.at.step() == Step::Show).then(|| {
            label(t!("This computer is on a network that is none of the group's. New devices there cannot find it."))
                .centred()
        });
        let kids = kids![
            says,
            hint(t!("If you trust this network, mark it as trusted.")),
            self.press(names::ad::TRUST, t!("Trust this network"), false),
        ];
        column(SMALL, kids).id("AD.strange")
    }

    // MARK: The code of the other device

    fn field(&self) -> Node {
        let (text, yes, hollow) = match self.join.screen {
            names::AD => (t!("The digits or the code of the new device"), t!("Add"), "cbb://joiner?…"),
            names::JI => (t!("Invitation text"), t!("Continue"), "cbb://join#…"),
            _ => (t!("The code of the main device"), t!("Join"), "cbb://pair?…"),
        };
        let code = self.join.code_button();
        let can = self.screen.can(code);
        let gives: Act = {
            let (ui, join, own) = (self.ui.clone(), self.join.clone(), self.own.clone());
            Rc::new(move || {
                let can = ui.app.screen(join.screen).is_some_and(|s| s.can(join.code_button()));
                if can && !own.typed.borrow().trim().is_empty() {
                    let text = own.typed.take();
                    given(&ui, &join, &own, text);
                }
            })
        };
        self.enter.replace(Some(gives.clone()));
        let typed = self.own.typed.borrow().clone();
        let fits = can && !typed.trim().is_empty();
        let (takes, enters) = (self.own.clone(), gives.clone());
        let entry = field(typed, move |text| _ = takes.typed.replace(text))
            .id(self.id("field"))
            .name(text.clone())
            .hollow(hollow)
            .mono()
            .focus(true)
            .enters(enters);
        let give = button(code, yes, Look::Accent, move || gives()).enabled(fits).across(Align::Fill);
        let file = self.by_invitation().then(|| {
            let (ui, join, own, version) = (self.ui.clone(), self.join.clone(), self.own.clone(), self.screen.version);
            let does = move || ui.app.go(open_file(ui.clone(), join.clone(), own.clone(), version));
            button("JI.file", t!("Open a file"), Look::Normal, does).enabled(can).across(Align::Fill)
        });
        column(MEDIUM, kids![hint(text), entry, give, file]).key("field")
    }

    // MARK: Parts

    fn waiting(&self) -> String {
        let (name, main) = (&self.at.name, &self.at.main);
        match self.screen.waits() {
            What::Moment if self.invites() && self.at.step() == Step::Waits => {
                t!("Opening the invitation on the group's server…")
            }
            What::Looks => t!("Looking for the device…"),
            What::Adds => t!("Waiting for %@…", name),
            What::Server => t!("Connecting to the group's server…"),
            What::MainAway => t!("Open CBB on %@.", main),
            What::MainLooks => t!("%@ is looking for the new device…", main),
            What::MainAsks if self.at.admin && !name.is_empty() => t!("Confirm %@ on %@.", name, main),
            What::MainAsks => t!("Confirm on the main device."),
            what => waiting(what),
        }
    }

    fn press(&self, name: &'static str, text: String, accent: bool) -> Option<Node> {
        let (app, own, of) = (self.ui.app.clone(), self.own.clone(), self.join.screen);
        let does: Act = Rc::new(move || {
            // The person goes on: the camera may read the same code again.
            own.seen.borrow_mut().forget();
            app.go(app.press(of, name, None));
        });
        let (look, presses) = (if accent { Look::Accent } else { Look::Normal }, does.clone());
        let push = press_as(self.screen, name, text, look, move || presses())?;
        if accent && !self.takes() && self.screen.can(name) {
            self.enter.replace(Some(does));
        }
        Some(push.key(name).across(Align::Fill))
    }

    /// A fingerprint of a key, which two people compare.
    fn compared(&self, fingerprint: &str) -> Node {
        label(fingerprint).id(self.id("fingerprint")).mono().bold().size(18.0).selects().centred()
    }

    /// The QR code of a text. The service gives the text alone.
    fn picture(&self, text: &str, name: String) -> Option<Node> {
        if self.own.made.borrow().0 != text {
            self.own.made.replace((text.to_owned(), qr::make(text)));
        }
        let rows = &self.own.made.borrow().1;
        let qr = || crate::ui::qr(rows, 260.0).id(self.id("qr")).name(name).across(Align::Middle);
        (!text.is_empty() && !rows.is_empty()).then(qr)
    }
}

fn given(ui: &Ui, join: &Join, own: &Own, text: String) {
    own.unread.replace(None);
    ui.app.go(ui.app.press(join.screen, join.code_button(), Some(With::Code(text))));
}

async fn open_file(ui: Rc<Ui>, join: Join, own: Rc<Own>, version: u64) {
    let Some(file) = ui.app.system.pick_invitation().await else { return };
    match read_invitation(file).await {
        Ok(text) => given(&ui, &join, &own, text),
        Err(e) => {
            own.unread.replace(Some((version, ui.app.tell.error(&e))));
            touch();
        }
    }
}

/// Eight digits in two groups.
fn grouped(digits: &str) -> String {
    match digits.split_at_checked(4) {
        Some((first, second)) if digits.len() == 8 => format!("{first} {second}"),
        _ => digits.to_owned(),
    }
}

fn heading(text: String) -> Node {
    label(text).size(20.0).bold().centred().heading()
}

fn hint(text: String) -> Node {
    dim(text, 14.0).centred()
}
