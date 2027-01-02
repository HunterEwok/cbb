// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The theme's colours and lines as GTK takes them.

use std::fmt::Write;

pub use cbb_desk::ui::skin::*;
use gtk::gdk::RGBA;

pub fn rgba(c: Color) -> RGBA {
    RGBA::new(c.red, c.green, c.blue, c.alpha)
}

/// The style sheet of the buttons, and the colours of the system's own
/// controls inside the window.
pub fn css(skin: &Skin) -> String {
    let s = &skin.theme.style;
    let mut css = String::new();
    let names = [
        ("accent_bg_color", skin.accent),
        ("accent_fg_color", skin.on_accent),
        ("accent_color", skin.accent),
        ("window_bg_color", skin.background),
        ("window_fg_color", skin.text),
        ("view_bg_color", skin.plate),
        ("view_fg_color", skin.text),
        ("popover_bg_color", skin.plate),
        ("popover_fg_color", skin.text),
        ("dialog_bg_color", skin.plate),
        ("dialog_fg_color", skin.text),
    ];
    for (name, color) in names {
        _ = writeln!(css, "@define-color {name} {color};");
    }
    let over = |rgb, part| shade(rgb, part);
    let p = &skin.palette;
    let none = Color::NONE;
    // At rest, under the pointer, pressed, and the line.
    let looks = [
        ("normal", skin.plate, skin.soft_more, skin.soft, skin.line),
        ("accent", skin.accent, over(p.accent, 0.88), over(p.accent, 0.76), skin.accent),
        ("danger", skin.soft_danger, over(p.danger, 0.24), skin.soft_danger, skin.danger),
        ("plain", none, skin.hover, skin.press, none),
        ("plain-danger", none, skin.hover, skin.press, none),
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
        skin.soft_more, skin.accent, skin.accent, s.tile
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
        plate = skin.plate,
        text = skin.text,
        line = skin.line,
        accent = skin.accent,
        dim = skin.dim,
        corner = s.button.min(8.0),
    );
    css
}
