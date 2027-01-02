// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the window reads of a device of the group.

use crate::api::{self, Device, DeviceKind, DeviceRef, Endpoint, KeyLevel, home_screen};
use crate::files::hex;
use crate::{clock, t};

/// What a device is, for its icon and its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Laptop,
    Desktop,
    Phone,
    Tablet,
    Tv,
    Board,
    Server,
    Router,
    Console,
    Watch,
    Retro,
    Other,
}

impl Form {
    pub fn title(self) -> String {
        match self {
            Form::Laptop => t!("Laptop"),
            Form::Desktop => t!("Computer"),
            Form::Phone => t!("Phone"),
            Form::Tablet => t!("Tablet"),
            Form::Tv => t!("TV"),
            Form::Board => t!("Board"),
            Form::Server => t!("Server"),
            Form::Router => t!("Router"),
            Form::Console => t!("Game console"),
            Form::Watch => t!("Watch"),
            Form::Retro => t!("Retro computer"),
            Form::Other => t!("Device"),
        }
    }
}

/// A mark of a device: this one, the main one, an admin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mark {
    This,
    Root,
    Admin,
}

impl Mark {
    pub fn title(self) -> String {
        match self {
            Mark::This => t!("This device"),
            Mark::Root => t!("Main device"),
            Mark::Admin => t!("Admin"),
        }
    }
}

/// What the window reads of a device.
pub trait Reads {
    /// Its ID in hex, by which the window names it.
    fn id_hex(&self) -> String;
    /// The name that the group shows it by.
    fn shown(&self) -> String;
}

impl Reads for Device {
    fn id_hex(&self) -> String {
        hex(&self.id)
    }

    fn shown(&self) -> String {
        match (self.display_name.as_str(), self.name.as_str()) {
            ("", "") => self.id_hex(),
            ("", name) | (name, _) => name.to_owned(),
        }
    }
}

impl Reads for DeviceRef {
    fn id_hex(&self) -> String {
        hex(&self.id)
    }

    fn shown(&self) -> String {
        if self.name.is_empty() { self.id_hex() } else { self.name.clone() }
    }
}

/// Whether it is there now. The device that the app runs on always is.
pub fn is_online(d: &Device) -> bool {
    d.self_ || d.online
}

pub fn is_muted(d: &Device) -> bool {
    d.standing.as_ref().is_some_and(|s| s.muted)
}

pub fn may(d: &Device, action: &str) -> bool {
    d.actions.iter().any(|a| a == action)
}

/// Its form as its hello says, or else as the group's list and its system
/// tell: a Mac is taken for a laptop, another computer for a desktop.
pub fn form(d: &Device) -> Form {
    match d.form.to_ascii_lowercase().as_str() {
        "laptop" => return Form::Laptop,
        "desktop" => return Form::Desktop,
        "phone" => return Form::Phone,
        "tablet" => return Form::Tablet,
        "tv" => return Form::Tv,
        "board" => return Form::Board,
        "server" => return Form::Server,
        "router" => return Form::Router,
        "console" => return Form::Console,
        "watch" => return Form::Watch,
        "retro" => return Form::Retro,
        "other" => return Form::Other,
        _ => {}
    }
    match (d.kind(), d.os.as_str()) {
        (DeviceKind::Phone, _) => Form::Phone,
        (DeviceKind::Watch, _) => Form::Watch,
        (_, "none") | (DeviceKind::Small, _) => Form::Board,
        (_, "macos") => Form::Laptop,
        (_, "ios" | "android" | "aurora" | "sailfish" | "harmonyos") => Form::Phone,
        _ => Form::Desktop,
    }
}

/// The name of its operating system, the same in every language; empty for an unknown one.
pub fn system(d: &Device) -> &'static str {
    match d.os.as_str() {
        "linux" => "Linux",
        "windows" => "Windows",
        "macos" => "macOS",
        "ios" => "iOS",
        "android" => "Android",
        "aurora" => "Aurora OS",
        "sailfish" => "Sailfish OS",
        "harmonyos" => "HarmonyOS",
        "watchos" => "watchOS",
        "wearos" => "Wear OS",
        _ => "",
    }
}

