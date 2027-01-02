// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the terminal can show: colours or none, the characters that lines and
//! bars are drawn with, and the styles that stand for the colours of a window.

use cbb_desk::ui::{Color, paint};
use ratatui_core::style::{Color as Ansi, Modifier, Style};

/// The terminal's own sixteen colours are used and never a shade of ours, so
/// that the text reads on whatever ground the person has chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Face {
    pub colors: bool,
    /// Lines and bars may be drawn with characters outside ASCII.
    pub unicode: bool,
}

impl Face {
    /// By the rules that console programs share: `NO_COLOR`, and the charset of the locale.
    pub fn of_surroundings() -> Face {
        Face::of(|name| std::env::var(name).ok().filter(|v| !v.is_empty()))
    }

    pub fn of(env: impl Fn(&str) -> Option<String>) -> Face {
        let locale = ["LC_ALL", "LC_CTYPE", "LANG"].into_iter().find_map(&env).unwrap_or_default().to_lowercase();
        // The console of Linux has a font of 256 characters, with the lines and the blocks among them.
        let unicode = locale.contains("utf-8") || locale.contains("utf8");
        let colors =
            env("NO_COLOR").is_none() && env("TERM").is_none_or(|t| !t.starts_with("vt") && !t.ends_with("-mono"));
        Face { colors, unicode }
    }

    /// The character, or what stands for it in ASCII.
    pub fn sign(self, sign: &'static str, plain: &'static str) -> &'static str {
        if self.unicode { sign } else { plain }
    }

    pub fn dots(self) -> &'static str {
        self.sign("…", "...")
    }

    /// The style for words in a colour of the skin.
    pub fn ink(self, color: Color) -> Style {
        let p = paint();
        let style = Style::new();
        if color == p.danger {
            self.colored(style.add_modifier(Modifier::BOLD), Ansi::Red)
        } else if color == p.accent {
            self.colored(style, Ansi::Cyan)
        } else if color == p.dim {
            style.add_modifier(Modifier::DIM)
        } else {
            style
        }
    }

    fn colored(self, style: Style, color: Ansi) -> Style {
        if self.colors { style.fg(color) } else { style }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(env: &[(&str, &str)]) -> Face {
        Face::of(|name| env.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).to_owned()))
    }

    #[test]
    fn what_the_surroundings_say() {
        assert_eq!(face(&[]), Face { colors: true, unicode: false });
        assert_eq!(face(&[("LANG", "de_DE.UTF-8")]), Face { colors: true, unicode: true });
        assert_eq!(face(&[("LC_ALL", "C"), ("LANG", "de_DE.utf8")]), Face { colors: true, unicode: false });
        assert_eq!(face(&[("LC_CTYPE", "C.UTF-8"), ("NO_COLOR", "1")]), Face { colors: false, unicode: true });
        assert!(!face(&[("TERM", "vt100")]).colors && !face(&[("TERM", "linux-mono")]).colors);
        assert!(face(&[("TERM", "xterm-256color")]).colors);
    }

    #[test]
    fn a_colour_is_never_all_that_tells() {
        let (p, plain) = (paint(), Face { colors: false, unicode: false });
        assert_eq!(plain.ink(p.danger).fg, None);
        assert_ne!(plain.ink(p.danger), plain.ink(p.text));
        assert_eq!(Face { colors: true, unicode: false }.ink(p.accent).fg, Some(Ansi::Cyan));
        assert_eq!(plain.sign("…", "..."), "...");
    }
}
