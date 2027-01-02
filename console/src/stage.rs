// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The screen in the terminal: where the focus is, what the keys do, the
//! menu over the page, and the cells that come of it all. It knows no
//! terminal: the tests give it keys and read its cells.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use cbb_desk::t;
use cbb_desk::ui::menu::Line;
use cbb_desk::ui::{Chord, Key, Node, touch};
use cbb_desk::views::{Ui, plain};
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::{Modifier, Style};
use ratatui_crossterm::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::face::Face;
use crate::layout::{Block, Layout, QUIET, Spot, What, code_lines};
use crate::menu::Menu;
use crate::words::{self, clean, wide};

/// From this width on the card of the chosen device stands beside the list.
const WIDE: usize = 110;
/// Lines of text are no longer than this; a sheet's are shorter.
const MOST: usize = 120;
const SHEET: usize = 78;

/// Where the person was on a page.
#[derive(Default)]
struct Place {
    path: String,
    id: String,
    /// Its place among the others, for when it is gone.
    at: usize,
    /// What asked for the focus already.
    asked: HashSet<String>,
    /// The person went there, and the page did not become another one since.
    moved: bool,
    /// All that could be gone to in the last drawing.
    all: HashSet<String>,
}

/// Where the part is that had the focus. The way to it has the numbers of its
/// neighbours in it, so a part of another name that stands there now is not it.
fn found(spots: &[Spot], place: &Place) -> Option<usize> {
    let own = |path: &str| path.rsplit('/').next().unwrap_or_default().to_owned();
    let by_way = spots.iter().position(|s| s.path == place.path);
    if place.id.is_empty() || by_way.is_some_and(|at| spots[at].id == place.id) {
        return by_way;
    }
    let named: Vec<usize> = (0..spots.len()).filter(|i| spots[*i].id == place.id).collect();
    match named[..] {
        [] => by_way,
        [one] => Some(one),
        // Tiles have one name together, and each a key of its own.
        _ => named.into_iter().find(|i| own(&spots[*i].path) == own(&place.path)),
    }
}

pub struct Stage {
    pub ui: Rc<Ui>,
    layout: Layout,
    places: HashMap<String, Place>,
    page: String,
    menu: Option<Menu>,
    /// The QR code that covers the screen.
    code: Option<Vec<String>>,
    shown: Block,
}

/// What a key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Came {
    Nothing,
    /// The screen is to be drawn again.
    Something,
    Quits,
}

impl Stage {
    pub fn new(ui: Rc<Ui>, face: Face) -> Stage {
        Stage {
            ui,
            layout: Layout::new(face, t!("Show QR Code")),
            places: HashMap::new(),
            page: String::new(),
            menu: None,
            code: None,
            shown: Block::default(),
        }
    }

    /// Something turns, so the screen changes with the time.
    pub fn turns(&self) -> bool {
        self.layout.turns.get()
    }

    pub fn tick(&mut self) {
        self.layout.tick += 1;
    }

    // MARK: Drawing

    /// Draws the screen and says where the cursor stands.
    pub fn draw(&mut self, cells: &mut Buffer) -> Option<Position> {
        self.ui.forget();
        cells.reset();
        let area = cells.area;
        let (columns, rows) = (usize::from(area.width), usize::from(area.height));
        if let Some(code) = &self.code {
            draw_code(code, cells);
            return None;
        }
        self.layout.turns.set(false);
        // The last row has the keys.
        let (width, height) = (columns.saturating_sub(2).max(1), rows.saturating_sub(2).max(1));
        let node = plain::view(&self.ui, width >= WIDE);
        let sheet = !self.ui.app.sheets().is_empty();
        let width = width.min(if sheet { SHEET } else { MOST });
        self.enter(&node, width, height);
        let page = self.layout.page(&node, width, height);
        self.layout.follows = false;
        for piece in page.pieces.iter().filter(|p| p.y >= 0 && (p.y as usize) < height) {
            write(cells, 1 + piece.x, piece.y, &piece.text, piece.style);
        }
        self.shown = page;
        let focused = self.focused().filter(|s| s.seen || s.y >= 0);
        let mut cursor = None;
        if let Some(spot) = focused {
            let area = Rect::new(1 + spot.x as u16, spot.y as u16, spot.w as u16, spot.h as u16).intersection(area);
            if let What::Types { .. } = spot.what {
                cells.set_style(area, Style::new().add_modifier(Modifier::BOLD));
            } else {
                // The words alone, not the room between them.
                cells.set_style(area, Style::new().add_modifier(Modifier::REVERSED));
            }
            cursor = Some(Position::new(area.x + spot.cursor as u16, area.y)).filter(|p| area.contains(*p));
        }
        if let Some(menu) = &mut self.menu {
            let at = self.shown.spots.iter().find(|s| s.path == menu.of).map_or((1, 0), |s| (1 + s.x, s.y + s.h));
            cursor = menu.draw(cells, at, self.layout.face);
        }
        self.keys_line(cells, rows);
        cursor
    }

