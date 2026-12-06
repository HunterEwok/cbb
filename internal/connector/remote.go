// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"path/filepath"
	"strings"
)

// remoteApps are the programs whose windows show another computer's screen
// or a virtual machine, by their executable's name on Windows or their
// window class on Linux, in lower case. A paste there reaches only the
// window's own clipboard, which the other side may not share; typed keys
// reach its field. The Mac app keeps its own list by bundle ID.
var remoteApps = map[string]bool{
	// Remote screens.
	"mstsc.exe": true, "msrdc.exe": true, "windowsapp.exe": true, "anydesk.exe": true,
	"teamviewer.exe": true, "rustdesk.exe": true, "vncviewer.exe": true, "tvnviewer.exe": true,
	"parsecd.exe": true, "remmina": true, "org.remmina.remmina": true, "xfreerdp": true,
	"wlfreerdp": true, "sdl-freerdp": true, "krdc": true, "org.kde.krdc": true, "vinagre": true,
	"gnome-connections": true, "org.gnome.connections": true, "remote-viewer": true,
	"virt-viewer": true, "anydesk": true, "teamviewer": true, "rustdesk": true, "vncviewer": true,
	"tigervnc": true, "parsecd": true,
	// Virtual machines.
	"vmconnect.exe": true, "vmware.exe": true, "vmplayer.exe": true, "virtualboxvm.exe": true,
	"qemu-system-x86_64.exe": true, "qemu-system-x86_64w.exe": true, "qemu-system-aarch64.exe": true,
	"virtualboxvm": true, "vmware": true, "vmplayer": true, "virt-manager": true,
	"gnome-boxes": true, "org.gnome.boxes": true, "qemu": true, "qemu-system-x86_64": true,
	"qemu-system-aarch64": true,
}

// RemoteApp reports whether name, an executable's path or name or a
// window's class, is a program that shows another computer's screen or a
// virtual machine.
func RemoteApp(name string) bool {
	return remoteApps[strings.ToLower(filepath.Base(strings.ReplaceAll(name, `\`, "/")))]
}
