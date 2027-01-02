// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The parts of the window.

use std::path::PathBuf;
use std::rc::Rc;

use crate::look::shapes::{self, Drawing};
use crate::model::devices::Connection;

use super::menu::Line;
use super::plan::{Edges, Face, Fill, Mark, Plan, edges};
use super::skin::{Color, paint};

/// Does something.
pub type Act = Rc<dyn Fn()>;
/// Gives the lines of a menu once it opens.
pub type Opens = Rc<dyn Fn() -> Vec<Line>>;

/// Where a part stands in more room than it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    /// It takes the room, to its most size, and stands in the middle then.
    #[default]
    Fill,
    Start,
    Middle,
    End,
}

/// How large a part is, without its margin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub min_width: f64,
    pub min_height: f64,
    pub max_width: f64,
    pub max_height: f64,
    pub margin: Edges,
    pub across: Align,
    pub down: Align,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            width: None,
            height: None,
            min_width: 0.0,
            min_height: 0.0,
            max_width: f64::INFINITY,
            max_height: f64::INFINITY,
            margin: Edges::default(),
            across: Align::Fill,
            down: Align::Fill,
        }
    }
}

/// A key, whatever the system calls it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// A letter, small, or a digit.
    Char(char),
    Enter,
    Escape,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Other,
}

/// A pressed key with what was held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub key: Key,
    pub ctrl: bool,
    pub alt: bool,
}

/// Hears how wide and high a part is.
pub type HearsSize = Rc<dyn Fn(f64, f64)>;

/// A drag inside the window.
pub struct Dragging {
    pub begins: Act,
    pub ends: Act,
    /// Whether what is dragged now may go here.
    pub may: Rc<dyn Fn() -> bool>,
    /// It comes over this.
    pub enters: Act,
    /// It was dropped here.
    pub dropped: Act,
}

/// A part of the window as it should be now.
pub struct Node {
    /// Tells it from its neighbours of the same kind where they come, go or move.
    pub key: String,
    /// Its name for the tests: the one of its button in docs/scenario.md where it has one.
    pub id: String,
    /// What a screen reader says for it, where that is not its text.
    pub name: String,
    /// What a screen reader adds.
    pub hint: String,
    /// Shown when the pointer rests on it.
    pub tip: String,
    pub limits: Limits,
    pub opacity: f64,
    pub enabled: bool,
    /// It takes the room that its neighbours in a row or a column leave.
    pub grows: bool,
    /// A screen reader skips it, as an icon beside its word.
    pub silent: bool,
    /// A screen reader says it when it changes.
    pub live: bool,
    /// A heading of a screen, from which to which a screen reader jumps.
    pub heading: bool,
    /// Something covers it: no key goes there.
    pub covered: bool,
    /// What a right click, a hold or the menu key opens.
    pub menu: Option<Opens>,
    /// Files dropped here go to this.
    pub takes_files: Option<Rc<dyn Fn(Vec<PathBuf>)>>,
    pub drag: Option<Dragging>,
    /// A press of a key that nothing inside took; true when this took it.
    pub keys: Option<Rc<dyn Fn(Chord) -> bool>>,
    /// The room that it got.
    pub sized: Option<HearsSize>,
    pub kind: Kind,
}

pub enum Kind {
    Label(Label),
    Panel(Panel),
    Push(Push),
    Switch {
        on: bool,
        changes: Rc<dyn Fn(bool)>,
    },
    Check {
        text: String,
        on: bool,
        changes: Rc<dyn Fn(bool)>,
    },
    Field(Field),
    Pick {
        choices: Vec<(String, String)>,
        chosen: String,
        changes: Rc<dyn Fn(&str)>,
    },
    /// What does not fit scrolls down.
    Scroll(Rc<Node>),
    /// How far something is, from 0 to 1; nothing while that is not known.
    Progress(Option<f64>),
    /// Something is under way.
    Ring,
    /// What only the app that draws it has. One key is one of them.
    Foreign(Foreign),
}

/// What the tree only places.
#[derive(Clone)]
pub enum Foreign {
    /// The picture of the camera, which gives each code that it reads.
    Camera(Rc<dyn Fn(&str)>),
    /// The app's own picture.
    Picture,
    /// The part of a window by which it is moved.
    Grip,
    /// The system's own buttons of a window, on this side of it.
    Controls(Align),
}

