// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Lays a screen of desk/ out in lines of text. A column puts its parts one
//! under another, a row one beside another, or one under another where the
//! width ends; surfaces, icons and sizes in points are a window's and go.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use cbb_desk::look::shapes;
use cbb_desk::ui::node::{Field, Push};
use cbb_desk::ui::plan::Plan;
use cbb_desk::ui::{Act, Align, Chord, Kind, Label, Look, Node, Opens, Panel, paint};
use ratatui_core::style::{Modifier, Style};

use crate::face::Face;
use crate::words::{self, clean, cut, wide};

/// Points of a window for one cell across.
const POINTS: f64 = 8.0;
/// As wide as everything is when only its own width is asked for.
const ENDLESS: usize = 10_000;
/// The narrowest that a part which takes the rest of a row may be.
const LEAST: usize = 20;
/// The rows that a part with a scrolled inside needs at least.
const LEAST_ROWS: usize = 3;
const FIELD: usize = 50;
const BAR: usize = 40;
/// The white modules around a QR code.
pub const QUIET: usize = 2;

pub type Takes = Rc<dyn Fn(Chord) -> bool>;

/// A stretch of text in one line.
pub struct Piece {
    pub x: i32,
    pub y: i32,
    pub text: String,
    pub style: Style,
}

/// What the person goes to with the keys.
pub struct Spot {
    /// The way to it in the tree, by which it is found again in the next drawing.
    pub path: String,
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Where the cursor of a field stands, from the spot's own corner.
    pub cursor: i32,
    pub what: What,
    pub enabled: bool,
    /// It takes the focus when it appears.
    pub wants: bool,
    /// None of it is outside what its scrolled part shows.
    pub seen: bool,
    pub menu: Option<Opens>,
    /// Who takes the keys that it leaves, from the inside out.
    pub keys: Vec<Takes>,
}

impl Spot {
    /// Whether it is the part of this name that was drawn on this way, also where its
    /// neighbours came or went since: the keys on the way tell the same button of two rows apart.
    pub fn is(&self, id: &str, path: &str) -> bool {
        let keys = |path: &str| path.split('/').filter(|s| !s.starts_with('#')).map(str::to_owned).collect::<Vec<_>>();
        self.id == id && (self.path == path || keys(&self.path) == keys(path))
    }
}

#[derive(Clone)]
pub enum What {
    Does(Act),
    Opens(Opens),
    Turns(bool, Rc<dyn Fn(bool)>),
    Picks {
        choices: Vec<(String, String)>,
        chosen: String,
        changes: Rc<dyn Fn(&str)>,
    },
    Types {
        text: String,
        enters: Option<Act>,
        changes: Rc<dyn Fn(String)>,
    },
    /// A QR code that has no room here and shows on the whole screen.
    Code(Vec<String>),
    Nothing,
}

/// A scrolled part with more in it than it shows.
pub struct Reach {
    pub path: String,
    pub view: usize,
    pub all: usize,
}

#[derive(Default)]
pub struct Block {
    pub w: usize,
    pub h: usize,
    pub pieces: Vec<Piece>,
    pub spots: Vec<Spot>,
    pub reaches: Vec<Reach>,
}

impl Block {
    fn is_empty(&self) -> bool {
        self.h == 0
    }

    /// Takes the other block in at this place.
    fn place(&mut self, other: Block, x: usize, y: usize) {
        let (dx, dy) = (x as i32, y as i32);
        self.w = self.w.max(x + other.w);
        self.h = self.h.max(y + other.h);
        self.pieces.extend(other.pieces.into_iter().map(|p| Piece { x: p.x + dx, y: p.y + dy, ..p }));
        self.spots.extend(other.spots.into_iter().map(|s| Spot { x: s.x + dx, y: s.y + dy, ..s }));
        self.reaches.extend(other.reaches);
    }

    fn write(&mut self, x: usize, y: usize, text: impl Into<String>, style: Style) {
        let text = text.into();
        self.w = self.w.max(x + wide(&text));
        self.h = self.h.max(y + 1);
        if !text.is_empty() {
            self.pieces.push(Piece { x: x as i32, y: y as i32, text, style });
        }
    }

