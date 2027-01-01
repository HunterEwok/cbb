// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//! The programs whose windows show another computer's screen or a virtual
//! machine, by their window class or their program's name, in lower case. A
//! paste there reaches only the window's own clipboard, which the other
//! side may not share; typed keys reach its field.

const REMOTE: &[&str] = &[
    // Remote screens.
    "mstsc.exe",
    "msrdc.exe",
    "windowsapp.exe",
    "anydesk.exe",
    "teamviewer.exe",
    "rustdesk.exe",
    "vncviewer.exe",
    "tvnviewer.exe",
    "parsecd.exe",
    "remmina",
    "org.remmina.remmina",
    "xfreerdp",
    "wlfreerdp",
    "sdl-freerdp",
    "krdc",
    "org.kde.krdc",
    "vinagre",
    "gnome-connections",
    "org.gnome.connections",
    "remote-viewer",
    "virt-viewer",
    "anydesk",
    "teamviewer",
    "rustdesk",
    "vncviewer",
    "tigervnc",
    "parsecd",
    // Virtual machines.
    "vmconnect.exe",
    "vmware.exe",
    "vmplayer.exe",
    "virtualboxvm.exe",
    "qemu-system-x86_64.exe",
    "qemu-system-x86_64w.exe",
    "qemu-system-aarch64.exe",
    "virtualboxvm",
    "vmware",
    "vmplayer",
    "virt-manager",
    "gnome-boxes",
    "org.gnome.boxes",
    "qemu",
    "qemu-system-x86_64",
    "qemu-system-aarch64",
];

/// Whether name, a window's class or a program's path or name, is one that
/// shows another computer's screen or a virtual machine.
pub(crate) fn remote_app(name: &str) -> bool {
    let name = name.trim_end_matches(['/', '\\']);
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name).to_lowercase();
    REMOTE.contains(&base.as_str())
}