    /// Finds the focus on this page: what asks for it, where it was, or what
    /// stands in the place of what is gone.
    fn enter(&mut self, node: &Node, width: usize, height: usize) {
        let page = match self.ui.app.sheets().last() {
            Some(sheet) => format!("sheet{}", sheet.number),
            None => node.key.clone(),
        };
        if page != self.page {
            self.layout.follows = true;
            self.menu = None;
            let open: HashSet<String> = self.ui.app.sheets().iter().map(|s| format!("sheet{}", s.number)).collect();
            self.places.retain(|page, _| !page.starts_with("sheet") || open.contains(page));
            self.page.clone_from(&page);
        }
        let block = self.layout.page(node, width, height);
        let place = self.places.entry(page).or_default();
        let wants = block.spots.iter().find(|s| s.wants && s.enabled && !place.asked.contains(&s.path));
        // A part of a page that goes and comes again asks again.
        place.asked = block.spots.iter().filter(|s| s.wants).map(|s| s.path.clone()).collect();
        if let Some(spot) = wants {
            (place.path, place.id) = (spot.path.clone(), spot.id.clone());
            place.moved = false;
            self.layout.follows = true;
        }
        let there = found(&block.spots, place);
        if let Some(spot) = there.map(|at| &block.spots[at]).filter(|s| s.path != place.path) {
            // What is above it came or went, and its way with that.
            if let Some(cursor) = self.layout.cursors.remove(&place.path) {
                self.layout.cursors.insert(spot.path.clone(), cursor);
            }
            if let Some(menu) = self.menu.as_mut().filter(|m| m.of == place.path) {
                menu.of.clone_from(&spot.path);
            }
            place.path.clone_from(&spot.path);
        }
        // The next step of a sheet is a page of its own, whatever button stays
        // from the last one.
        let stays = block.spots.iter().filter(|s| place.all.contains(&s.path)).count();
        place.moved &= there.is_some();
        place.all = block.spots.iter().map(|s| s.path.clone()).collect();
        // There the focus begins with what the page is about: not its head, and
        // nothing that an Enter too many would switch. It may still wait, and then
        // the Enter does not fall on the way out.
        let begins = |s: &Spot| s.y > 0 && !matches!(s.what, What::Turns(..));
        let anew = stays * 2 < block.spots.len() || there.is_some_and(|at| block.spots[at].y == 0);
        let first = if anew && wants.is_none() && !place.moved { block.spots.iter().position(begins) } else { None };
        let there = there.filter(|_| first.is_none());
        match there {
            Some(at) => place.at = at,
            None => {
                let can: Vec<usize> = (0..block.spots.len()).filter(|i| block.spots[*i].enabled).collect();
                let next = first.or_else(|| can.iter().copied().find(|i| *i >= place.at)).or(can.last().copied());
                if let Some(at) = next {
                    place.path.clone_from(&block.spots[at].path);
                    place.at = at;
                    self.layout.follows = true;
                }
            }
        }
        place.id = block.spots.iter().find(|s| s.path == place.path).map(|s| s.id.clone()).unwrap_or_default();
        self.layout.focus = Some(place.path.clone());
        if self.menu.as_ref().is_some_and(|m| !block.spots.iter().any(|s| s.path == m.of && s.enabled)) {
            self.menu = None;
        }
        self.layout.cursors.retain(|path, _| block.spots.iter().any(|s| s.path == *path));
    }