    fn line(text: impl Into<String>, style: Style) -> Block {
        let mut block = Block::default();
        block.write(0, 0, text, style);
        block
    }
}

/// What the layout has to know besides the tree.
pub struct Layout {
    pub face: Face,
    /// Counts the steps of what turns while something is under way.
    pub tick: usize,
    /// Something turns: the next step is to be drawn.
    pub turns: Cell<bool>,
    /// The first line that each scrolled part shows.
    pub offsets: RefCell<HashMap<String, usize>>,
    /// Where the cursor stands in each field, in characters.
    pub cursors: HashMap<String, usize>,
    pub focus: Option<String>,
    /// The focus moved: what scrolls follows it.
    pub follows: bool,
    /// The word of the button that shows a QR code on the whole screen.
    pub shows_code: String,
    keys: RefCell<Vec<Takes>>,
    /// Only the own width is asked for.
    measures: Cell<bool>,
    /// A QR code is drawn where it stands.
    codes: Cell<bool>,
}

impl Layout {
    pub fn new(face: Face, shows_code: String) -> Layout {
        Layout {
            face,
            tick: 0,
            turns: Cell::default(),
            offsets: RefCell::default(),
            cursors: HashMap::new(),
            focus: None,
            follows: false,
            shows_code,
            keys: RefCell::default(),
            measures: Cell::default(),
            codes: Cell::default(),
        }
    }

    /// The whole page. One that is too tall even with its scrolled parts at
    /// their least scrolls as a whole.
    pub fn page(&self, node: &Node, width: usize, height: usize) -> Block {
        let path = name_of(node, "", 0);
        let block = self.lay(node, width, Some(height), &path);
        if block.h <= height { block } else { self.scrolled(node, width, height, &path, &format!("{path}/#all")) }
    }

    fn lay(&self, node: &Node, width: usize, height: Option<usize>, path: &str) -> Block {
        if let Some(takes) = &node.keys {
            self.keys.borrow_mut().push(takes.clone());
        }
        let before = node.limits.margin.before.max(0.0);
        // Less than two cells is the air around a row in a window.
        let indent = if before >= 16.0 { (before / POINTS) as usize } else { 0 };
        let width = width.saturating_sub(indent).max(1);
        let mut inside = match &node.kind {
            Kind::Label(label) => self.label(node, label, width),
            Kind::Panel(panel) => self.panel(node, panel, width, height, path),
            Kind::Push(push) => self.push(node, push, width, path),
            Kind::Switch { on, changes } => {
                self.spot(node, path, Block::line(ticked(*on), Style::new()), What::Turns(*on, changes.clone()))
            }
            Kind::Check { text, on, changes } => {
                let mark = self.marked(ticked(*on), &self.text(text, width.saturating_sub(4), Style::new()));
                self.spot(node, path, mark, What::Turns(*on, changes.clone()))
            }
            Kind::Field(field) => self.field(node, field, width, path),
            Kind::Pick { choices, chosen, changes } => {
                let text = choices.iter().find(|c| c.0 == *chosen).map(|c| c.1.as_str()).unwrap_or_default();
                let block =
                    Block::line(format!("< {} >", cut(text, width.saturating_sub(4), self.face.dots())), Style::new());
                let what = What::Picks { choices: choices.clone(), chosen: chosen.clone(), changes: changes.clone() };
                self.spot(node, path, block, what)
            }
            Kind::Scroll(kid) => match height {
                Some(height) => self.scrolled(kid, width, height, &format!("{path}/#in"), path),
                None => self.lay(kid, width, None, &format!("{path}/#in")),
            },
            Kind::Progress(part) => self.bar(*part, width),
            Kind::Ring => self.ring(node),
            Kind::Foreign(_) => Block::default(),
        };
        if node.keys.is_some() {
            self.keys.borrow_mut().pop();
        }
        let least = (node.limits.min_width / POINTS) as usize;
        if matches!(node.kind, Kind::Label(_)) && !inside.is_empty() {
            inside.w = inside.w.max(least.min(width));
        }
        if indent == 0 || inside.is_empty() {
            return inside;
        }
        let mut block = Block::default();
        block.place(inside, indent, 0);
        block
    }