/// Words.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    pub size: f64,
    pub bold: bool,
    pub mono: bool,
    pub color: Color,
    pub align: Align,
    /// The most lines, cut with dots; 0 for as many as it needs.
    pub lines: i32,
    /// The person can mark it and copy it.
    pub selects: bool,
}

/// A surface with parts on it, in a plan.
#[derive(Default)]
pub struct Panel {
    pub plan: Plan,
    pub face: Face,
    pub pad: Edges,
    pub kids: Vec<Rc<Node>>,
    /// It is a dialog for a screen reader.
    pub dialog: bool,
    /// It takes the focus without being a button, as a tile that is dragged.
    pub takes_focus: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    #[default]
    Normal,
    Accent,
    Danger,
    /// A word or an icon without a surface.
    Plain,
    /// Plain, in the colour of what takes something away.
    PlainDanger,
    /// It is no more than its content, such as a tile, which has a surface of its own.
    Bare,
}

impl Look {
    pub fn ink(self) -> Color {
        let p = paint();
        match self {
            Look::Accent => p.on_accent,
            Look::Danger | Look::PlainDanger => p.danger,
            Look::Plain => p.accent,
            Look::Normal | Look::Bare => p.text,
        }
    }

    pub const fn class(self) -> &'static str {
        match self {
            Look::Normal => "normal",
            Look::Accent => "accent",
            Look::Danger => "danger",
            Look::Plain => "plain",
            Look::PlainDanger => "plain-danger",
            Look::Bare => "bare",
        }
    }
}

/// Something to press.
pub struct Push {
    pub look: Look,
    pub does: Option<Act>,
    /// A menu that opens instead.
    pub opens: Option<Opens>,
    /// It stays pressed; nothing for a button that does not.
    pub on: Option<bool>,
    /// The corner's radius; the theme's for buttons when nothing.
    pub radius: Option<f64>,
    pub pad: Edges,
    /// Where its content stands.
    pub inside: Align,
    pub kid: Rc<Node>,
    /// The focus goes to it when it appears.
    pub focus: bool,
}

/// A line to type in.
pub struct Field {
    pub text: String,
    pub hollow: String,
    pub secret: bool,
    pub mono: bool,
    pub centred: bool,
    /// Enter was pressed.
    pub enters: Option<Act>,
    /// The focus goes to it when this becomes true.
    pub focus: bool,
    pub changes: Rc<dyn Fn(String)>,
}

/// The parts of a row, a column or a box, each there or not.
#[macro_export]
macro_rules! kids {
    ($($kid:expr),* $(,)?) => {{
        let all: Vec<Option<$crate::ui::Node>> = vec![$($kid.into()),*];
        all
    }};
}

// MARK: The kinds

pub fn node(kind: Kind) -> Node {
    Node {
        key: String::new(),
        id: String::new(),
        name: String::new(),
        hint: String::new(),
        tip: String::new(),
        limits: Limits::default(),
        opacity: 1.0,
        enabled: true,
        grows: false,
        silent: false,
        live: false,
        heading: false,
        covered: false,
        menu: None,
        takes_files: None,
        drag: None,
        keys: None,
        sized: None,
        kind,
    }
}

pub fn label(text: impl Into<String>) -> Node {
    node(Kind::Label(Label {
        text: text.into(),
        size: 14.0,
        bold: false,
        mono: false,
        color: paint().text,
        align: Align::Start,
        lines: 0,
        selects: false,
    }))
}

fn panel(plan: Plan, kids: Vec<Option<Node>>) -> Node {
    node(Kind::Panel(Panel { plan, kids: kids.into_iter().flatten().map(Rc::new).collect(), ..Default::default() }))
}

/// Parts one under another. The one that grows takes the room that is left.
pub fn column(gap: f64, kids: Vec<Option<Node>>) -> Node {
    panel(Plan::Column { gap }, kids)
}

/// Parts one beside another.
pub fn row(gap: f64, kids: Vec<Option<Node>>) -> Node {
    panel(Plan::Row { gap }, kids)
}

/// A surface with its parts one over another.
pub fn pile(kids: Vec<Option<Node>>) -> Node {
    panel(Plan::Pile, kids)
}

/// Parts that go to the next line where the width ends.
pub fn wrap(gap: f64, kids: Vec<Option<Node>>) -> Node {
    panel(Plan::Wrap { gap }, kids)
}

/// Tiles in rows: as many columns as fit, all of one width and height.
pub fn tiles(least: f64, most: f64, tall: f64, gap: f64, kids: Vec<Option<Node>>) -> Node {
    panel(Plan::Tiles { least, most, tall, gap }, kids)
}

