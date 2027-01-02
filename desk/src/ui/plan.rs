// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! Where the parts stand, and what a surface looks like.

use super::skin::Color;

/// The room around something: before and after it as the person reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edges {
    pub before: f64,
    pub top: f64,
    pub after: f64,
    pub bottom: f64,
}

impl Edges {
    pub const fn across(self) -> f64 {
        self.before + self.after
    }

    pub const fn down(self) -> f64 {
        self.top + self.bottom
    }
}

/// The same on both sides, across and down.
pub const fn edges(across: f64, down: f64) -> Edges {
    Edges { before: across, top: down, after: across, bottom: down }
}

/// Each side on its own.
pub const fn sides(before: f64, top: f64, after: f64, bottom: f64) -> Edges {
    Edges { before, top, after, bottom }
}

/// Where the parts stand.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Plan {
    /// One over another.
    #[default]
    Pile,
    Column {
        gap: f64,
    },
    Row {
        gap: f64,
    },
    Wrap {
        gap: f64,
    },
    Tiles {
        least: f64,
        most: f64,
        tall: f64,
        gap: f64,
    },
    Places {
        at: Vec<(f64, f64)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Fill {
    #[default]
    None,
    Flat(Color),
    /// From the top down.
    Falls(Color, Color),
    /// Two halves, from corner to corner.
    Split(Color, Color),
    /// What the window stands on: the theme's ground with its grid or its light.
    Window,
}

/// A stroke or a filled part of a drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub data: &'static str,
    pub color: Color,
    /// The width of the line; 0 for a filled part.
    pub width: f64,
}

/// How a surface looks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Face {
    pub ground: Fill,
    pub line: Option<Color>,
    pub stroke: f64,
    pub dashed: bool,
    pub radius: f64,
    pub clips: bool,
    /// A drawing on a grid of 24 in the middle of one of `grid`.
    pub marks: Vec<Mark>,
    pub grid: f64,
    /// The drawing turns round where the person reads from the right.
    pub turns: bool,
    /// The modules of a QR code.
    pub code: Vec<String>,
    /// Circles around the middle, by their radius as a part of the smaller side.
    pub rings: Vec<f64>,
}

impl Face {
    /// The room that the outline takes.
    pub fn edge(&self) -> f64 {
        if self.line.is_some() && !self.dashed { self.stroke } else { 0.0 }
    }
}
