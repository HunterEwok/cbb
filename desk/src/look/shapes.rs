// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The icons of the window, on a grid of 24, as path data. They are drawn
//! rather than taken from a font or an icon theme, so that each is the same
//! on every system and sits in the middle of its button.

use crate::model::devices::{Connection, Form, Mark};

/// What is drawn with a line of 1.8, and what is filled.
#[derive(Debug, PartialEq, Eq)]
pub struct Drawing {
    pub line: &'static str,
    pub fill: &'static str,
}

const fn lines(line: &'static str) -> Drawing {
    Drawing { line, fill: "" }
}

const fn both(line: &'static str, fill: &'static str) -> Drawing {
    Drawing { line, fill }
}

pub const LAPTOP: &Drawing = &lines(
    "M5.5 5h13a1.5 1.5 0 0 1 1.5 1.5v8a1.5 1.5 0 0 1 -1.5 1.5h-13a1.5 1.5 0 0 1 -1.5 -1.5v-8a1.5 1.5 0 0 1 1.5 -1.5zM2 19h20",
);
pub const DESKTOP: &Drawing = &lines(
    "M4.5 4h15a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1 -1.5 1.5h-15a1.5 1.5 0 0 1 -1.5 -1.5v-9a1.5 1.5 0 0 1 1.5 -1.5zM12 16v4M8 20h8",
);
pub const PHONE: &Drawing = &lines(
    "M9.5 2.5h5a2.5 2.5 0 0 1 2.5 2.5v14a2.5 2.5 0 0 1 -2.5 2.5h-5a2.5 2.5 0 0 1 -2.5 -2.5v-14a2.5 2.5 0 0 1 2.5 -2.5zM10.5 18.5h3",
);
pub const TABLET: &Drawing =
    &lines("M6.5 2.5h11a2 2 0 0 1 2 2v15a2 2 0 0 1 -2 2h-11a2 2 0 0 1 -2 -2v-15a2 2 0 0 1 2 -2zM10.5 18.5h3");