/// Parts placed by where their middles are, as parts of the smaller side
/// around the centre, over circles of these radii.
pub fn places(rings: Vec<f64>, line: Color, kids: Vec<(Node, f64, f64)>) -> Node {
    let (kids, at): (Vec<_>, Vec<_>) = kids.into_iter().map(|(n, x, y)| (Some(n), (x, y))).unzip();
    let mut n = panel(Plan::Places { at }, kids);
    if let Kind::Panel(p) = &mut n.kind {
        p.face.rings = rings;
        p.face.line = Some(line);
    }
    n
}

pub fn space() -> Node {
    pile(vec![]).grow().quiet()
}

pub fn ring(size: f64) -> Node {
    node(Kind::Ring).width(size).height(size)
}

pub fn progress(part: Option<f64>) -> Node {
    node(Kind::Progress(part))
}

pub fn scroll(kid: Node) -> Node {
    node(Kind::Scroll(Rc::new(kid)))
}

pub fn foreign(what: Foreign) -> Node {
    node(Kind::Foreign(what))
}

fn drawn(marks: Vec<Mark>, size: f64, grid: f64) -> Node {
    let face = Face { marks, grid, ..Default::default() };
    node(Kind::Panel(Panel { face, ..Default::default() })).width(size).height(size)
}

/// An icon in a colour.
pub fn picture(drawing: &'static Drawing, size: f64, color: Color) -> Node {
    struck(drawing, size, color, false)
}

/// The same, struck through where that is so.
pub fn struck(drawing: &'static Drawing, size: f64, color: Color, off: bool) -> Node {
    let line = (!drawing.line.is_empty()).then_some(Mark { data: drawing.line, color, width: 1.8 });
    let fill = (!drawing.fill.is_empty()).then_some(Mark { data: drawing.fill, color, width: 0.0 });
    let strike = off.then_some(Mark { data: "M4 4L20 20", color, width: 1.8 });
    let mut n = drawn(line.into_iter().chain(fill).chain(strike).collect(), size, 24.0).quiet();
    if let Kind::Panel(p) = &mut n.kind {
        // An arrow points the way that the person reads.
        p.face.turns = std::ptr::eq(drawing, shapes::BACK) || std::ptr::eq(drawing, shapes::FORWARD);
    }
    n
}

/// How the exchange stands.
pub fn connection(state: Connection, size: f64) -> Node {
    let marks = shapes::connection(state).iter().map(|i| Mark {
        data: i.data,
        color: super::skin::color(i.color),
        width: i.width,
    });
    drawn(marks.collect(), size, if state.explained() { 37.0 } else { 40.8 })
}

/// A QR code, from rows of 1 and 0.
pub fn qr(rows: &[String], size: f64) -> Node {
    let mut n = drawn(vec![], size, 24.0);
    if let Kind::Panel(p) = &mut n.kind {
        p.face.code = rows.to_vec();
    }
    n
}

pub fn switch(on: bool, changes: impl Fn(bool) + 'static) -> Node {
    node(Kind::Switch { on, changes: Rc::new(changes) })
}

pub fn check(text: impl Into<String>, on: bool, changes: impl Fn(bool) + 'static) -> Node {
    node(Kind::Check { text: text.into(), on, changes: Rc::new(changes) })
}

pub fn field(text: impl Into<String>, changes: impl Fn(String) + 'static) -> Node {
    node(Kind::Field(Field {
        text: text.into(),
        hollow: String::new(),
        secret: false,
        mono: false,
        centred: false,
        enters: None,
        focus: false,
        changes: Rc::new(changes),
    }))
}

pub fn pick(choices: Vec<(String, String)>, chosen: &str, changes: impl Fn(&str) + 'static) -> Node {
    node(Kind::Pick { choices, chosen: chosen.to_owned(), changes: Rc::new(changes) })
}

/// Something to press with any content.
pub fn push(look: Look, kid: Node, does: impl Fn() + 'static) -> Node {
    node(Kind::Push(Push {
        look,
        does: Some(Rc::new(does)),
        opens: None,
        on: None,
        radius: None,
        pad: if look == Look::Bare { Edges::default() } else { edges(14.0, 6.0) },
        inside: if look == Look::Bare { Align::Fill } else { Align::Middle },
        kid: Rc::new(kid),
        focus: false,
    }))
    .down(Align::Middle)
}