    /// What the keys do here, in the last row.
    fn keys_line(&self, cells: &mut Buffer, rows: usize) {
        let face = self.layout.face;
        let mut keys = vec![face.sign("↑↓", "Tab").to_owned(), "Enter".to_owned()];
        let menu = self.focused().is_some_and(|s| s.menu.is_some());
        if menu && self.menu.is_none() {
            keys.push(format!("{} {}", t!("Space"), t!("Menu")));
        }
        if !self.shown.reaches.is_empty() {
            keys.push("PgUp PgDn".to_owned());
        }
        if self.menu.is_some() || self.ui.card.get() || !self.ui.app.sheets().is_empty() {
            keys.push(format!("Esc {}", t!("Back")));
        }
        keys.push(format!("Ctrl+C {}", t!("Quit")));
        write(cells, 1, rows as i32 - 1, &keys.join("  "), Style::new().add_modifier(Modifier::DIM));
    }

    // MARK: Keys

    pub fn focused(&self) -> Option<&Spot> {
        let path = self.layout.focus.as_ref()?;
        self.shown.spots.iter().find(|s| s.path == *path)
    }

    pub fn key(&mut self, key: KeyEvent) -> Came {
        let held = key.modifiers;
        let ctrl = held.contains(KeyModifiers::CONTROL);
        if ctrl && matches!(key.code, KeyCode::Char('c' | 'q')) {
            return Came::Quits;
        }
        if self.code.take().is_some() {
            return Came::Something;
        }
        if let Some(menu) = &mut self.menu {
            return match menu.key(key.code) {
                crate::menu::Did::Stays => Came::Something,
                crate::menu::Did::Closes => {
                    self.menu = None;
                    Came::Something
                }
                crate::menu::Did::Does(act) => {
                    self.menu = None;
                    act();
                    touched()
                }
            };
        }
        let types = matches!(self.focused(), Some(Spot { what: What::Types { .. }, enabled: true, .. }));
        if types && !ctrl && !held.contains(KeyModifiers::ALT) {
            let came = self.edit(key.code);
            if came != Came::Nothing {
                return came;
            }
        }
        match key.code {
            KeyCode::Tab | KeyCode::Down => self.step(1),
            KeyCode::BackTab | KeyCode::Up => self.step(-1),
            KeyCode::Right if !types => self.step(1),
            KeyCode::Left if !types => self.step(-1),
            KeyCode::Home => self.to(0),
            KeyCode::End => self.to(usize::MAX),
            KeyCode::PageDown => self.scrolls(true),
            KeyCode::PageUp => self.scrolls(false),
            KeyCode::Char(' ') => self.press(true),
            KeyCode::Enter => self.press(false),
            KeyCode::Char('q') if !ctrl && !types && self.ui.app.sheets().is_empty() => Came::Quits,
            _ => self.hands(key),
        }
    }

    /// Text that the terminal pasted.
    pub fn paste(&mut self, text: &str) -> Came {
        if self.menu.is_some() || self.code.is_some() {
            return Came::Nothing;
        }
        // A key of several lines or a link that a mail broke is one line here.
        let text = clean(text.trim()).replace('\n', " ");
        self.insert(&text)
    }

    /// Hands a key on, from the focused part outwards and to the page.
    fn hands(&mut self, key: KeyEvent) -> Came {
        let chord = Chord {
            key: key_of(key.code),
            ctrl: key.modifiers.contains(KeyModifiers::CONTROL),
            alt: key.modifiers.contains(KeyModifiers::ALT),
        };
        let keys = self.focused().or(self.shown.spots.first()).map(|s| s.keys.clone()).unwrap_or_default();
        if keys.iter().any(|takes| takes(chord)) || plain::pressed(&self.ui, chord) { touched() } else { Came::Nothing }
    }

    fn step(&mut self, by: isize) -> Came {
        let can: Vec<usize> = (0..self.shown.spots.len()).filter(|i| self.shown.spots[*i].enabled).collect();
        if can.is_empty() {
            return self.scrolls(by > 0);
        }
        let at = self.shown.spots.iter().position(|s| Some(&s.path) == self.layout.focus.as_ref());
        let now = at.and_then(|at| can.iter().position(|i| *i == at));
        let next = match (now, by > 0) {
            (Some(now), _) => (now as isize + by).rem_euclid(can.len() as isize) as usize,
            // The one in focus cannot be pressed now.
            (None, true) => can.iter().position(|i| at.is_none_or(|at| *i > at)).unwrap_or(0),
            (None, false) => can.iter().rposition(|i| at.is_none_or(|at| *i < at)).unwrap_or(can.len() - 1),
        };
        self.focus(can[next])
    }