pub const TV: &Drawing = &lines(
    "M4 5h16a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1 -1.5 1.5h-16a1.5 1.5 0 0 1 -1.5 -1.5v-9a1.5 1.5 0 0 1 1.5 -1.5zM8 20.5h8M9 2l3 3 3-3",
);
pub const BOARD: &Drawing = &lines(
    "M7.5 6h9a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1 -1.5 1.5h-9a1.5 1.5 0 0 1 -1.5 -1.5v-9a1.5 1.5 0 0 1 1.5 -1.5zM10.3 9.5h3.4a0.8 0.8 0 0 1 0.8 0.8v3.4a0.8 0.8 0 0 1 -0.8 0.8h-3.4a0.8 0.8 0 0 1 -0.8 -0.8v-3.4a0.8 0.8 0 0 1 0.8 -0.8zM9 2.5V6M12 2.5V6M15 2.5V6M9 18v3.5M12 18v3.5M15 18v3.5M2.5 9H6M2.5 12H6M2.5 15H6M18 9h3.5M18 12h3.5M18 15h3.5",
);
pub const SERVER: &Drawing = &both(
    "M5.5 3.5h13a1.5 1.5 0 0 1 1.5 1.5v4a1.5 1.5 0 0 1 -1.5 1.5h-13a1.5 1.5 0 0 1 -1.5 -1.5v-4a1.5 1.5 0 0 1 1.5 -1.5zM5.5 13.5h13a1.5 1.5 0 0 1 1.5 1.5v4a1.5 1.5 0 0 1 -1.5 1.5h-13a1.5 1.5 0 0 1 -1.5 -1.5v-4a1.5 1.5 0 0 1 1.5 -1.5z",
    "M7 7a1 1 0 1 0 2 0a1 1 0 1 0 -2 0zM7 17a1 1 0 1 0 2 0a1 1 0 1 0 -2 0z",
);
pub const ROUTER: &Drawing = &both(
    "M4.5 12h15a1.5 1.5 0 0 1 1.5 1.5v5a1.5 1.5 0 0 1 -1.5 1.5h-15a1.5 1.5 0 0 1 -1.5 -1.5v-5a1.5 1.5 0 0 1 1.5 -1.5zM7 12L5 4M17 12l2-8",
    "M6.5 16a1 1 0 1 0 2 0a1 1 0 1 0 -2 0zM10 16a1 1 0 1 0 2 0a1 1 0 1 0 -2 0z",
);
pub const CONSOLE: &Drawing = &both(
    "M7.5 7h9a5 5 0 0 1 5 5v1a5 5 0 0 1 -5 5h-9a5 5 0 0 1 -5 -5v-1a5 5 0 0 1 5 -5zM7 10.5v4M5 12.5h4",
    "M14.5 11a1 1 0 1 0 2 0a1 1 0 1 0 -2 0zM16.5 13.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0z",
);
pub const WATCH: &Drawing = &lines(
    "M10 6h4a3 3 0 0 1 3 3v6a3 3 0 0 1 -3 3h-4a3 3 0 0 1 -3 -3v-6a3 3 0 0 1 3 -3zM9 6l.5-3.5M15 6l-.5-3.5M9 18l.5 3.5M15 18l-.5 3.5",
);
pub const RETRO: &Drawing = &both(
    "M3.5 7h17a1.5 1.5 0 0 1 1.5 1.5v7a1.5 1.5 0 0 1 -1.5 1.5h-17a1.5 1.5 0 0 1 -1.5 -1.5v-7a1.5 1.5 0 0 1 1.5 -1.5zM7 14h10",
    "M5.2 10.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0zM8.2 10.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0zM11.2 10.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0zM14.2 10.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0zM17.2 10.5a0.8 0.8 0 1 0 1.6 0a0.8 0.8 0 1 0 -1.6 0z",
);
pub const OTHER: &Drawing = &lines(
    "M5.5 7h13a1.5 1.5 0 0 1 1.5 1.5v10a1.5 1.5 0 0 1 -1.5 1.5h-13a1.5 1.5 0 0 1 -1.5 -1.5v-10a1.5 1.5 0 0 1 1.5 -1.5zM4 11h16M9 3.5L4 7M15 3.5l5 3.5M9 3.5h6",
);
pub const TILES: &Drawing = &lines(
    "M5.5 4h3.5a1.5 1.5 0 0 1 1.5 1.5v3.5a1.5 1.5 0 0 1 -1.5 1.5h-3.5a1.5 1.5 0 0 1 -1.5 -1.5v-3.5a1.5 1.5 0 0 1 1.5 -1.5zM15 4h3.5a1.5 1.5 0 0 1 1.5 1.5v3.5a1.5 1.5 0 0 1 -1.5 1.5h-3.5a1.5 1.5 0 0 1 -1.5 -1.5v-3.5a1.5 1.5 0 0 1 1.5 -1.5zM5.5 13.5h3.5a1.5 1.5 0 0 1 1.5 1.5v3.5a1.5 1.5 0 0 1 -1.5 1.5h-3.5a1.5 1.5 0 0 1 -1.5 -1.5v-3.5a1.5 1.5 0 0 1 1.5 -1.5zM15 13.5h3.5a1.5 1.5 0 0 1 1.5 1.5v3.5a1.5 1.5 0 0 1 -1.5 1.5h-3.5a1.5 1.5 0 0 1 -1.5 -1.5v-3.5a1.5 1.5 0 0 1 1.5 -1.5z",
);
pub const LIST: &Drawing = &lines("M5 6.5h14M5 12h14M5 17.5h14");
pub const ORBIT: &Drawing =
    &lines("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0zM9.5 12a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0 -5 0z");
