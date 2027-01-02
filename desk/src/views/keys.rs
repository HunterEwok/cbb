// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The sheets that hold a recovery key: a group is made (CR), moves here or
//! comes back here (MV), and the new key that is shown once.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::api::move_screen::{Row, Step};
use crate::api::process_answer::{Card, Sheet as KeySheet, sheet::Sheet as Key};
use crate::api::screen_press::{DeviceChoice, With};
use crate::api::{MoveScreen, Screen};
use crate::clock;
use crate::grid::{GROUPS_PER_ROW, ROWS, RecoveryGrid};
use crate::look::shapes::{self, Drawing};
use crate::model::devices::Reads;
use crate::model::logic::ScreenReads;
use crate::model::sheet::{Kind, Line, NewKey, Question, Sheet};
use crate::{content, files, names, t};

use super::Ui;
use super::parts::{MEDIUM, SMALL, dim, line, link, press, press_as, problem, rows, strong, waiting, waits};
use super::sheets::{close, frame};
use crate::kids;
use crate::ui::plan::{Fill, edges};
use crate::ui::{
    Act, Align, Foreign, Look, Node, button, check, column, field, foreign, label, paint, picture, pile, qr, ring, row,
    space, wrap,
};

pub fn create(ui: &Rc<Ui>, sheet: &Sheet) -> Node {
    use names::cr;
    let app = &ui.app;
    let screen = screen_of(ui, names::CR);
    if let Some(key) = app.new_key() {
        return new_key(ui, sheet, &screen, &key);
    }
    let mut kids = kids![
        problem("CR.problem", app.problem_of(Some(&screen))),
        screen.wait.as_ref().map(|_| waits("CR.wait", waiting(screen.waits()), None)),
        press(ui, &screen, cr::CREATE, t!("Create a group"), Look::Accent).map(|b| b.across(Align::Start)),
    ];
    kids.extend(in_file(ui, &screen, cr::KEYS_IN_FILE));
    let buttons = kids![space(), close(ui, sheet, cr::CANCEL, t!("Cancel"), true)];
    frame(ui, sheet, "create", t!("Create a group"), column(MEDIUM, kids), buttons, None).width(480.0)
}

/// The screen, or an empty one until the logic gave it.
fn screen_of(ui: &Ui, name: &str) -> Rc<Screen> {
    ui.app.screen(name).unwrap_or_else(|| Rc::new(Screen { name: name.to_owned(), ..Default::default() }))
}

/// The keys of the group would lie in a file, since this computer has no hardware for them.
fn in_file(ui: &Rc<Ui>, screen: &Screen, button: &'static str) -> Vec<Option<Node>> {
    if !screen.has(button) {
        return Vec::new();
    }
    let means = t!(
        "This computer has no hardware that keeps them. Whoever copies that file can act as the group's main device. A group made on a phone keeps its keys in the phone's hardware."
    );
    vec![
        Some(strong(t!("Keep the group's keys in a file?"))),
        Some(dim(means, 14.0)),
        press(ui, screen, button, t!("Continue"), Look::Normal).map(|b| b.across(Align::Start)),
    ]
}

/// The picture of the camera, or a struck-out one where the app may not use it.
pub fn camera(ui: &Ui, reads: Rc<dyn Fn(&str)>) -> Node {
    let inside = if ui.app.system.has_camera() {
        foreign(Foreign::Camera(reads)).key("sees")
    } else {
        picture(shapes::CAMERA_OFF, 44.0, paint().dim).across(Align::Middle).down(Align::Middle)
    };
    pile(kids![inside])
        .key("camera")
        .id("camera")
        .height(280.0)
        .radius(paint().theme.style.card.min(20.0))
        .ground(Fill::Flat(paint().soft))
        .clips()
}

// MARK: The move