/// Its system with the version that its hello gives; Linux names its
/// distribution, which says more than "Linux".
pub fn system_with_version(d: &Device) -> String {
    match (system(d), d.os_version.as_str()) {
        ("", version) => version.to_owned(),
        ("Linux", version) if !version.is_empty() => version.to_owned(),
        (system, "") => system.to_owned(),
        (system, version) => format!("{system} {version}"),
    }
}

pub fn role(d: &Device) -> String {
    match (d.root, d.admin) {
        (true, _) => t!("Main device"),
        (_, true) => t!("Admin"),
        _ => t!("Member"),
    }
}

/// Where its keys are, as the device said when it joined.
pub fn keys(key: KeyLevel) -> String {
    match key {
        KeyLevel::KeyFiles => t!("Keys in a file"),
        KeyLevel::KeyHardware => t!("Keys in hardware"),
        KeyLevel::KeyProven => t!("Keys in proven hardware"),
        KeyLevel::Unspecified => t!("Key location unknown"),
    }
}

/// What a device that wants to join says of itself. That its keys are proven
/// nobody takes from its own word.
pub fn says(kind: DeviceKind, key: KeyLevel) -> String {
    let kind = match kind {
        DeviceKind::Computer => t!("Computer"),
        DeviceKind::Phone => t!("Phone"),
        DeviceKind::Watch => t!("Watch"),
        DeviceKind::Small => t!("Board"),
        DeviceKind::Unspecified => t!("Kind unknown"),
    };
    t!("The device says: %@ · %@", kind, keys(if key == KeyLevel::KeyProven { KeyLevel::Unspecified } else { key }))
}

pub fn marks(d: &Device) -> Vec<Mark> {
    let role = if d.root { Some(Mark::Root) } else { d.admin.then_some(Mark::Admin) };
    d.self_.then_some(Mark::This).into_iter().chain(role).collect()
}

/// When it was there last: the time today, the day before.
pub fn seen(ms: u64) -> String {
    clock::seen(ms, clock::now_ms())
}

/// The server as a person names it: the project's own by its site.
pub fn server(server: Option<&Endpoint>) -> String {
    match server {
        Some(s) if !s.project && !s.endpoint.is_empty() => s.endpoint.clone(),
        _ => "cbb.tools".to_owned(),
    }
}

/// How long a mute or a pause of the sync lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MuteTime {
    Hour,
    Eight,
    Tomorrow,
    Ever,
}

impl MuteTime {
    pub const ALL: [MuteTime; 4] = [MuteTime::Hour, MuteTime::Eight, MuteTime::Tomorrow, MuteTime::Ever];

    pub fn title(self) -> String {
        match self {
            MuteTime::Hour => t!("For an hour"),
            MuteTime::Eight => t!("For 8 hours"),
            MuteTime::Tomorrow => t!("Until tomorrow"),
            MuteTime::Ever => t!("Until I turn it back on"),
        }
    }

    /// Milliseconds from now, 0 for until turned back on. Tomorrow begins at 8 in the morning.
    pub fn ms(self) -> u64 {
        match self {
            MuteTime::Hour => 3_600_000,
            MuteTime::Eight => 28_800_000,
            MuteTime::Tomorrow => clock::to_tomorrow(clock::now_ms()),
            MuteTime::Ever => 0,
        }
    }
}

/// How the exchange of this device stands, in the one symbol of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    /// Everything is on, and nothing stops the exchange.
    Good,
    /// The internet is off: only the local network.
    Local,
    /// CBB is off on this device.
    Off,
    /// Something stops the exchange or a part of it; the reasons say what.
    Trouble,
}

impl Connection {
    /// The mark of HM; a screen that is not there yet says nothing.
    pub fn of(home: Option<&api::HomeScreen>) -> Connection {
        match home.map(api::HomeScreen::mark) {
            Some(home_screen::Mark::Local) => Connection::Local,
            Some(home_screen::Mark::Off) => Connection::Off,
            Some(home_screen::Mark::Trouble) => Connection::Trouble,
            _ => Connection::Good,
        }
    }

    /// Whether the reasons have something to say about it.
    pub const fn explained(self) -> bool {
        matches!(self, Connection::Off | Connection::Trouble)
    }

    pub fn title(self) -> String {
        match self {
            Connection::Good => t!("Connected"),
            Connection::Local => t!("Local network only"),
            Connection::Off => t!("CBB is off"),
            Connection::Trouble => t!("Connection problem"),
        }
    }
}

#[cfg(test)]
mod tests;
