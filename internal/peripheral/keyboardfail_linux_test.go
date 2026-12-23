// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package peripheral

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/godbus/dbus/v5"

	"github.com/HunterEwok/cbb/internal/blekeyboard/bluetest"
	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/group"
)

// notADir is a path below a file, where nothing can be saved.
func notADir(t *testing.T) string {
	t.Helper()
	f := filepath.Join(t.TempDir(), "file")
	if err := os.WriteFile(f, nil, 0o600); err != nil {
		t.Fatal(err)
	}
	return filepath.Join(f, "dir")
}

// Settings of the keyboard that do not read turn nothing on: each command
// ends with why, the status shows it, and no paste goes there.
func TestKeyboardSettingsUnreadable(t *testing.T) {
	h, _ := keyboardHost(t)
	if err := kbd(t, h, "on", &control.Keyboard{Pastes: true}); err != nil {
		t.Fatal(err)
	}
	kept, err := filepath.Glob(filepath.Join(h.Dir, "*"))
	if err != nil || len(kept) != 1 {
		t.Fatalf("the settings are in %v, %v", kept, err)
	}
	if err := os.WriteFile(kept[0], []byte("{"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := h.ApplyKeyboard(); err == nil || !strings.Contains(err.Error(), "keyboard settings") {
		t.Errorf("opened by broken settings: %v", err)
	}
	if err := kbd(t, h, "pair", nil); err == nil {
		t.Error("paired by broken settings")
	}
	if err := h.NextKeyboardLayout(); err == nil {
		t.Error("switched the layout of broken settings")
	}
	if st := h.KeyboardStatus(); st == nil || st.Problem == "" {
		t.Errorf("the status: %+v", st)
	}
	if _, ok := h.Paste("x", true, false, func() bool { return true }); ok {
		t.Error("a paste went to the keyboard")
	}
}

// What the keyboard cannot do while its host is not there comes back as an
// error of the command, and settings that cannot be saved are not taken.
func TestKeyboardCommandsFail(t *testing.T) {
	h, f := keyboardHost(t)
	if err := kbd(t, h, "on", nil); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"accept", "refuse", "forget"} {
		if err := kbd(t, h, name, nil); err == nil {
			t.Errorf("%s with nobody there went", name)
		}
	}
	if err := kbd(t, h, "off", nil); err != nil {
		t.Fatal(err)
	}
	for _, name := range []string{"pair", "accept", "forget", "type"} {
		if err := kbd(t, h, name, nil); err == nil || !strings.Contains(err.Error(), "cbb keyboard on") {
			t.Errorf("%s while off: %v", name, err)
		}
	}
	stuck := &Host{Dir: notADir(t), Name: "Desk", OS: group.OSLinux, Logf: t.Logf, Bus: h.Bus}
	if err := kbd(t, stuck, "on", nil); err == nil {
		t.Error("turned on with nowhere to save it")
	}
	// Bluetooth goes off between turning the keyboard on and a paste.
	if err := kbd(t, h, "on", &control.Keyboard{Pastes: true}); err != nil {
		t.Fatal(err)
	}
	h.closeKeyboard()
	f.SetPowered(false)
	if r, ok := h.Paste("x", true, true, func() bool { return true }); !ok || r.Status != Failed || r.Reason == "" {
		t.Errorf("a paste with Bluetooth off: %+v, %v", r, ok)
	}
}

// The keyboard's bus is the given one, or the system's, and only on Linux;
// its name keeps to what an advertisement holds, by whole characters.
func TestKeyboardBusAndName(t *testing.T) {
	none := errors.New("no bus")
	h := &Host{Dir: t.TempDir(), OS: group.OSLinux, Logf: t.Logf, Bus: func() (*dbus.Conn, error) { return nil, none }}
	if err := kbd(t, h, "on", nil); !errors.Is(err, none) {
		t.Errorf("on without a bus: %v", err)
	}
	if _, err := (&Host{OS: group.OSMacOS}).keyboardBus(); !errors.Is(err, ErrKeyboardOS) {
		t.Errorf("a Mac's bus: %v", err)
	}
	f := bluetest.Start(t)
	t.Setenv("DBUS_SYSTEM_BUS_ADDRESS", f.Addr)
	conn, err := (&Host{OS: group.OSLinux}).keyboardBus()
	if err != nil {
		t.Fatalf("the system's bus: %v", err)
	}
	_ = conn.Close()
	long := (&Host{Name: strings.Repeat("\u0416", 20)}).keyboardName()
	if long != "CBB "+strings.Repeat("\u0416", 12) {
		t.Errorf("a long name is %q", long)
	}
}
