// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/wailsapp/wails/v3/pkg/application"
)

// items lists a menu's entries: a label, "-" for a separator; a checkbox
// shows [x] or [ ], a disabled entry ends in "(off)" and a submenu lists
// its own entries after ">".
func items(m *application.Menu) []string {
	var out []string
	for i := 0; ; i++ {
		it := m.ItemAt(i)
		if it == nil {
			return out
		}
		switch {
		case it.IsSeparator():
			out = append(out, "-")
			continue
		case it.IsCheckbox() && it.Checked():
			out = append(out, "[x] "+it.Label())
		case it.IsCheckbox():
			out = append(out, "[ ] "+it.Label())
		case it.IsSubmenu():
			out = append(out, it.Label()+" > "+strings.Join(items(it.GetSubmenu()), " | "))
		default:
			out = append(out, it.Label())
		}
		if !it.Enabled() {
			out[len(out)-1] += " (off)"
		}
	}
}

// The tray's menu (docs/apps.md, "The tray app"): the devices online, Sync
// with the times to turn it off for, Internet, Open CBB, Settings, an
// update when there is one, and Quit.
func TestTrayMenu(t *testing.T) {
	d := &Desk{tr: map[string]string{}}
	devices := []control.Device{{ID: "a", Self: true}, {ID: "b", Online: true}, {ID: "c"}}
	group := func(mode string) *control.Status { return &control.Status{Group: "g", Mode: mode} }
	off := "Turn sync off > For 15 minutes | For an hour | For 8 hours | Until I turn it on"
	for _, c := range []struct {
		name string
		s    State
		want []string
	}{
		{"no service", State{Problem: "no answer"}, []string{
			"The service does not answer (off)", "-", "Open CBB", "Settings", "-", "Quit"}},
		{"no group", State{Status: &control.Status{}}, []string{
			"This computer is in no group yet (off)", "-", "Open CBB", "Settings", "-", "Quit"}},
		{"sync on", State{Status: group("shared"), Devices: devices}, []string{
			"2 of 3 online (off)", "-", "[x] Sync", off, "[ ] Internet", "-", "Open CBB", "Settings", "-", "Quit"}},
		// Sync over the internet works only while sync is on (docs/design.md,
		// "Sync on and off"), so with sync off it cannot be turned on.
		{"sync off", State{Status: group("own"), Devices: devices}, []string{
			"2 of 3 online (off)", "-", "[ ] Sync", "[ ] Internet (off)", "-", "Open CBB", "Settings", "-", "Quit"}},
		// Nothing syncs in a closed group, whatever the switch was.
		{"closed group", State{Status: &control.Status{Group: "g", Mode: "shared", Why: []control.WhyReason{{Code: "group_closed"}}}, Devices: devices}, []string{
			"2 of 3 online (off)", "-", "[ ] The group was closed. (off)", "[ ] Internet (off)", "-", "Open CBB", "Settings", "-", "Quit"}},
		{"away, busy, with a message", State{Status: &control.Status{Group: "g", Mode: "shared", Away: &control.Away{On: true}}, Devices: devices, Busy: true, Message: "Saved."}, []string{
			"2 of 3 online (off)", "Saved. (off)", "-", "[x] Sync (off)",
			"Turn sync off > For 15 minutes (off) | For an hour (off) | For 8 hours (off) | Until I turn it on (off)",
			"[x] Internet (off)", "-", "Open CBB", "Settings", "-", "Quit"}},
		{"away off", State{Status: &control.Status{Group: "g", Mode: "shared", Away: &control.Away{}}, Devices: devices}, []string{
			"2 of 3 online (off)", "-", "[x] Sync", off, "[ ] Internet", "-", "Open CBB", "Settings", "-", "Quit"}},
		// A removed device is in no group any more: no switches.
		{"removed", State{Status: &control.Status{Why: []control.WhyReason{{Code: "removed"}}}}, []string{
			"This computer is in no group yet (off)", "-", "Open CBB", "Settings", "-", "Quit"}},
		{"update", State{Status: &control.Status{Group: "g", Mode: "own", Update: "0.6.4"}, Devices: devices}, []string{
			"2 of 3 online (off)", "-", "[ ] Sync", "[ ] Internet (off)", "-", "Open CBB", "Settings", "Update to 0.6.4", "-", "Quit"}},
		// While another action runs the update waits, but a package
		// manager's command only opens the window, which shows it.
		{"update by a package manager", State{Problem: "", Status: &control.Status{Update: "0.6.4", UpdateCommand: "apt upgrade cbb"}, Busy: true}, []string{
			"This computer is in no group yet (off)", "-", "Open CBB", "Settings", "Update to 0.6.4", "-", "Quit"}},
		{"update while busy", State{Status: &control.Status{Update: "0.6.4"}, Busy: true}, []string{
			"This computer is in no group yet (off)", "-", "Open CBB", "Settings", "Update to 0.6.4 (off)", "-", "Quit"}},
	} {
		if got := items(d.trayMenu(c.s)); strings.Join(got, "\n") != strings.Join(c.want, "\n") {
			t.Errorf("%s:\n got %q\nwant %q", c.name, got, c.want)
		}
	}
	// Sync off for a time says until when, in the local time.
	until := time.Date(2026, 12, 5, 17, 45, 0, 0, time.Local).UnixMilli()
	s := State{Status: &control.Status{Group: "g", Mode: "own", SyncUntilMS: until}, Devices: devices}
	if got := items(d.trayMenu(s)); len(got) < 3 || got[2] != "[ ] Sync off until 17:45" {
		t.Errorf("sync off for a time: %q", got)
	}
	// The menu is in the user's language.
	d.tr = map[string]string{"Quit": "Q", "%d of %d online": "%d/%d"}
	if got := items(d.trayMenu(State{Status: group("shared"), Devices: devices})); got[0] != "2/3 (off)" || got[len(got)-1] != "Q" {
		t.Errorf("translated: %q", got)
	}
}