    // MARK: Words

    fn text(&self, text: &str, width: usize, style: Style) -> Block {
        let mut block = Block::default();
        for (y, line) in words::lines(text, width).into_iter().enumerate() {
            block.write(0, y, line, style);
        }
        block
    }

    fn label(&self, node: &Node, label: &Label, width: usize) -> Block {
        if label.text.is_empty() {
            return Block::default();
        }
        let mut style = self.face.ink(label.color);
        if label.bold || node.heading {
            style = style.add_modifier(Modifier::BOLD);
        }
        // An address or an ID is of use only whole.
        let whole = label.lines == 0 || (label.mono && !label.bold);
        let mut block = if whole {
            self.text(&label.text, width, style)
        } else {
            Block::line(cut(&label.text, width, self.face.dots()), style)
        };
        if label.align == Align::End && !self.measures.get() {
            for piece in &mut block.pieces {
                piece.x = (width - wide(&piece.text).min(width)) as i32;
            }
            block.w = width;
        }
        block
    }

    /// A mark before a block.
    fn marked(&self, mark: &str, inside: &Block) -> Block {
        let mut block = Block::line(mark, Style::new());
        let at = wide(mark) + 1;
        for piece in &inside.pieces {
            block.write(at + piece.x as usize, piece.y as usize, piece.text.clone(), piece.style);
        }
        block
    }

    // MARK: Surfaces

    fn panel(&self, node: &Node, panel: &Panel, width: usize, height: Option<usize>, path: &str) -> Block {
        if !panel.face.code.is_empty() {
            return self.code(node, &panel.face.code, width, path);
        }
        if let Some(mark) = panel.face.marks.first() {
            return match self.sign(mark.data) {
                Some(sign) => Block::line(sign, self.face.ink(mark.color).add_modifier(Modifier::BOLD)),
                None if node.silent || node.name.is_empty() => Block::default(),
                None => self.text(&node.name, width, self.face.ink(mark.color)),
            };
        }
        let own = node.limits.width.filter(|_| !panel.dialog).map(|w| (w / POINTS) as usize);
        let width = own.unwrap_or(width).min(width).max(1);
        let block = match panel.plan {
            Plan::Row { gap } => self.row(panel, gap, width, height, path),
            Plan::Wrap { .. } | Plan::Tiles { .. } => self.flow(panel, width, path),
            Plan::Column { gap } => self.column(panel, gap, width, height, path),
            // A frame around one part: the height is the part's.
            Plan::Pile if panel.kids.len() == 1 => {
                self.lay(&panel.kids[0], width, height, &name_of(&panel.kids[0], path, 0))
            }
            // What stands over another in a window goes under it.
            Plan::Pile | Plan::Places { .. } => self.column(panel, 0.0, width, height, path),
        };
        if panel.takes_focus { self.spot(node, path, block, What::Nothing) } else { block }
    }