/// What the person gives of the old key. It goes once the logic has it.
#[derive(Default)]
struct Given {
    grid: RefCell<RecoveryGrid>,
    /// The group that the cursor goes to.
    focus: Cell<Option<usize>>,
    pin: RefCell<String>,
    card: Cell<bool>,
    /// The person adds the key of an earlier move.
    earlier: Cell<bool>,
    /// The camera read a code. It rests then, or it would read the same one again and again.
    scanned: Cell<bool>,
    at: Cell<(i32, bool)>,
}

impl Given {
    fn forget(&self) {
        self.grid.borrow_mut().clear();
        self.focus.set(None);
        self.pin.take();
        self.card.set(false);
        self.earlier.set(false);
        self.scanned.set(false);
    }
}

pub fn moves(ui: &Rc<Ui>, sheet: &Sheet) -> Node {
    use names::mv;
    let app = &ui.app;
    let screen = screen_of(ui, names::MV);
    if let Some(key) = app.new_key() {
        return new_key(ui, sheet, &screen, &key);
    }
    let none = MoveScreen::default();
    let at = content!(Some(&*screen), Move).unwrap_or(&none);
    let given = ui.of(sheet, "given", Given::default);
    if given.at.replace((at.step, at.again)) != (at.step, at.again) {
        given.forget();
    }
    let step = match at.step() {
        Step::KeysInFile => in_file(ui, &screen, mv::KEYS_IN_FILE),
        Step::Key => key(ui, &screen, &given, mv::KEY_SHEET, mv::KEY_CARD),
        Step::Devices if given.earlier.get() && screen.has(mv::EARLIER_SHEET) => {
            let text = t!(
                "If the group moved to the lost main device with this same recovery key, give the key that was made then."
            );
            let back = given.clone();
            let mut kids = vec![Some(label(text))];
            kids.extend(key(ui, &screen, &given, mv::EARLIER_SHEET, mv::EARLIER_CARD));
            kids.push(Some(link("MV.back", t!("Back"), move || back.earlier.set(false)).across(Align::Start)));
            kids
        }
        Step::Devices => who(ui, &screen, at, &given),
        _ => vec![press(ui, &screen, mv::RETRY, t!("Try again"), Look::Normal).map(|b| b.across(Align::Start))],
    };
    let mut kids = kids![
        problem("MV.problem", app.problem_of(Some(&screen))),
        screen.wait.as_ref().map(|_| waits("MV.wait", waiting(screen.waits()), None)),
    ];
    kids.extend(step);
    let title =
        if at.restores || !app.in_group() { t!("Restore a group") } else { t!("Move the group to this device") };
    let buttons = kids![space(), close(ui, sheet, mv::CANCEL, t!("Cancel"), false)];
    frame(ui, sheet, "move", title, column(MEDIUM, kids), buttons, None).width(480.0)
}

/// The recovery key: the sheet's code, its text, or a YubiKey.
fn key(ui: &Rc<Ui>, screen: &Screen, given: &Rc<Given>, sheet: &'static str, card: &'static str) -> Vec<Option<Node>> {
    let able = screen.can(sheet);
    let by_card = given.card.get();
    let text = if by_card { t!("Use the sheet instead") } else { t!("Use a YubiKey instead") };
    let turns = given.clone();
    let other = link("MV.other", text, move || turns.card.set(!by_card)).enabled(able).across(Align::Start);
    if by_card {
        by_yubikey(ui, screen, given, card, able, other)
    } else {
        by_sheet(ui, screen, given, sheet, able, other)
    }
}

