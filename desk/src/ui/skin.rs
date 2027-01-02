// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The theme's colours and lines as the window draws them.

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use crate::look::{Material, Palette, Theme};

use super::plan::Fill;

/// A colour, each part from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

impl Color {
    pub const NONE: Color = Color::new(0.0, 0.0, 0.0, 0.0);

    pub const fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Color {
        Color { red, green, blue, alpha }
    }
}

impl fmt::Display for Color {
    /// As a style sheet has it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let part = |c: f32| (c * 255.0).round();
        write!(f, "rgba({},{},{},{})", part(self.red), part(self.green), part(self.blue), self.alpha)
    }
}

pub struct Skin {
    pub theme: &'static Theme,
    pub palette: Palette,
    pub background: Color,
    pub text: Color,
    pub dim: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub line: Color,
    pub grid: Color,
    /// Under what is chosen.
    pub soft: Color,
    pub soft_more: Color,
    pub soft_danger: Color,
    pub hover: Color,
    pub press: Color,
    /// A card or a tile.
    pub surface: Fill,
    /// A surface that nothing shows through, as a sheet.
    pub plate: Color,
    /// Over the window while a sheet is open.
    pub smoke: Color,
}

thread_local! {
    static NOW: RefCell<Rc<Skin>> = RefCell::new(Rc::new(Skin::new(Theme::named(""), false)));
}

/// The skin that the window is drawn in now.
pub fn paint() -> Rc<Skin> {
    NOW.with_borrow(Rc::clone)
}

pub fn color(rgb: u32) -> Color {
    shade(rgb, 1.0)
}

pub fn shade(rgb: u32, alpha: f32) -> Color {
    let part = |shift: u32| ((rgb >> shift) & 0xFF) as f32 / 255.0;
    Color::new(part(16), part(8), part(0), alpha)
}

fn mix(a: u32, b: u32, part: f32) -> Color {
    let (a, b) = (color(a), color(b));
    let between = |a: f32, b: f32| a + (b - a) * part;
    Color::new(between(a.red, b.red), between(a.green, b.green), between(a.blue, b.blue), 1.0)
}

impl Skin {
    pub fn new(theme: &'static Theme, dark: bool) -> Skin {
        let p = if dark { theme.dark } else { theme.light };
        let soft = if dark { 0.16 } else { 0.10 };
        Skin {
            theme,
            palette: p,
            background: color(p.background),
            text: color(p.text),
            dim: color(p.text_dim),
            accent: color(p.accent),
            on_accent: color(p.on_accent),
            danger: color(p.danger),
            line: color(p.line),
            grid: color(p.grid),
            soft: shade(p.accent, soft),
            soft_more: shade(p.accent, if dark { 0.26 } else { 0.18 }),
            soft_danger: shade(p.danger, soft),
            hover: shade(p.text, 0.07),
            press: shade(p.text, 0.13),
            surface: match theme.style.material {
                Material::Metal => {
                    Fill::Falls(mix(p.surface, 0xFF_FFFF, if dark { 0.06 } else { 0.5 }), color(p.surface))
                }
                Material::Glass | Material::Liquid if dark => Fill::Flat(shade(p.surface, 0.78)),
                Material::Glass | Material::Liquid => Fill::Flat(shade(0xFF_FFFF, 0.86)),
                Material::Flat => Fill::Flat(color(p.surface)),
            },
            plate: color(p.surface),
            smoke: shade(0, if dark { 0.55 } else { 0.35 }),
        }
    }

    /// Draws in this skin from now on.
    pub fn wear(self) -> Rc<Skin> {
        let skin = Rc::new(self);
        NOW.set(skin.clone());
        skin
    }

    /// Small labels are in capitals in some themes.
    pub fn title(&self, text: &str) -> String {
        if self.theme.style.upper_labels { text.to_uppercase() } else { text.to_owned() }
    }

    /// A theme's example in Settings: its ground and its accent.
    pub fn swatch(theme: &Theme, dark: bool) -> Fill {
        let p = if dark { theme.dark } else { theme.light };
        Fill::Split(color(p.background), color(p.accent))
    }
}