/// A button with a word.
pub fn button(id: &str, text: impl Into<String>, look: Look, does: impl Fn() + 'static) -> Node {
    let text = text.into();
    push(look, label(text.clone()).color(look.ink()).centred().quiet(), does).id(id).name(text)
}

/// A button with an icon, which its name says.
pub fn icon(id: &str, drawing: &'static Drawing, name: impl Into<String>, does: impl Fn() + 'static) -> Node {
    icon_as(id, drawing, name, 18.0, Look::Plain, does)
}

pub fn icon_as(
    id: &str,
    drawing: &'static Drawing,
    name: impl Into<String>,
    size: f64,
    look: Look,
    does: impl Fn() + 'static,
) -> Node {
    let name = name.into();
    push(look, picture(drawing, size, look.ink()), does).id(id).name(name.clone()).tip(name).pad(edges(7.0, 7.0))
}

// MARK: What they have in common

/// Sets a part of what the node has.
macro_rules! sets {
    ($($(#[$doc:meta])* $name:ident($value:ident: $of:ty) $(-> $($path:ident).+)?;)+) => {
        $(sets!(@ $(#[$doc])* $name $value $of, $($($path).+)?);)+
    };
    (@ $(#[$doc:meta])* $name:ident $value:ident $of:ty, $($path:ident).+) => {
        $(#[$doc])*
        pub fn $name(mut self, $value: $of) -> Node {
            self.$($path).+ = $value.into();
            self
        }
    };
}

impl Node {
    /// What tells it from its neighbours where they come and go: its key or its
    /// id, else that of the first part in it that has one. "" where none has.
    pub fn mark(&self) -> &str {
        let own = if self.key.is_empty() { &self.id } else { &self.key };
        let inside = match &self.kind {
            _ if !own.is_empty() => return own,
            Kind::Panel(panel) => &panel.kids[..],
            Kind::Push(push) => std::slice::from_ref(&push.kid),
            Kind::Scroll(kid) => std::slice::from_ref(kid),
            _ => &[],
        };
        inside.iter().map(|kid| kid.mark()).find(|mark| !mark.is_empty()).unwrap_or_default()
    }

    sets! {
        key(key: impl Into<String>) -> key;
        id(id: impl Into<String>) -> id;
        name(name: impl Into<String>) -> name;
        hint(hint: impl Into<String>) -> hint;
        tip(tip: impl Into<String>) -> tip;
        margin(margin: Edges) -> limits.margin;
        across(across: Align) -> limits.across;
        down(down: Align) -> limits.down;
        width(width: f64) -> limits.width;
        height(height: f64) -> limits.height;
        min_width(least: f64) -> limits.min_width;
        min_height(least: f64) -> limits.min_height;
        max_width(most: f64) -> limits.max_width;
        max_height(most: f64) -> limits.max_height;
        opacity(opacity: f64) -> opacity;
        enabled(enabled: bool) -> enabled;
        covered(covered: bool) -> covered;
    }

    pub fn grow(mut self) -> Node {
        self.grows = true;
        self
    }

    /// A screen reader skips it.
    pub fn quiet(mut self) -> Node {
        self.silent = true;
        self
    }

    /// A screen reader says it when it changes.
    pub fn live(mut self) -> Node {
        self.live = true;
        self
    }

    pub fn heading(mut self) -> Node {
        self.heading = true;
        self
    }

    pub fn menu(mut self, opens: impl Fn() -> Vec<Line> + 'static) -> Node {
        self.menu = Some(Rc::new(opens));
        self
    }

    pub fn takes_files(mut self, takes: impl Fn(Vec<PathBuf>) + 'static) -> Node {
        self.takes_files = Some(Rc::new(takes));
        self
    }

    pub fn drag(mut self, drag: Dragging) -> Node {
        self.drag = Some(drag);
        self
    }

    pub fn keys(mut self, takes: impl Fn(Chord) -> bool + 'static) -> Node {
        self.keys = Some(Rc::new(takes));
        self
    }

    pub fn sized(mut self, hears: impl Fn(f64, f64) + 'static) -> Node {
        self.sized = Some(Rc::new(hears));
        self
    }

    // MARK: Words

    fn words(mut self, sets: impl FnOnce(&mut Label)) -> Node {
        match &mut self.kind {
            Kind::Label(l) => sets(l),
            _ => unreachable!("only a label has words"),
        }
        self
    }

    pub fn size(self, size: f64) -> Node {
        self.words(|l| l.size = size)
    }

    pub fn bold(self) -> Node {
        self.words(|l| l.bold = true)
    }

    pub fn color(self, color: Color) -> Node {
        self.words(|l| l.color = color)
    }

    pub fn align(self, align: Align) -> Node {
        self.words(|l| l.align = align)
    }

    /// In the middle of its line.
    pub fn centred(mut self) -> Node {
        match &mut self.kind {
            Kind::Field(f) => f.centred = true,
            Kind::Label(l) => l.align = Align::Middle,
            _ => unreachable!("only words stand in the middle"),
        }
        self
    }

    pub fn lines(self, most: i32) -> Node {
        self.words(|l| l.lines = most)
    }

    pub fn selects(self) -> Node {
        self.words(|l| l.selects = true)
    }

    pub fn mono(mut self) -> Node {
        match &mut self.kind {
            Kind::Field(f) => f.mono = true,
            Kind::Label(l) => l.mono = true,
            _ => unreachable!("only words have a face"),
        }
        self
    }

    // MARK: Surfaces

    fn surface(mut self, sets: impl FnOnce(&mut Panel)) -> Node {
        match &mut self.kind {
            Kind::Panel(p) => sets(p),
            _ => unreachable!("only a panel has a surface"),
        }
        self
    }

    pub fn ground(self, ground: Fill) -> Node {
        self.surface(|p| p.face.ground = ground)
    }

    /// An outline of this width, 0 for none.
    pub fn line(self, color: Color, stroke: f64) -> Node {
        self.surface(|p| (p.face.line, p.face.stroke) = ((stroke > 0.0).then_some(color), stroke))
    }

    /// The outline of what is off is dashed.
    pub fn dashed(self, dashed: bool) -> Node {
        self.surface(|p| p.face.dashed = dashed)
    }

    /// Nothing of its parts shows outside its corners.
    pub fn clips(self) -> Node {
        self.surface(|p| p.face.clips = true)
    }

    pub fn dialog(self) -> Node {
        self.surface(|p| p.dialog = true)
    }

    pub fn takes_focus(self) -> Node {
        self.surface(|p| p.takes_focus = true)
    }

    /// The room around its content.
    pub fn pad(mut self, pad: Edges) -> Node {
        match &mut self.kind {
            Kind::Panel(p) => p.pad = pad,
            Kind::Push(p) => p.pad = pad,
            _ => unreachable!("only a surface has room inside"),
        }
        self
    }

    pub fn radius(mut self, radius: f64) -> Node {
        match &mut self.kind {
            Kind::Panel(p) => p.face.radius = radius,
            Kind::Push(p) => p.radius = Some(radius),
            _ => unreachable!("only a surface has corners"),
        }
        self
    }

    // MARK: Buttons and fields

    fn pushes(mut self, sets: impl FnOnce(&mut Push)) -> Node {
        match &mut self.kind {
            Kind::Push(p) => sets(p),
            _ => unreachable!("only a button is pressed"),
        }
        self
    }

    /// It stays pressed, or not.
    pub fn on(self, on: bool) -> Node {
        self.pushes(|p| p.on = Some(on))
    }

    pub fn opens(self, lines: impl Fn() -> Vec<Line> + 'static) -> Node {
        self.pushes(|p| {
            p.opens = Some(Rc::new(lines));
            p.does = None;
        })
    }

    /// Its content fills it.
    pub fn filled(self) -> Node {
        self.pushes(|p| p.inside = Align::Fill).across(Align::Fill)
    }

    pub fn focus(mut self, focus: bool) -> Node {
        match &mut self.kind {
            Kind::Push(p) => p.focus = focus,
            Kind::Field(f) => f.focus = focus,
            _ => unreachable!("only a button or a field asks for the focus"),
        }
        self
    }

    fn typing(mut self, sets: impl FnOnce(&mut Field)) -> Node {
        match &mut self.kind {
            Kind::Field(f) => sets(f),
            _ => unreachable!("only a field is typed in"),
        }
        self
    }

    /// What stands in an empty field.
    pub fn hollow(self, text: impl Into<String>) -> Node {
        self.typing(|f| f.hollow = text.into())
    }

    pub fn secret(self, secret: bool) -> Node {
        self.typing(|f| f.secret = secret)
    }

    pub fn enters(self, does: Act) -> Node {
        self.typing(|f| f.enters = Some(does))
    }
}