fn by_yubikey(
    ui: &Rc<Ui>,
    screen: &Screen,
    given: &Rc<Given>,
    card: &'static str,
    able: bool,
    other: Node,
) -> Vec<Option<Node>> {
    let uses: Act = {
        let (app, given) = (ui.app.clone(), given.clone());
        Rc::new(move || {
            if is_pin(&given.pin.borrow()) && app.screen(names::MV).is_some_and(|s| s.can(card)) {
                let with = With::Card(Card { pin: given.pin.take(), ..Default::default() });
                app.go(app.press(names::MV, card, Some(with)));
            }
        })
    };
    let pin = given.pin.borrow().clone();
    let fits = is_pin(&pin);
    let (takes, enters) = (given.clone(), uses.clone());
    let entry = field(pin, move |text| _ = takes.pin.replace(text))
        .id("MV.pin")
        .name(t!("The YubiKey's PIN"))
        .secret(true)
        .enabled(able)
        .focus(true)
        .enters(enters);
    let go = press_as(screen, card, t!("Use the YubiKey"), Look::Accent, move || uses());
    kids![
        dim(t!("The YubiKey's PIN"), 13.0),
        entry,
        go.map(|b| b.enabled(screen.can(card) && fits).across(Align::Start)),
        other,
        dim(t!("Plug the YubiKey in, type its PIN, then touch it when it blinks."), 13.0),
    ]
}

fn by_sheet(
    ui: &Rc<Ui>,
    screen: &Screen,
    given: &Rc<Given>,
    sheet: &'static str,
    able: bool,
    other: Node,
) -> Vec<Option<Node>> {
    let reads = {
        let (app, given) = (ui.app.clone(), given.clone());
        move |text: &str| {
            let can = app.screen(names::MV).is_some_and(|s| s.can(sheet));
            if can && !given.scanned.replace(true) {
                let with = With::Sheet(KeySheet { sheet: Some(Key::Qr(text.to_owned())) });
                app.go(app.press(names::MV, sheet, Some(with)));
            }
        }
    };
    let (app, text) = (ui.app.clone(), given.clone());
    let goes = move || {
        let with = With::Sheet(KeySheet { sheet: Some(Key::Text(text.grid.borrow().text())) });
        app.go(app.press(names::MV, sheet, Some(with)));
    };
    let go = press_as(screen, sheet, t!("Continue"), Look::Accent, goes);
    let sees = ui.app.system.has_camera();
    let camera = if !sees {
        None
    } else if given.scanned.get() {
        let again = given.clone();
        let does = move || again.scanned.set(false);
        Some(button("MV.scan", t!("Scan again"), Look::Normal, does).across(Align::Start))
    } else {
        able.then(|| self::camera(ui, Rc::new(reads)))
    };
    let focus = given.focus.get();
    let cell = |i: usize| {
        let takes = given.clone();
        let types = move |text: String| {
            let next = takes.grid.borrow_mut().take(&text, i);
            if next != i {
                takes.focus.set(Some(next));
            }
        };
        let text = given.grid.borrow().cells()[i].clone();
        let one = field(text, types).id(format!("MV.group.{i}")).name(format!("{} {}", t!("Recovery key"), i + 1));
        Some(one.mono().centred().grow().enabled(able).focus(focus == Some(i)).min_width(40.0))
    };
    let line = |r: usize| Some(row(6.0, (r * GROUPS_PER_ROW..(r + 1) * GROUPS_PER_ROW).map(cell).collect()));
    let means = if sees {
        t!(
            "Scan the code on the group's recovery sheet, or type its text. The key stays on this device only for this change."
        )
    } else {
        t!(
            "Type the recovery key from the sheet, or paste its QR code's text. The key stays on this device only for this change."
        )
    };
    let empty = given.grid.borrow().is_empty();
    kids![
        camera,
        column(6.0, (0..ROWS).map(line).collect()),
        go.map(|b| b.enabled(able && !empty).across(Align::Start)),
        other,
        dim(means, 13.0),
    ]
}

fn is_pin(pin: &str) -> bool {
    (6..=8).contains(&pin.len())
}

