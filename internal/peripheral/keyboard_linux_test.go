// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package peripheral

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"

	"github.com/godbus/dbus/v5"

	"github.com/HunterEwok/cbb/internal/blekeyboard/bluetest"
	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/group"
)

func keyboardHost(t *testing.T) (*Host, *bluetest.BlueZ) {
	t.Helper()
	f := bluetest.Start(t)
	h := &Host{Dir: t.TempDir(), Name: "Desk", OS: group.OSLinux, Logf: t.Logf,
		Bus: func() (*dbus.Conn, error) { return f.Connect(t), nil }}
	t.Cleanup(h.Close)
	return h, f
}

func kbd(t *testing.T, h *Host, name string, k *control.Keyboard) error {
	t.Helper()
	return h.Keyboard(context.Background(), &control.Message{Header: control.Header{Name: name, Keyboard: k}})
}

// TestKeyboardOnAndOff walks cbb keyboard (docs/reference/cli.md): on
// registers the keyboard with BlueZ, with the layout, rate and pastes it
// is given; pair makes it discoverable for 2 minutes; the status says so;
// the quick action switches to the next layout; off takes it off BlueZ and
// forgets the settings.
func TestKeyboardOnAndOff(t *testing.T) {
	h, f := keyboardHost(t)
	if st := h.KeyboardStatus(); st == nil || st.On || st.Problem != "" {
		t.Fatalf("before on: %+v", st)
	}
	if err := h.NextKeyboardLayout(); err == nil || !strings.Contains(err.Error(), "cbb keyboard on") {
		t.Errorf("the next layout while off: %v", err)
	}
	if err := kbd(t, h, "on", &control.Keyboard{Layout: "ru", Rate: 30, Pastes: true}); err != nil {
		t.Fatal(err)
	}
	if len(f.Objects()) == 0 {
		t.Fatal("nothing registered with BlueZ")
	}
	st := h.KeyboardStatus()
	if st == nil || !st.On || st.Layout != "ru" || st.Rate != 30 || !st.Pastes || st.Connected || st.Problem != "" {
		t.Fatalf("after on: %+v", st)
	}
	if got := h.Targets(); len(got) != 1 || got[0] != TargetKeyboard {
		t.Errorf("pastes go to %v", got)
	}
	before := time.Now()
	if err := kbd(t, h, "pair", nil); err != nil {
		t.Fatal(err)
	}
	st = h.KeyboardStatus()
	if until := time.UnixMilli(st.VisibleUntilMS); until.Before(before.Add(119*time.Second)) || until.After(time.Now().Add(2*time.Minute)) {
		t.Errorf("discoverable until %v", until)
	}
	if err := h.NextKeyboardLayout(); err != nil {
		t.Fatal(err)
	}
	if st := h.KeyboardStatus(); st.Layout != "us" {
		t.Errorf("after the next layout: %s", st.Layout)
	}
	// Turned on again, it keeps running, and on with no settings keeps
	// the ones it has.
	if err := kbd(t, h, "on", nil); err != nil {
		t.Fatal(err)
	}
	if st := h.KeyboardStatus(); !st.On || st.Rate != 30 {
		t.Errorf("on again: %+v", st)
	}
	if err := kbd(t, h, "off", nil); err != nil {
		t.Fatal(err)
	}
	if st := h.KeyboardStatus(); st.On || st.Pastes {
		t.Errorf("after off: %+v", st)
	}
	if got := h.Targets(); len(got) != 0 {
		t.Errorf("pastes still go to %v", got)
	}
	err := kbd(t, h, "type", nil)
	if err == nil || !strings.Contains(err.Error(), "cbb keyboard on") {
		t.Errorf("typing while off: %v", err)
	}
}

// What cbb keyboard refuses: a layout or a rate outside its range
// (docs/reference/cli.md: us or ru, 5 to 60 characters a second), a word
// it does not know, and anything on a system without the keyboard.
func TestKeyboardRefuses(t *testing.T) {
	h, _ := keyboardHost(t)
	for _, c := range []struct {
		name string
		k    *control.Keyboard
		want string
	}{
		{"on", &control.Keyboard{Layout: "dvorak"}, "us or ru"},
		{"on", &control.Keyboard{Rate: 4}, "5 to 60"},
		{"on", &control.Keyboard{Rate: 61}, "5 to 60"},
		{"dance", nil, "not \"dance\""},
	} {
		if err := kbd(t, h, c.name, c.k); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s %+v: %v", c.name, c.k, err)
		}
	}
	if st := h.KeyboardStatus(); st.On {
		t.Errorf("a refused on turned it on: %+v", st)
	}
	mac := &Host{Dir: t.TempDir(), OS: group.OSMacOS, Logf: t.Logf}
	if err := kbd(t, mac, "on", nil); !errors.Is(err, ErrKeyboardOS) {
		t.Errorf("on a Mac: %v", err)
	}
	if st := mac.KeyboardStatus(); st != nil {
		t.Errorf("a Mac's status: %+v", st)
	}
	if err := mac.NextKeyboardLayout(); err == nil {
		t.Error("the next layout on a Mac")
	}
}

// With Bluetooth off the keyboard does not run: on says so and the status
// keeps why; once Bluetooth is on it opens when asked.
func TestKeyboardBluetoothOff(t *testing.T) {
	h, f := keyboardHost(t)
	f.SetPowered(false)
	err := kbd(t, h, "on", nil)
	if err == nil || !strings.Contains(err.Error(), "does not run yet") {
		t.Fatalf("on with Bluetooth off: %v", err)
	}
	if st := h.KeyboardStatus(); !st.On || st.Problem == "" {
		t.Errorf("the status: %+v", st)
	}
	f.SetPowered(true)
	if err := kbd(t, h, "pair", nil); err != nil {
		t.Fatalf("pair once Bluetooth is on: %v", err)
	}
	if st := h.KeyboardStatus(); st.Problem != "" || st.VisibleUntilMS == 0 {
		t.Errorf("the status once it runs: %+v", st)
	}
}

// A remote paste goes to the keyboard's host when the user sends pastes
// there: a line break is Enter, refused unless allowed; a text the layout
// cannot type is refused with why.
func TestKeyboardPaste(t *testing.T) {
	h, _ := keyboardHost(t)
	if _, ok := h.Paste("x", true, false, func() bool { return true }); ok {
		t.Error("a paste went to the keyboard while it is off")
	}
	if err := kbd(t, h, "on", &control.Keyboard{Pastes: true}); err != nil {
		t.Fatal(err)
	}
	if r, ok := h.Paste("a\nb", false, false, func() bool { return true }); !ok || r.Status != Refused || !strings.Contains(r.Reason, "line break") {
		t.Errorf("a line break: %+v %v", r, ok)
	}
	if r, ok := h.Paste("\u043f\u0440\u0438", false, false, func() bool { return true }); !ok || r.Status != Refused || r.Reason == "" {
		t.Errorf("Cyrillic in the us layout: %+v %v", r, ok)
	}
}