pub const ARRANGE: &Drawing = &lines("M8 19V5M4.5 8.5L8 5l3.5 3.5M16 5v14M12.5 15.5L16 19l3.5-3.5");
pub const ADD: &Drawing = &lines("M12 5v14M5 12h14");
pub const SETTINGS: &Drawing = &lines(
    "M10.61 5.14L10.85 2.47L13.15 2.47L13.39 5.14L15.87 6.17L17.93 4.45L19.55 6.07L17.83 8.13L18.86 10.61L21.53 10.85L21.53 13.15L18.86 13.39L17.83 15.87L19.55 17.93L17.93 19.55L15.87 17.83L13.39 18.86L13.15 21.53L10.85 21.53L10.61 18.86L8.13 17.83L6.07 19.55L4.45 17.93L6.17 15.87L5.14 13.39L2.47 13.15L2.47 10.85L5.14 10.61L6.17 8.13L4.45 6.07L6.07 4.45L8.13 6.17ZM9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0z",
);
pub const BACK: &Drawing = &lines("M14.5 5.5L8 12l6.5 6.5");
pub const CLOSE: &Drawing = &lines("M6.5 6.5l11 11M17.5 6.5l-11 11");
pub const MORE: &Drawing = &both(
    "",
    "M10.8 6a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0 -2.4 0zM10.8 12a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0 -2.4 0zM10.8 18a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0 -2.4 0z",
);
pub const HOUSE: &Drawing = &lines("M3.5 11L12 4l8.5 7M6 9.5V20h12V9.5M10 20v-5.5h4V20");
pub const GLOBE: &Drawing = &lines(
    "M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM3.5 12h17M12 3.5c2.5 2.6 3.6 5.4 3.6 8.5s-1.1 5.9-3.6 8.5c-2.5-2.6-3.6-5.4-3.6-8.5s1.1-5.9 3.6-8.5z",
);
pub const SPEAKER: &Drawing = &lines("M4 9h4l5-4v14l-5-4H4zM16.5 9a4 4 0 0 1 0 6");
pub const SPEAKER_OFF: &Drawing = &lines("M4 9h4l5-4v14l-5-4H4zM16 9l5 6M21 9l-5 6");
pub const AUTO: &Drawing = &both("M4 12a8 8 0 1 0 16 0a8 8 0 1 0 -16 0zM12 4v16", "M12 4a8 8 0 0 1 0 16z");
pub const MOON: &Drawing = &lines("M19.5 14.5A8 8 0 0 1 9.5 4.5a8 8 0 1 0 10 10z");
pub const SUN: &Drawing = &lines(
    "M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0zM12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4",
);
pub const CHECK: &Drawing = &lines("M5 12.5l4.5 4.5L19 7.5");
pub const PENCIL: &Drawing = &lines("M4 20l1-4.5L16.5 4l3.5 3.5L8.5 19zM14 6.5l3.5 3.5");
pub const STAR: &Drawing = &lines("M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1.1 5.9L12 16.9l-5.3 2.8 1.1-5.9L3.5 9.7l5.9-.8z");
pub const STAR_FULL: &Drawing =
    &both("", "M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1.1 5.9L12 16.9l-5.3 2.8 1.1-5.9L3.5 9.7l5.9-.8z");
pub const STAR_OFF: &Drawing =
    &lines("M12 3.5l2.6 5.4 5.9.8-4.3 4.1 1.1 5.9L12 16.9l-5.3 2.8 1.1-5.9L3.5 9.7l5.9-.8zM4 4l16 16");
pub const HERE: &Drawing = &both("", "M20 4L4 10.6l7.2 2.2L13.4 20z");
pub const QUESTION: &Drawing = &both(
    "M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM9.5 9.7a2.5 2.5 0 1 1 3.7 2.2c-.8.4-1.2.9-1.2 1.8",
    "M11 16.6a1 1 0 1 0 2 0a1 1 0 1 0 -2 0z",
);
pub const TRASH: &Drawing = &lines("M4.5 6.5h15M9.5 6.5V4h5v2.5M6.5 6.5l.9 13.5h9.2l.9-13.5M10 10.5v5.5M14 10.5v5.5");
pub const SEND: &Drawing = &lines("M21 3.5L3 10.5l6.5 3L21 3.5L13.5 21l-4-7.5");
pub const FOLDER: &Drawing = &lines("M3.5 6.5h6l2 2.5h9v10.5h-17z");
pub const INFO: &Drawing =
    &both("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM12 11v5.5", "M11 7.8a1 1 0 1 0 2 0a1 1 0 1 0 -2 0z");
pub const WARNING: &Drawing = &both("M12 4L21.5 20h-19zM12 10v5", "M11 17.4a1 1 0 1 0 2 0a1 1 0 1 0 -2 0z");
pub const STOP: &Drawing = &lines("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM8.5 8.5l7 7M15.5 8.5l-7 7");
pub const COPY: &Drawing = &lines(
    "M10 8.5h8.5a1.5 1.5 0 0 1 1.5 1.5v8.5a1.5 1.5 0 0 1 -1.5 1.5h-8.5a1.5 1.5 0 0 1 -1.5 -1.5v-8.5a1.5 1.5 0 0 1 1.5 -1.5zM15.5 8.5V4H4v11.5h4.5",
);
pub const DOWNLOAD: &Drawing =
    &lines("M3.5 12a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM12 7v9.5M8.3 13l3.7 3.7 3.7-3.7");