    /// What a drawing says that no word beside it does.
    fn sign(&self, data: &str) -> Option<&'static str> {
        if data == shapes::WARNING.line || data == shapes::STOP.line {
            Some("!")
        } else if data == shapes::CHECK.line {
            Some(self.face.sign("✓", "+"))
        } else {
            None
        }
    }

    fn column(&self, panel: &Panel, gap: f64, width: usize, height: Option<usize>, path: &str) -> Block {
        let gap = usize::from(gap > 8.0);
        let ways: Vec<String> = panel.kids.iter().enumerate().map(|(i, kid)| name_of(kid, path, i)).collect();
        let takes = |kid: &Node| height.is_some() && kid.grows && !is_space(kid) && !matches!(kid.kind, Kind::Label(_));
        let mut blocks: Vec<Option<Block>> = panel
            .kids
            .iter()
            .zip(&ways)
            .map(|(kid, way)| (!takes(kid) && !is_space(kid)).then(|| self.lay(kid, width, None, way)))
            .collect();
        let there = |b: &Option<Block>| b.as_ref().is_none_or(|b| !b.is_empty());
        let parts: Vec<&Node> = panel
            .kids
            .iter()
            .zip(&blocks)
            .filter(|(kid, b)| !is_space(kid) && there(b))
            .map(|(kid, _)| &**kid)
            .collect();
        // Buttons under one another stand close, as the lines of a menu.
        let between = |above: &Node, below: &Node| if is_button(above) && is_button(below) { 0 } else { gap };
        let gaps: usize = parts.windows(2).map(|two| between(two[0], two[1])).sum();
        let fixed = blocks.iter().flatten().map(|b| b.h).sum::<usize>() + gaps;
        let growers = panel.kids.iter().filter(|kid| takes(kid)).count();
        let share = height.map(|h| h.saturating_sub(fixed) / growers.max(1)).filter(|h| *h >= LEAST_ROWS);
        for ((kid, way), block) in panel.kids.iter().zip(&ways).zip(&mut blocks) {
            if takes(kid) {
                *block = Some(self.lay(kid, width, share, way));
            }
        }
        let used = blocks.iter().flatten().map(|b| b.h).sum::<usize>();
        let mut left = height.map_or(0, |h| h.saturating_sub(used + gaps));
        let (mut all, mut y, mut above) = (Block::default(), 0, None::<&Node>);
        for (kid, block) in panel.kids.iter().zip(blocks) {
            if is_space(kid) {
                y += std::mem::take(&mut left);
                continue;
            }
            let block = block.expect("every part was laid out");
            if block.is_empty() {
                continue;
            }
            y += above.map_or(0, |above| between(above, kid));
            above = Some(kid);
            let h = block.h;
            all.place(block, 0, y);
            y += h;
        }
        all
    }

    fn row(&self, panel: &Panel, gap: f64, width: usize, height: Option<usize>, path: &str) -> Block {
        let gap = ((gap / POINTS) as usize).max(1);
        struct Part<'a> {
            kid: &'a Node,
            way: String,
            own: usize,
            takes: bool,
        }
        let part = |(i, kid): (usize, &'_ Rc<Node>)| {
            let way = name_of(kid, path, i);
            let own = self.own_width(kid, &way);
            (own, kid.clone(), way)
        };
        let measured: Vec<(usize, Rc<Node>, String)> = panel.kids.iter().enumerate().map(part).collect();
        let parts: Vec<Part> = measured
            .iter()
            .filter(|(own, ..)| *own > 0)
            .map(|(own, kid, way)| Part { kid, way: way.clone(), own: *own, takes: kid.grows && !is_short(kid) })
            .collect();
        let least = |p: &Part| if matches!(p.kid.kind, Kind::Field(_)) { 6 } else { p.own.min(LEAST) };
        let gaps = gap * parts.len().saturating_sub(1);
        let fixed: usize = parts.iter().filter(|p| !p.takes).map(|p| p.own).sum();
        let needs = fixed + gaps + parts.iter().filter(|p| p.takes).map(least).sum::<usize>();
        let mut all = Block::default();
        if needs > width && parts.len() > 1 {
            let mut y = 0;
            for p in &parts {
                let block = self.lay(p.kid, width, None, &p.way);
                let h = block.h;
                all.place(block, 0, y);
                y += h;
            }
            return all;
        }
        let growers = parts.iter().filter(|p| p.takes).count();
        let mut rest = width.saturating_sub(fixed + gaps);
        let (mut x, mut left) = (0, growers);
        for p in &parts {
            let w = if !p.takes || self.measures.get() {
                p.own
            } else {
                let share = rest / left;
                (rest, left) = (rest - share, left - 1);
                share
            };
            all.place(self.lay(p.kid, w.min(width), height, &p.way), x, 0);
            x += w + gap;
        }
        all
    }

    /// As wide as the part is where nothing ends its lines; 0 for one that shows nothing.
    fn own_width(&self, node: &Node, path: &str) -> usize {
        if is_space(node) {
            return 0;
        }
        let before = self.measures.replace(true);
        let block = self.lay(node, ENDLESS, None, path);
        self.measures.set(before);
        match (&node.kind, node.limits.width) {
            _ if block.is_empty() => 0,
            (Kind::Panel(panel), Some(width)) if panel.face.code.is_empty() => (width / POINTS) as usize,
            _ => block.w,
        }
    }

    /// Parts that go on in the next line where the width ends.
    fn flow(&self, panel: &Panel, width: usize, path: &str) -> Block {
        let (mut all, mut x, mut y, mut tall) = (Block::default(), 0, 0, 0);
        for (i, kid) in panel.kids.iter().enumerate() {
            let way = name_of(kid, path, i);
            let own = self.own_width(kid, &way);
            if own == 0 {
                continue;
            }
            if x > 0 && x + own > width {
                (x, y, tall) = (0, y + tall, 0);
            }
            let block = self.lay(kid, own.min(width), None, &way);
            tall = tall.max(block.h);
            all.place(block, x, y);
            x += own + 2;
        }
        all
    }

    /// A part that shows a stretch of its inside, with the focus in it.
    fn scrolled(&self, kid: &Node, width: usize, height: usize, way: &str, path: &str) -> Block {
        let before = self.codes.replace(true);
        let whole = self.lay(kid, width, None, way);
        self.codes.set(before);
        if whole.h <= height {
            self.offsets.borrow_mut().remove(path);
            return whole;
        }
        self.codes.set(false);
        // The last two columns have the marks of what is above and below.
        let inside = self.lay(kid, width.saturating_sub(2), None, way);
        self.codes.set(before);
        if inside.h <= height {
            self.offsets.borrow_mut().remove(path);
            return inside;
        }
        let most = inside.h - height;
        let mut offsets = self.offsets.borrow_mut();
        let offset = offsets.entry(path.to_owned()).or_default();
        *offset = (*offset).min(most);
        let at = inside.spots.iter().position(|s| Some(&s.path) == self.focus.as_ref());
        if let Some(at) = at.filter(|_| self.follows) {
            let (top, bottom) =
                (inside.spots[at].y.max(0) as usize, (inside.spots[at].y + inside.spots[at].h) as usize);
            let (first, last) = (at == 0, at + 1 == inside.spots.len());
            if first && bottom <= height {
                // What stands over the first one is read with it.
                *offset = 0;
            } else if last && inside.h - top <= height {
                *offset = most;
            } else if top < *offset {
                *offset = top.saturating_sub(1);
            } else if bottom > *offset + height {
                *offset = (bottom + 1 - height).min(top).min(most);
            }
        }
        let offset = *offset;
        let (up, rows) = (offset as i32, 0..height as i32);
        let mut block = Block { w: width, h: height, ..Block::default() };
        block.reaches.push(Reach { path: path.to_owned(), view: height, all: inside.h });
        let pieces = inside.pieces.into_iter().map(|p| Piece { y: p.y - up, ..p });
        block.pieces.extend(pieces.filter(|p| rows.contains(&p.y)));
        block.spots.extend(inside.spots.into_iter().map(|s| {
            let y = s.y - up;
            Spot { y, seen: rows.contains(&y) && y + s.h <= height as i32, ..s }
        }));
        let (x, style) = (width - 1, Style::new().add_modifier(Modifier::BOLD));
        if offset > 0 {
            block.write(x, 0, self.face.sign("▲", "^"), style);
        }
        if offset < most {
            block.write(x, height - 1, self.face.sign("▼", "v"), style);
        }
        block
    }

    // MARK: What is pressed and typed in

    fn spot(&self, node: &Node, path: &str, mut block: Block, what: What) -> Block {
        if !node.enabled {
            for piece in &mut block.pieces {
                piece.style = piece.style.add_modifier(Modifier::DIM).remove_modifier(Modifier::BOLD);
                piece.style.fg = None;
            }
        }
        let wants = match &node.kind {
            Kind::Push(push) => push.focus,
            Kind::Field(field) => field.focus,
            _ => false,
        };
        let spot = Spot {
            path: path.to_owned(),
            id: node.id.clone(),
            name: node.name.clone(),
            x: 0,
            y: 0,
            w: block.w as i32,
            h: block.h as i32,
            cursor: 0,
            what,
            enabled: node.enabled,
            wants,
            seen: true,
            menu: node.menu.clone(),
            keys: self.keys.borrow().iter().rev().cloned().collect(),
        };
        block.spots.insert(0, spot);
        block
    }

    fn push(&self, node: &Node, push: &Push, width: usize, path: &str) -> Block {
        let what = match (&push.opens, &push.does) {
            (Some(opens), _) => What::Opens(opens.clone()),
            (_, Some(does)) => What::Does(does.clone()),
            _ => What::Nothing,
        };
        let words = said(&push.kid);
        let plain = matches!(push.look, Look::Plain | Look::PlainDanger | Look::Bare) && !words.is_empty();
        let block = if plain {
            // It stands out by its mark and not by a surface. One that cannot be pressed has none.
            let mark = match (push.look, push.on, node.enabled) {
                (_, _, false) => " ",
                (Look::Bare, Some(true), _) => "*",
                (Look::Plain | Look::PlainDanger, Some(true), _) => "-",
                (Look::Plain | Look::PlainDanger, Some(false), _) => "+",
                _ => ">",
            };
            let kid = self.lay(&push.kid, width.saturating_sub(2), None, &format!("{path}/#in"));
            self.marked(mark, &kid)
        } else {
            let p = paint();
            let mut style = self.face.ink(match push.look {
                Look::Accent => p.accent,
                Look::Danger | Look::PlainDanger => p.danger,
                _ => p.text,
            });
            if push.look == Look::Accent {
                style = style.add_modifier(Modifier::BOLD);
            }
            let mut text = if words.is_empty() { node.name.clone() } else { words };
            if push.opens.is_some() && !text.ends_with('…') {
                text.push_str(self.face.dots());
            }
            match push.on {
                Some(on) => self.marked(ticked(on), &self.text(&text, width.saturating_sub(4), style)),
                None => self.button(&text, width, style, node.enabled),
            }
        };
        self.spot(node, path, block, what)
    }

    /// `[ Word ]`, and `( Word )` for one that cannot be pressed now.
    fn button(&self, text: &str, width: usize, style: Style, enabled: bool) -> Block {
        let (before, after) = if enabled { ("[ ", " ]") } else { ("( ", " )") };
        let lines = words::lines(text, width.saturating_sub(4));
        let mut block = Block::default();
        for (y, line) in lines.iter().enumerate() {
            let before = if y == 0 { before } else { "  " };
            let after = if y + 1 == lines.len() { after } else { "" };
            block.write(0, y, format!("{before}{line}{after}"), style);
        }
        block
    }

    fn field(&self, node: &Node, field: &Field, width: usize, path: &str) -> Block {
        // A group of the recovery key has four characters.
        let own = if field.centred { 6 } else { FIELD };
        let inside = if self.measures.get() { own } else { width.min(own) }.saturating_sub(2).max(1);
        let text = clean(&field.text).replace('\n', " ");
        let shown: Vec<String> = if field.secret {
            text.chars().map(|_| "*".to_owned()).collect()
        } else {
            text.chars().map(String::from).collect()
        };
        let cursor = self.cursors.get(path).copied().unwrap_or(usize::MAX).min(shown.len());
        // The stretch around the cursor: it has a cell after the last character too.
        let mut from = 0;
        while wide(&shown[from..cursor].concat()) >= inside.max(2) {
            from += 1;
        }
        let (mut seen, mut to) = (String::new(), from);
        while to < shown.len() && wide(&seen) + wide(&shown[to]) <= inside {
            seen.push_str(&shown[to]);
            to += 1;
        }
        let at = wide(&shown[from..cursor].concat());
        let empty = text.is_empty();
        if empty {
            seen = cut(&field.hollow, inside, self.face.dots());
        }
        let style = if empty { Style::new().add_modifier(Modifier::DIM) } else { Style::new() };
        let pad = " ".repeat(inside - wide(&seen).min(inside));
        let mut block = Block::line("[", Style::new());
        block.write(1, 0, seen + &pad, style.add_modifier(Modifier::UNDERLINED));
        block.write(1 + inside, 0, "]", Style::new());
        let (enters, changes) = (field.enters.clone(), field.changes.clone());
        let mut block = self.spot(node, path, block, What::Types { text: field.text.clone(), enters, changes });
        block.spots[0].cursor = 1 + at as i32;
        block
    }

    // MARK: What only shows

    fn bar(&self, part: Option<f64>, width: usize) -> Block {
        let Some(part) = part else { return Block::line(self.face.dots(), Style::new()) };
        let percent = format!(" {:3.0}%", (part * 100.0).floor());
        let cells = width.saturating_sub(wide(&percent)).min(BAR);
        let done = ((part * cells as f64) as usize).min(cells);
        let (full, rest) = (self.face.sign("█", "#").repeat(done), self.face.sign("░", "-").repeat(cells - done));
        let mut block = Block::line(full, self.face.ink(paint().accent));
        block.write(done, 0, rest, Style::new());
        block.write(cells, 0, percent, Style::new());
        block
    }

    fn ring(&self, node: &Node) -> Block {
        self.turns.set(true);
        let sign = ["|", "/", "-", "\\"][self.tick % 4];
        let text = if node.silent { "" } else { &node.name };
        self.marked(sign, &Block::line(text, self.face.ink(paint().dim)))
    }

    /// A QR code where it has room, else what shows it on the whole screen.
    fn code(&self, node: &Node, rows: &[String], width: usize, path: &str) -> Block {
        if self.codes.get() && rows.len() + 2 * QUIET <= width {
            let mut block = Block::default();
            for (y, line) in code_lines(rows, QUIET).into_iter().enumerate() {
                for (x, (sign, style)) in line.into_iter().enumerate() {
                    block.write(x, y, sign, style);
                }
            }
            return block;
        }
        let block = self.button(&self.shows_code, width, Style::new(), true);
        self.spot(node, path, block, What::Code(rows.to_vec()))
    }
}

