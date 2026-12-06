// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package blekeyboard

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/godbus/dbus/v5"
)

// TestLoadRefusesWhatItCannotRead checks that settings it cannot read or
// parse are an error, never the defaults: a keyboard the user turned on
// must not come back off in silence.
func TestLoadRefusesWhatItCannotRead(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, settingsFile), []byte("{on"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := Load(dir); err == nil || !strings.HasPrefix(err.Error(), settingsFile+": ") {
		t.Errorf("settings that are no JSON: %v", err)
	}
	dir = t.TempDir()
	if err := os.Mkdir(filepath.Join(dir, settingsFile), 0o700); err != nil {
		t.Fatal(err)
	}
	if _, err := Load(dir); err == nil {
		t.Error("settings that are a folder load")
	}
}

// TestHostOf checks how a bonded device is named: by its alias, else by
// its address, and by its path on the bus when BlueZ gives no address.
func TestHostOf(t *testing.T) {
	const dev = dbus.ObjectPath("/org/bluez/hci0/dev_X")
	for _, c := range []struct {
		props map[string]dbus.Variant
		want  Host
	}{
		{map[string]dbus.Variant{"Address": dbus.MakeVariant("AA:BB:CC:DD:EE:FF"), "Alias": dbus.MakeVariant("Phone")}, Host{Name: "Phone", Address: "AA:BB:CC:DD:EE:FF"}},
		{map[string]dbus.Variant{"Address": dbus.MakeVariant("AA:BB:CC:DD:EE:FF"), "Alias": dbus.MakeVariant("\x00\x07 ")}, Host{Name: "AA:BB:CC:DD:EE:FF", Address: "AA:BB:CC:DD:EE:FF"}},
		{map[string]dbus.Variant{"Alias": dbus.MakeVariant("Tablet")}, Host{Name: "Tablet", Address: string(dev)}},
		{map[string]dbus.Variant{}, Host{Name: "", Address: string(dev)}},
	} {
		if got := hostOf(dev, c.props); got != c.want {
			t.Errorf("%v: %+v, want %+v", c.props, got, c.want)
		}
	}
}

// TestPrintable checks that a name from the air keeps at most 64
// printable characters.
func TestPrintable(t *testing.T) {
	long := strings.Repeat("\u00e9", 70)
	if got := printable(long); got != strings.Repeat("\u00e9", 64) {
		t.Errorf("a long name: %d characters", len([]rune(got)))
	}
	if got := printable(" a\x1bb\tc "); got != "abc" {
		t.Errorf("control characters: %q", got)
	}
}