    fn to(&mut self, end: usize) -> Came {
        let spots = &self.shown.spots;
        let mut can = (0..spots.len()).filter(|i| spots[*i].enabled);
        let at = if end == 0 { can.next() } else { can.next_back() };
        at.map_or(Came::Nothing, |at| self.focus(at))
    }

    fn focus(&mut self, at: usize) -> Came {
        let (path, id) = (self.shown.spots[at].path.clone(), self.shown.spots[at].id.clone());
        // A field is entered at its end.
        self.layout.cursors.remove(&path);
        let place = self.places.entry(self.page.clone()).or_default();
        (place.path, place.id) = (path, id);
        place.at = at;
        place.moved = true;
        self.layout.follows = true;
        Came::Something
    }

    /// Scrolls the part that the focus is in, else the one with the most in it.
    fn scrolls(&mut self, down: bool) -> Came {
        let focus = self.layout.focus.clone().unwrap_or_default();
        let inside = |path: &str| focus.strip_prefix(path).is_some_and(|rest| rest.starts_with('/'));
        let reaches = &self.shown.reaches;
        let reach = reaches.iter().find(|r| inside(&r.path)).or_else(|| reaches.iter().max_by_key(|r| r.all));
        let Some(reach) = reach else { return Came::Nothing };
        let step = reach.view.saturating_sub(1).max(1);
        let mut offsets = self.layout.offsets.borrow_mut();
        let offset = offsets.entry(reach.path.clone()).or_default();
        *offset = if down { (*offset + step).min(reach.all - reach.view) } else { offset.saturating_sub(step) };
        Came::Something
    }

    fn press(&mut self, menus: bool) -> Came {
        let Some(spot) = self.focused() else { return self.hands(KeyEvent::from(KeyCode::Enter)) };
        let of = spot.path.clone();
        if menus && let Some(opens) = spot.menu.clone().filter(|_| spot.enabled) {
            return self.open(of, opens());
        }
        if !spot.enabled {
            return Came::Nothing;
        }
        match spot.what.clone() {
            What::Does(act) => act(),
            What::Opens(opens) => return self.open(of, opens()),
            What::Turns(on, changes) => changes(!on),
            What::Picks { choices, chosen, changes } => {
                let line = |(value, text): (String, String)| {
                    let (changes, on) = (changes.clone(), value == chosen);
                    cbb_desk::ui::menu::line(text, move || changes(&value)).on(on)
                };
                return self.open(of, choices.into_iter().map(line).collect());
            }
            What::Code(rows) => {
                self.code = Some(rows);
                return Came::Something;
            }
            What::Types { .. } | What::Nothing => return self.hands(KeyEvent::from(KeyCode::Enter)),
        }
        touched()
    }

    fn open(&mut self, of: String, lines: Vec<Line>) -> Came {
        self.menu = Menu::new(of, lines);
        Came::Something
    }

    // MARK: Typing

    fn edit(&mut self, key: KeyCode) -> Came {
        let Some(Spot { path, what: What::Types { text, enters, .. }, .. }) = self.focused() else {
            return Came::Nothing;
        };
        let count = text.chars().count();
        let at = self.layout.cursors.get(path).copied().unwrap_or(count).min(count);
        let (path, text, enters) = (path.clone(), text.clone(), enters.clone());
        let mut moves = |to: usize| {
            self.layout.cursors.insert(path.clone(), to);
            Came::Something
        };
        match key {
            KeyCode::Left if at > 0 => moves(at - 1),
            KeyCode::Right if at < count => moves(at + 1),
            KeyCode::Home if at > 0 => moves(0),
            KeyCode::End if at < count => moves(count),
            KeyCode::Char(c) => self.insert(c.encode_utf8(&mut [0; 4])),
            KeyCode::Backspace if at > 0 => self.becomes(without(&text, at - 1), at - 1),
            KeyCode::Delete if at < count => self.becomes(without(&text, at), at),
            KeyCode::Backspace | KeyCode::Delete => Came::Something,
            KeyCode::Enter => {
                let Some(enters) = enters else { return Came::Nothing };
                enters();
                touched()
            }
            _ => Came::Nothing,
        }
    }