/// Who stays. This device is there without a choice.
fn who(ui: &Rc<Ui>, screen: &Screen, at: &MoveScreen, given: &Rc<Given>) -> Vec<Option<Node>> {
    use names::mv;
    let made = if at.made_ms > 0 { clock::date(clock::local(at.made_ms)) } else { String::new() };
    let from: Vec<&str> = [at.from.as_str(), made.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
    let note = |id: &str, icon: &'static Drawing, bad: bool, text: String| {
        line(icon, label(text).id(id), if bad { paint().danger } else { paint().dim }, 18.0)
    };
    let older = || {
        let text = t!(
            "The group has changed since this copy was made: a device that was removed meanwhile may be in the list again. Untick it."
        );
        note("MV.older", shapes::WARNING, true, text)
    };
    let alone = || {
        let text = t!("No other device of the group answered, so the group may have changed since this copy was made.");
        note("MV.alone", shapes::WARNING, true, text)
    };
    let again = || {
        let text =
            t!("The devices that the lost main device added are not in this list. Add them again after the move.");
        note("MV.again", shapes::INFO, false, text)
    };
    let earlier = given.clone();
    let earlier = link("MV.earlier", t!("Add an earlier key"), move || earlier.earlier.set(true))
        .enabled(screen.can(mv::EARLIER_SHEET))
        .across(Align::Start);
    let go =
        |name: &'static str, text: String| press(ui, screen, name, text, Look::Accent).map(|b| b.across(Align::Start));
    kids![
        strong(t!("Who stays in the group")),
        at.older.then(older),
        at.alone.then(alone),
        at.again.then(again),
        rows(at.devices.iter().map(|r| stays(ui, screen, r)).collect()),
        (!from.is_empty()).then(|| dim(t!("The copy of the group: %@", from.join(", ")), 13.0).id("MV.copy")),
        dim(t!("An unticked device is removed, and joins again only as a new device."), 13.0),
        go(mv::MOVE_AGAIN, t!("Make this device the main device")),
        go(mv::DEVICES_NEXT, t!("Continue")),
        screen.has(mv::EARLIER_SHEET).then_some(earlier),
    ]
}

fn stays(ui: &Rc<Ui>, screen: &Screen, r: &Row) -> Option<Node> {
    use names::mv;
    let device = r.device.as_ref()?;
    let (app, id, name) = (ui.app.clone(), device.id.clone(), device.shown());
    let changes = move |stays| {
        let with = With::Device(DeviceChoice { device: id.clone(), stays });
        app.go(app.press(names::MV, mv::DEVICE, Some(with)));
    };
    let says = match (r.me, r.stays) {
        (true, _) => t!("This device"),
        (_, true) => t!("Stays"),
        _ => t!("Removed"),
    };
    let tick = check("", r.stays, changes)
        .id(format!("{}.{}", mv::DEVICE, files::hex(&device.id)))
        .name(name.clone())
        .hint(says.clone())
        .enabled(!r.me && screen.can(mv::DEVICE))
        .down(Align::Middle);
    let main = r.main.then(|| dim(t!("Main device until now"), 12.0));
    let words = column(0.0, kids![label(name), main, dim(says, 12.0)]).grow();
    Some(row(SMALL, kids![tick, words]).key(device.id_hex()).margin(edges(MEDIUM, 6.0)))
}

// MARK: The new key