pub const PRINTER: &Drawing = &lines("M7 9V4h10v5M7 17H4V9h16v8h-3M7 14h10v6.5H7z");
pub const KEY: &Drawing = &lines("M4 15.5a4 4 0 1 0 8 0a4 4 0 1 0 -8 0zM11 12.5L19.5 4M16 7.5l3 3M13.7 9.8l2 2");
pub const ENVELOPE: &Drawing = &lines("M3.5 10L12 4l8.5 6v10h-17zM3.5 10l8.5 6 8.5-6");
pub const LESS: &Drawing = &lines("M5.5 9.5L12 16L18.5 9.5");
pub const FORWARD: &Drawing = &lines("M9.5 5.5L16 12l-6.5 6.5");
pub const CAMERA_OFF: &Drawing = &lines("M3.5 7h11v10h-11zM14.5 11l6-3.5v9l-6-3.5M3 3l18 18");
pub const POWER: &Drawing = &lines("M12 3v9M17.6 6.6a8 8 0 1 1-11.2 0");
pub const WEB: &Drawing =
    &lines("M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0zM12 3c2.2 0 4 4 4 9s-1.8 9-4 9-4-4-4-9 1.8-9 4-9zM3 12h18");

pub fn of_form(form: Form) -> &'static Drawing {
    match form {
        Form::Laptop => LAPTOP,
        Form::Desktop => DESKTOP,
        Form::Phone => PHONE,
        Form::Tablet => TABLET,
        Form::Tv => TV,
        Form::Board => BOARD,
        Form::Server => SERVER,
        Form::Router => ROUTER,
        Form::Console => CONSOLE,
        Form::Watch => WATCH,
        Form::Retro => RETRO,
        Form::Other => OTHER,
    }
}

pub fn of_mark(mark: Mark) -> &'static Drawing {
    match mark {
        Mark::This => HERE,
        Mark::Root => STAR_FULL,
        Mark::Admin => STAR,
    }
}

/// A stroke or a filled part of the connection mark, in its own colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub data: &'static str,
    pub color: u32,
    /// The width of the line; 0 for a filled part.
    pub width: f64,
}

const fn ink(data: &'static str, color: u32, width: f64) -> Ink {
    Ink { data, color, width }
}

const DARK: u32 = 0x2B2F36;
const RED: u32 = 0xD92D20;
const WIFI: Ink =
    ink("M3 10A13 13 0 0 1 21 10M6.5 13.5A8 8 0 0 1 17.5 13.5M9.5 16.8A3.5 3.5 0 0 1 14.5 16.8", DARK, 2.2);
const DOT: Ink = ink("M10.7 19.8a1.3 1.3 0 1 0 2.6 0a1.3 1.3 0 1 0 -2.6 0z", DARK, 0.0);

/// The mark of how this device's exchange stands (docs/apps.md, "The
/// reference apps"). Its signs are in a box of 37 around a grid of 24; the two
/// without a reason to read are a little smaller.
pub const fn connection(state: Connection) -> &'static [Ink] {
    const GOOD: &[Ink] = &[ink("M4 20V17M9 20V13M14 20V9M19 20V5", 0x0B6B3A, 2.2)];
    const LOCAL: &[Ink] = &[ink("M3 11L12 4L21 11M5 10V20H19V10", 0x7A5200, 2.2)];
    const OFF: &[Ink] = &[
        WIFI,
        DOT,
        ink("M-4.6 12a16.6 16.6 0 1 0 33.2 0a16.6 16.6 0 1 0 -33.2 0z", RED, 2.6),
        ink("M0.3 23.7L23.7 0.3", RED, 2.6),
    ];
    const TROUBLE: &[Ink] = &[
        WIFI,
        DOT,
        ink("M6 5a6 6 0 1 0 12 0a6 6 0 1 0 -12 0z", RED, 0.0),
        ink("M12 1.9V5.8", 0xFF_FFFF, 2.0),
        ink("M10.95 8.2a1.05 1.05 0 1 0 2.1 0a1.05 1.05 0 1 0 -2.1 0z", 0xFF_FFFF, 0.0),
    ];
    match state {
        Connection::Good => GOOD,
        Connection::Local => LOCAL,
        Connection::Off => OFF,
        Connection::Trouble => TROUBLE,
    }
}

/// The colour of the circle under the sign.
pub const fn connection_ground(state: Connection) -> u32 {
    match state {
        Connection::Good => 0xDDF3E6,
        Connection::Local => 0xFFF1C7,
        Connection::Off | Connection::Trouble => 0xFDE3E1,
    }
}

/// The size of the box that the sign fills.
pub const fn connection_box(state: Connection) -> f64 {
    if state.explained() { 37.0 } else { 40.8 }
}