    fn insert(&mut self, new: &str) -> Came {
        let Some(Spot { path, what: What::Types { text, .. }, enabled: true, .. }) = self.focused() else {
            return Came::Nothing;
        };
        let count = text.chars().count();
        let at = self.layout.cursors.get(path).copied().unwrap_or(count).min(count);
        let all = text.chars().take(at).chain(new.chars()).chain(text.chars().skip(at)).collect();
        self.becomes(all, at + new.chars().count())
    }

    fn becomes(&mut self, text: String, cursor: usize) -> Came {
        let Some(Spot { path, what: What::Types { changes, .. }, .. }) = self.focused() else { return Came::Nothing };
        let (path, changes, count) = (path.clone(), changes.clone(), text.chars().count());
        if cursor >= count {
            // It stays at the end, also where the app writes the text anew.
            self.layout.cursors.remove(&path);
        } else {
            self.layout.cursors.insert(path, cursor);
        }
        changes(text);
        touched()
    }

    // MARK: For the tests

    /// What is on the page and can be gone to, also where it is scrolled out of sight.
    pub fn spots(&self) -> &[Spot] {
        &self.shown.spots
    }

    /// The focus goes to this part.
    pub fn go(&mut self, path: &str) {
        if let Some(at) = self.shown.spots.iter().position(|s| s.path == path) {
            self.focus(at);
        }
    }

    /// The lines of the open menu.
    pub fn menu(&self) -> Option<&Menu> {
        self.menu.as_ref()
    }
}

/// What was pressed changed something of the page itself, which no one tells.
fn touched() -> Came {
    touch();
    Came::Something
}

fn without(text: &str, at: usize) -> String {
    text.chars().enumerate().filter(|(i, _)| *i != at).map(|(_, c)| c).collect()
}

fn key_of(code: KeyCode) -> Key {
    match code {
        KeyCode::Char(c) => Key::Char(c.to_lowercase().next().unwrap_or(c)),
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Escape,
        KeyCode::Delete => Key::Delete,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        _ => Key::Other,
    }
}

/// Writes a line where the cells have room for it.
pub fn write(cells: &mut Buffer, x: i32, y: i32, text: &str, style: Style) {
    let area = cells.area;
    if x >= 0 && y >= 0 && x < i32::from(area.width) && y < i32::from(area.height) {
        cells.set_stringn(x as u16, y as u16, text, usize::from(area.width) - x as usize, style);
    }
}

/// The code alone in the middle of the screen, or how large the terminal has to be for it.
fn draw_code(rows: &[String], cells: &mut Buffer) {
    let (columns, lines) = (usize::from(cells.area.width), usize::from(cells.area.height));
    let fits = |quiet: usize| rows.len() + 2 * quiet <= columns && (rows.len() + 2 * quiet).div_ceil(2) <= lines;
    let Some(quiet) = (1..=QUIET).rev().find(|q| fits(*q)) else {
        let size = rows.len() + 2;
        let text = t!(
            "Make this window larger to see the QR code: at least %lld columns and %lld lines.",
            size,
            size.div_ceil(2)
        );
        for (y, line) in words::lines(&text, columns.saturating_sub(2)).into_iter().enumerate() {
            write(cells, 1, y as i32, &line, Style::new());
        }
        return;
    };
    let code = code_lines(rows, quiet);
    let (left, top) = ((columns - rows.len() - 2 * quiet) / 2, (lines - code.len()) / 2);
    for (y, line) in code.into_iter().enumerate() {
        for (x, (sign, style)) in line.into_iter().enumerate() {
            write(cells, (left + x) as i32, (top + y) as i32, sign, style);
        }
    }
}

/// As many cells as the widest of the lines takes.
pub fn widest<'a>(lines: impl IntoIterator<Item = &'a String>) -> usize {
    lines.into_iter().map(|l| wide(l)).max().unwrap_or_default()
}
