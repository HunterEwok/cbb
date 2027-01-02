// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! A menu over the page, in a frame by what opened it.

use cbb_desk::ui::Act;
use cbb_desk::ui::menu::Line;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::{Position, Rect};
use ratatui_core::style::{Modifier, Style};
use ratatui_crossterm::crossterm::event::KeyCode;

use crate::face::Face;
use crate::stage::{widest, write};
use crate::words;

/// Words that only explain are no wider than this.
const SAYS: usize = 56;

pub struct Menu {
    /// The way to the part that opened it.
    pub of: String,
    /// The lines of each level, and which of them is chosen.
    levels: Vec<(Vec<Line>, usize)>,
    /// The first row of the menu that shows.
    first: usize,
}

pub enum Did {
    Stays,
    Closes,
    Does(Act),
}

/// A row of the menu: the line that it is of, and its text.
struct Row {
    line: usize,
    text: String,
}

impl Menu {
    /// None where there is nothing to choose.
    pub fn new(of: String, lines: Vec<Line>) -> Option<Menu> {
        let at = next(&lines, None, true)?;
        Some(Menu { of, levels: vec![(lines, at)], first: 0 })
    }

    pub fn lines(&self) -> &[Line] {
        &self.now().0
    }

    fn now(&self) -> &(Vec<Line>, usize) {
        self.levels.last().expect("a menu has a level")
    }

    pub fn key(&mut self, key: KeyCode) -> Did {
        let (lines, at) = self.levels.last_mut().expect("a menu has a level");
        let goes = match key {
            KeyCode::Down | KeyCode::Tab => next(lines, Some(*at), true),
            KeyCode::Up | KeyCode::BackTab => next(lines, Some(*at), false),
            KeyCode::Home => next(lines, None, true),
            KeyCode::End => next(lines, None, false),
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Right => {
                let line = lines[*at].clone();
                if !line.lines.is_empty() {
                    if let Some(at) = next(&line.lines, None, true) {
                        self.levels.push((line.lines, at));
                        self.first = 0;
                    }
                    return Did::Stays;
                }
                return match line.does {
                    Some(does) if key != KeyCode::Right => Did::Does(does),
                    _ => Did::Stays,
                };
            }
            KeyCode::Esc | KeyCode::Left | KeyCode::Backspace => {
                self.levels.pop();
                self.first = 0;
                return if self.levels.is_empty() { Did::Closes } else { Did::Stays };
            }
            _ => None,
        };
        if let Some(goes) = goes {
            *at = goes;
        }
        Did::Stays
    }

    fn rows(&self, width: usize, face: Face) -> Vec<Row> {
        let lines = &self.now().0;
        let marks = lines.iter().any(|l| l.on.is_some());
        let mut rows: Vec<Row> = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            if line.text.is_empty() {
                // It parts what is over it from what is under it.
                if rows.last().is_some_and(|r| !r.text.is_empty()) && lines[i..].iter().any(|l| !l.text.is_empty()) {
                    rows.push(Row { line: i, text: String::new() });
                }
            } else if can(line) {
                let mark = match line.on {
                    Some(true) => "* ",
                    _ if marks => "  ",
                    _ => "",
                };
                let more = if line.lines.is_empty() { "" } else { " >" };
                let room = width.saturating_sub(mark.len() + more.len());
                let text = format!("{mark}{}{more}", words::cut(&line.text, room, face.dots()));
                rows.push(Row { line: i, text });
            } else {
                let says = words::lines(&line.text, width.min(SAYS));
                rows.extend(says.into_iter().map(|text| Row { line: i, text }));
            }
        }
        rows
    }

    pub fn draw(&mut self, cells: &mut Buffer, at: (i32, i32), face: Face) -> Option<Position> {
        let area = cells.area;
        let (columns, lines) = (usize::from(area.width), usize::from(area.height));
        if columns < 8 || lines < 4 {
            return None;
        }
        let rows = self.rows(columns - 4, face);
        let width = widest(rows.iter().map(|r| &r.text)) + 4;
        // The row of the keys stays in sight.
        let height = (rows.len() + 2).min(lines - 1);
        let chosen = self.now().1;
        let row = rows.iter().position(|r| r.line == chosen).unwrap_or_default();
        let view = height - 2;
        self.first = self.first.clamp((row + 1).saturating_sub(view), row).min(rows.len() - view);
        if row == rows.iter().position(|r| can(&self.now().0[r.line])).unwrap_or_default() && row < view {
            // What stands over the first line is read with it.
            self.first = 0;
        }
        let x = (at.0.max(0) as usize).min(columns - width);
        let y = (at.1.max(0) as usize).min(lines - 1 - height);
        let plain = Style::new();
        let [across, down, corners @ ..] =
            if face.unicode { ["─", "│", "┌", "┐", "└", "┘"] } else { ["-", "|", "+", "+", "+", "+"] };
        let edge = |from: &str, to: &str| format!("{from}{}{to}", across.repeat(width - 2));
        write(cells, x as i32, y as i32, &edge(corners[0], corners[1]), plain);
        write(cells, x as i32, (y + height - 1) as i32, &edge(corners[2], corners[3]), plain);
        for (i, row) in rows.iter().skip(self.first).take(view).enumerate() {
            let pad = " ".repeat(width - 4 - words::wide(&row.text));
            write(cells, x as i32, (y + 1 + i) as i32, &format!("{down} {}{pad} {down}", row.text), plain);
            let line = &self.now().0[row.line];
            let style = match (row.line == chosen, can(line)) {
                (true, _) => plain.add_modifier(Modifier::REVERSED),
                (_, false) => plain.add_modifier(Modifier::DIM),
                _ => plain,
            };
            cells.set_style(Rect::new(x as u16 + 1, (y + 1 + i) as u16, width as u16 - 2, 1), style);
        }
        Some(Position::new(x as u16 + 2, (y + 1 + row - self.first) as u16))
    }
}

fn can(line: &Line) -> bool {
    !line.text.is_empty() && (line.does.is_some() || !line.lines.is_empty())
}

/// The next line that can be chosen, and round at the end.
fn next(lines: &[Line], from: Option<usize>, down: bool) -> Option<usize> {
    let all: Vec<usize> = (0..lines.len()).filter(|i| can(&lines[*i])).collect();
    let (first, last) = (*all.first()?, *all.last()?);
    Some(match (from, down) {
        (None, true) => first,
        (None, false) => last,
        (Some(from), true) => all.iter().copied().find(|i| *i > from).unwrap_or(first),
        (Some(from), false) => all.iter().copied().rev().find(|i| *i < from).unwrap_or(last),
    })
}
