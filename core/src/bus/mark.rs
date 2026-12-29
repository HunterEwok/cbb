// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! What the host notes of a device beside what the bus knows: whether it is an
//! admin, whether it keeps no copy of the group, where it keeps its key, and what
//! kind of device it is. The last two are the device's own word, which nothing proves (docs/bus-group.md, "The
//! marks of the devices").

use alloc::vec::Vec;
use core::num::NonZeroU16;

use crate::bus::DeviceId;

/// Where a device keeps its key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyPlace {
    /// It did not say.
    #[default]
    Unknown,
    /// In a file.
    File,
    /// In its hardware.
    Hardware,
}

impl KeyPlace {
    /// Its number in a message and in the settings.
    pub const fn number(self) -> u8 {
        match self {
            KeyPlace::Unknown => 0,
            KeyPlace::File => 1,
            KeyPlace::Hardware => 2,
        }
    }

    /// The one with this number.
    pub const fn from_number(n: u8) -> Option<KeyPlace> {
        match n {
            0 => Some(KeyPlace::Unknown),
            1 => Some(KeyPlace::File),
            2 => Some(KeyPlace::Hardware),
            _ => None,
        }
    }
}

/// What kind of device it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeviceKind {
    /// It did not say.
    #[default]
    Unknown,
    /// A computer.
    Computer,
    /// A phone or a tablet.
    Phone,
    /// A watch.
    Watch,
    /// A small device: a board, a keyboard, a router.
    Small,
}

impl DeviceKind {
    /// Its number in a message and in the settings, as the app API has it.
    pub const fn number(self) -> u8 {
        match self {
            DeviceKind::Unknown => 0,
            DeviceKind::Computer => 1,
            DeviceKind::Phone => 2,
            DeviceKind::Watch => 3,
            DeviceKind::Small => 4,
        }
    }

    /// Whether a device of this kind keeps a copy of the group: a
    /// watch and a small device have no room for it.
    pub const fn keeps_copy(self) -> bool {
        !matches!(self, DeviceKind::Watch | DeviceKind::Small)
    }

    /// Its number in the registry Appearance Values of Bluetooth, which the
    /// description of a device in the bus has: a computer, a phone, a watch. A
    /// small device that says what it is runs `cbb` and is a computer.
    pub const fn appearance(self) -> Option<NonZeroU16> {
        match self {
            DeviceKind::Unknown => None,
            DeviceKind::Computer | DeviceKind::Small => NonZeroU16::new(0x0080),
            DeviceKind::Phone => NonZeroU16::new(0x0040),
            DeviceKind::Watch => NonZeroU16::new(0x00C0),
        }
    }

    /// The one with this number.
    pub const fn from_number(n: u8) -> Option<DeviceKind> {
        match n {
            0 => Some(DeviceKind::Unknown),
            1 => Some(DeviceKind::Computer),
            2 => Some(DeviceKind::Phone),
            3 => Some(DeviceKind::Watch),
            4 => Some(DeviceKind::Small),
            _ => None,
        }
    }

    /// The kind of a device that has this form ([`About::form`](super::member::About)).
    pub fn of(form: &str) -> DeviceKind {
        match form {
            "" => DeviceKind::Unknown,
            "phone" | "tablet" => DeviceKind::Phone,
            "watch" => DeviceKind::Watch,
            "board" => DeviceKind::Small,
            _ => DeviceKind::Computer,
        }
    }
}

/// What a device says of itself at the door, before it is in the group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Says {
    /// Where it keeps its key.
    pub key: KeyPlace,
    /// What it is.
    pub kind: DeviceKind,
}

/// The note of the host about one device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The device.
    pub device: DeviceId,
    /// It is an admin.
    pub admin: bool,
    /// The person took it off the devices that keep a copy of the group.
    pub no_copy: bool,
    /// What it said of itself.
    pub says: Says,
}

/// The bits of the byte that the person decides.
const ADMIN: u8 = 1;
const NO_COPY: u8 = 2;

/// The bytes of one mark.
pub(crate) const MARK: usize = 35;

impl Mark {
    /// A device of which nothing is noted.
    pub(crate) fn new(device: DeviceId) -> Mark {
        Mark { device, admin: false, no_copy: false, says: Says::default() }
    }

    /// Whether it says nothing. Such a mark is not kept.
    pub(crate) fn is_empty(&self) -> bool {
        !self.admin && !self.no_copy && self.says == Says::default()
    }

    pub(crate) fn write(&self, to: &mut Vec<u8>) {
        to.extend_from_slice(&self.device.0);
        let decided = if self.admin { ADMIN } else { 0 } | if self.no_copy { NO_COPY } else { 0 };
        to.extend([decided, self.says.key.number(), self.says.kind.number()]);
    }

    pub(crate) fn read(bytes: &[u8; MARK]) -> Option<Mark> {
        let (device, rest) = bytes.split_first_chunk::<32>()?;
        let [decided, key, kind] = rest else { return None };
        if decided & !(ADMIN | NO_COPY) != 0 {
            return None;
        }
        Some(Mark {
            device: DeviceId(*device),
            admin: decided & ADMIN != 0,
            no_copy: decided & NO_COPY != 0,
            says: Says { key: KeyPlace::from_number(*key)?, kind: DeviceKind::from_number(*kind)? },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_stay() {
        for (n, key) in [(0, KeyPlace::Unknown), (1, KeyPlace::File), (2, KeyPlace::Hardware)] {
            assert_eq!((key.number(), KeyPlace::from_number(n)), (n, Some(key)));
        }
        let kinds =
            [DeviceKind::Unknown, DeviceKind::Computer, DeviceKind::Phone, DeviceKind::Watch, DeviceKind::Small];
        for (n, kind) in (0..).zip(kinds) {
            assert_eq!((kind.number(), DeviceKind::from_number(n)), (n, Some(kind)));
        }
        assert_eq!((KeyPlace::from_number(3), DeviceKind::from_number(5)), (None, None));
    }

    #[test]
    fn a_form_has_a_kind() {
        let kinds = ["", "phone", "tablet", "watch", "board", "laptop", "server"].map(DeviceKind::of);
        use DeviceKind::{Computer, Phone, Small, Unknown, Watch};
        assert_eq!(kinds, [Unknown, Phone, Phone, Watch, Small, Computer, Computer]);
    }
}
