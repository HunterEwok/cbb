// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The theme's colours and lines as the window draws them.

use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;

use cbb_desk::look::{Material, Palette, Theme};
use gtk::gdk::RGBA;

use super::panel::Fill;

pub struct Skin {
    pub theme: &'static Theme,
    pub palette: Palette,
    pub background: RGBA,
    pub text: RGBA,
    pub dim: RGBA,
    pub accent: RGBA,
    pub on_accent: RGBA,
    pub danger: RGBA,
    pub line: RGBA,
    pub grid: RGBA,
    /// Under what is chosen.
    pub soft: RGBA,
    pub soft_more: RGBA,
    pub soft_danger: RGBA,
    pub hover: RGBA,
    pub press: RGBA,
    /// A card or a tile.
    pub surface: Fill,
    /// A surface that nothing shows through, as a sheet.
    pub plate: RGBA,
    /// Over the window while a sheet is open.
    pub smoke: RGBA,
}

thread_local! {
    static NOW: RefCell<Rc<Skin>> = RefCell::new(Rc::new(Skin::new(Theme::named(""), false)));
}

/// The skin that the window is drawn in now.
pub fn paint() -> Rc<Skin> {
    NOW.with_borrow(Rc::clone)
}

pub fn color(rgb: u32) -> RGBA {
    shade(rgb, 1.0)
}

pub fn shade(rgb: u32, alpha: f32) -> RGBA {
    let part = |shift: u32| ((rgb >> shift) & 0xFF) as f32 / 255.0;
    RGBA::new(part(16), part(8), part(0), alpha)
}

fn mix(a: u32, b: u32, part: f32) -> RGBA {
    let (a, b) = (color(a), color(b));
    let between = |a: f32, b: f32| a + (b - a) * part;
    RGBA::new(between(a.red(), b.red()), between(a.green(), b.green()), between(a.blue(), b.blue()), 1.0)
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

    /// The style sheet of the buttons, and the colours of the system's own
    /// controls inside the window.
    pub fn css(&self) -> String {
        let s = &self.theme.style;
        let mut css = String::new();
        let names = [
            ("accent_bg_color", self.accent),
            ("accent_fg_color", self.on_accent),
            ("accent_color", self.accent),
            ("window_bg_color", self.background),
            ("window_fg_color", self.text),
            ("view_bg_color", self.plate),
            ("view_fg_color", self.text),
            ("popover_bg_color", self.plate),
            ("popover_fg_color", self.text),
            ("dialog_bg_color", self.plate),
            ("dialog_fg_color", self.text),
        ];
        for (name, color) in names {
            _ = writeln!(css, "@define-color {name} {color};");
        }
        let over = |rgb, part| shade(rgb, part);
        let p = &self.palette;
        let none = RGBA::TRANSPARENT;
        // At rest, under the pointer, pressed, and the line.
        let looks = [
            ("normal", self.plate, self.soft_more, self.soft, self.line),
            ("accent", self.accent, over(p.accent, 0.88), over(p.accent, 0.76), self.accent),
            ("danger", self.soft_danger, over(p.danger, 0.24), self.soft_danger, self.danger),
            ("plain", none, self.hover, self.press, none),
            ("plain-danger", none, self.hover, self.press, none),
            ("bare", none, none, none, none),
        ];
        css += "button.cbb { padding: 0; min-width: 0; min-height: 0; box-shadow: none; background-image: none; outline-offset: 1px; \
                font-weight: normal; transition: background-color 120ms; }\n\
                button.cbb:disabled { opacity: 0.45; filter: none; }\n\
                button.cbb > cbb-panel { opacity: 1; }\n";
        for (name, rest, pointed, pressed, line) in looks {
            _ = writeln!(
                css,
                "button.cbb.{name} {{ background-color: {rest}; border: 1px solid {line}; }}\n\
                 button.cbb.{name}:hover {{ background-color: {pointed}; }}\n\
                 button.cbb.{name}:active {{ background-color: {pressed}; }}\n\
                 button.cbb.{name}:disabled {{ background-color: {rest}; }}"
            );
        }
        _ = writeln!(
            css,
            "button.cbb.bare {{ border: none; }}\n\
             button.cbb:checked, button.cbb:checked:hover {{ background-color: {}; border-color: {}; }}\n\
             button.cbb:focus:focus-visible, cbb-panel:focus:focus-visible {{ outline: 2px solid {}; }}\n\
             cbb-panel {{ border-radius: {}px; }}",
            self.soft_more, self.accent, self.accent, s.tile
        );
        for radius in 0..=64 {
            _ = writeln!(css, "button.cbb.radius-{radius} {{ border-radius: {radius}px; }}");
        }
        _ = writeln!(
            css,
            "entry, passwordentry {{ background-color: {plate}; color: {text}; border: 1px solid {line}; border-radius: {corner}px; }}\n\
             entry:focus-within {{ outline: 2px solid {accent}; }}\n\
             entry placeholder {{ color: {dim}; opacity: 1; }}\n\
             entry.mono, label.mono {{ font-family: monospace; }}\n\
             dropdown > button {{ background-color: {plate}; color: {text}; border: 1px solid {line}; border-radius: {corner}px; }}\n\
             checkbutton {{ color: {text}; }}\n\
             progressbar > trough {{ background-color: alpha({line}, 0.3); }}\n\
             windowcontrols {{ color: {text}; }}",
            plate = self.plate,
            text = self.text,
            line = self.line,
            accent = self.accent,
            dim = self.dim,
            corner = s.button.min(8.0),
        );
        css
    }
}