/// The lines of a QR code in half blocks, black on white whatever the
/// terminal's colours are: a camera reads no other.
pub fn code_lines(rows: &[String], quiet: usize) -> Vec<Vec<(&'static str, Style)>> {
    use ratatui_core::style::Color::{Black, White};
    let size = rows.len() + 2 * quiet;
    let dark = |x: usize, y: usize| {
        let row = y.checked_sub(quiet).and_then(|y| rows.get(y));
        x.checked_sub(quiet).and_then(|x| row?.as_bytes().get(x)) == Some(&b'1')
    };
    let ink = |dark: bool| if dark { Black } else { White };
    let cell = |x: usize, y: usize| ("▀", Style::new().fg(ink(dark(x, y))).bg(ink(dark(x, y + 1))));
    (0..size).step_by(2).map(|y| (0..size).map(|x| cell(x, y)).collect()).collect()
}

fn ticked(on: bool) -> &'static str {
    if on { "[x]" } else { "[ ]" }
}

fn is_button(node: &Node) -> bool {
    matches!(node.kind, Kind::Push(_))
}

/// A button stays as wide as its word, and a group of the recovery key as its characters.
fn is_short(node: &Node) -> bool {
    is_button(node) || matches!(&node.kind, Kind::Field(f) if f.centred)
}

/// A part that only takes room.
fn is_space(node: &Node) -> bool {
    node.grows
        && matches!(&node.kind, Kind::Panel(p) if p.kids.is_empty() && p.face.marks.is_empty() && p.face.code.is_empty())
}

/// The words in a button.
fn said(node: &Node) -> String {
    match &node.kind {
        Kind::Label(label) => label.text.clone(),
        Kind::Panel(panel) => {
            panel.kids.iter().map(|k| said(k)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
        }
        _ => String::new(),
    }
}

/// The way to a part: by its key, or behind a # by its place among its neighbours.
fn name_of(node: &Node, path: &str, at: usize) -> String {
    let own = if node.key.is_empty() { format!("#{at}") } else { node.key.clone() };
    format!("{path}/{own}")
}