fn new_key(ui: &Rc<Ui>, sheet: &Sheet, screen: &Screen, key: &Rc<NewKey>) -> Node {
    let app = &ui.app;
    let rests = app.busy() || screen.wait.is_some();
    let id = |part: &str| format!("{}.{part}", screen.name);
    let keeps = |kept: bool| {
        let app = app.clone();
        move |_| {
            let keeps = app.clone();
            app.go(async move { keeps.keep_key(kept).await });
        }
    };
    let on_card = key.on_card.get();
    let why = app.problem_of(Some(screen));
    let qr = (!key.modules.is_empty())
        .then(|| qr(&key.modules, 200.0).id(id("qr")).name(t!("QR code")).across(Align::Middle));
    let text = key.lines.iter().map(|l| Some(label(l.clone()).mono().size(16.0))).collect();
    let prints = {
        let (app, key) = (app.clone(), key.clone());
        move || {
            let (prints, key) = (app.clone(), key.clone());
            app.go(async move {
                if let Err(e) = prints.system.print_recovery(&key.lines, &key.modules).await {
                    prints.failed(&e);
                }
            });
        }
    };
    let writes = {
        let app = app.clone();
        move || {
            let seals = app.clone();
            let does = move |pin| {
                let app = seals.clone();
                seals.go(async move { app.seal_key(pin).await });
            };
            let text = t!("Plug the YubiKey in and type its PIN. Touch it when it blinks.");
            app.ask(Question::new("pin", t!("Write to YubiKey"), t!("Continue"), does).text(text).line(Line {
                label: t!("The YubiKey's PIN"),
                first: String::new(),
                secret: true,
                fits: Box::new(is_pin),
            }));
        }
    };
    let buttons = kids![
        app.system.prints().then(|| button(&id("print"), t!("Print"), Look::Normal, prints).enabled(!rests)),
        button(&id("yubikey"), t!("Write to YubiKey"), Look::Normal, writes).enabled(!rests && !on_card),
        (app.busy() && screen.wait.is_none()).then(|| ring(18.0).down(Align::Middle).quiet()),
    ];
    let how = if app.system.prints() {
        t!("Print this sheet or save it as a PDF now. It shows only this once.")
    } else {
        t!("Write the key down on paper now, or write it to a YubiKey.")
    };
    let message = app.message().filter(|_| why.is_none());
    let moves = key.moves && !on_card;
    let body = column(
        MEDIUM,
        kids![
            dim(
                t!(
                    "Only with it can the group move to another main device if this device is lost. It is shown only now."
                ),
                14.0
            ),
            moves.then(|| label(t!(
                "This is the group's new recovery key. The group moves to this device when you are done here."
            ))),
            qr,
            column(4.0, text).id(id("key")).across(Align::Middle),
            label(how).size(13.0),
            screen.wait.as_ref().map(|_| waits(&id("wait"), waiting(screen.waits()), None)),
            problem(&id("problem"), why),
            message.map(|text| label(text).id(id("message")).size(13.0).live()),
            wrap(SMALL, buttons),
        ],
    );
    let asks = |question: Box<dyn Fn() -> Question>| {
        let app = app.clone();
        move || app.ask(question())
    };
    let done = if on_card {
        let keeps = keeps(true);
        button(&id("done"), t!("Done"), Look::Accent, move || keeps(()))
    } else {
        let keeps = keeps(true);
        let question = move || {
            let keeps = keeps.clone();
            Question::new("kept", t!("Did you keep the sheet?"), t!("I kept it"), move |_| keeps(())).or_back()
        };
        button(&id("done"), t!("I kept it"), Look::Accent, asks(Box::new(question)))
    };
    let skip = (!on_card).then(|| {
        let drops = keeps(false);
        let question = move || {
            let drops = drops.clone();
            let (title, yes) = (t!("Leave without saving the recovery key?"), t!("Leave without saving"));
            let text =
                t!("Without it, losing this device means making a new group and joining every device to it again.");
            Question::new("unsaved", title, yes, move |_| drops(())).text(text).danger().or_back()
        };
        button(&id("skip"), t!("Leave without saving"), Look::Normal, asks(Box::new(question))).enabled(!rests)
    });
    let cancel = (matches!(*sheet.kind, Kind::Move) && screen.has(names::mv::CANCEL))
        .then(|| close(ui, sheet, names::mv::CANCEL, t!("Cancel"), false));
    let buttons = kids![cancel, space(), skip, done.enabled(!rests)];
    frame(ui, sheet, "new-key", t!("Save the group's recovery key"), body, buttons, None).width(500.0)
}
