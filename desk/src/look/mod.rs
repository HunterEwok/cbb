// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The themes and the drawings of the window.

pub mod shapes;
pub mod tokens;

/// What a theme's surfaces are made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Flat,
    Glass,
    Liquid,
    Metal,
}

/// A theme's colours for the dark or the light appearance, each 0xRRGGBB
/// (apps/design/tokens.json).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub dark: bool,
    pub background: u32,
    pub surface: u32,
    pub grid: u32,
    /// Borders, dividers and the outline of what is off.
    pub line: u32,
    pub text: u32,
    pub text_dim: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub danger: u32,
}

/// What a theme draws besides its colours. The system's own controls keep the system's faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    pub display: &'static str,
    pub body: &'static str,
    pub mono: &'static str,
    /// The radius of the corners of each.
    pub button: f64,
    pub card: f64,
    pub tile: f64,
    pub chip: f64,
    /// The width of its lines; 0 for none.
    pub stroke: f64,
    pub material: Material,
    /// Large surfaces show a grid, as a drawing sheet does.
    pub grid: bool,
    /// Something off or waiting is dashed.
    pub dashed_off: bool,
    /// Small labels are in capitals.
    pub upper_labels: bool,
}

impl Style {
    pub const fn is_glass(&self) -> bool {
        matches!(self.material, Material::Glass | Material::Liquid)
    }
}

/// One of the themes that the person picks in Settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub name: &'static str,
    pub style: Style,
    pub dark: Palette,
    pub light: Palette,
}

impl Theme {
    /// The theme of the name, or the default one.
    pub fn named(name: &str) -> &'static Theme {
        tokens::THEMES.iter().find(|t| t.name == name).unwrap_or(&tokens::THEMES[0])
    }
}
