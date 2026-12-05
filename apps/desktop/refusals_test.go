// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// fakeNotes keeps what the tray would show.
type fakeNotes struct {
	mu      sync.Mutex
	sent    []string
	allow   []bool
	removed []string
}

func (f *fakeNotes) send(id, body string, allow bool, _ map[string]any) error {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.sent = append(f.sent, id+": "+body)
	f.allow = append(f.allow, allow)
	return nil
}

func (f *fakeNotes) remove(id string) {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.removed = append(f.removed, id)
}

// TestRefusalNotifications: a refusal is one notification, with Allow
// only where the tray turns the switch on; it goes once its notice is gone,
// and no other notice is a notification.
func TestRefusalNotifications(t *testing.T) {
	notes := &fakeNotes{}
	d := &Desk{tr: map[string]string{}, socket: filepath.Join(t.TempDir(), "none.sock"), notes: notes}
	paste := control.Notice{ID: "refused:paste_off:iPhone", Kind: "refused", Args: map[string]any{"why": "paste_off", "by": "iPhone"}}
	action := control.Notice{ID: "refused:action_off:iPhone", Kind: "refused", Args: map[string]any{"why": "action_off", "by": "iPhone"}}
	other := control.Notice{ID: "x", Kind: "removals_waiting"}
	d.notifyRefusals(&control.Status{Notices: []control.Notice{paste, other}})
	d.notifyRefusals(&control.Status{Notices: []control.Notice{paste, action, other}})
	if len(notes.sent) != 2 || !strings.Contains(notes.sent[0], "iPhone") || !notes.allow[0] || notes.allow[1] {
		t.Fatalf("sent %q, allow %v", notes.sent, notes.allow)
	}
	d.notifyRefusals(&control.Status{Notices: []control.Notice{action}})
	if !slices.Equal(notes.removed, []string{paste.ID}) || len(notes.sent) != 2 {
		t.Fatalf("removed %q, sent %q", notes.removed, notes.sent)
	}
}

// TestLift: Allow turns the refusal's switch on with cbb, keeping the
// other paste switches.
func TestLift(t *testing.T) {
	var ran [][]string
	old := adminRun
	adminRun = func(a []string, _ string, _ bool) error {
		ran = append(ran, a)
		return nil
	}
	defer func() { adminRun = old }()
	d := &Desk{tr: map[string]string{}, socket: filepath.Join(t.TempDir(), "none.sock")}
	d.status = &control.Status{Paste: &control.Paste{Console: true, NoLockCheck: true}}
	d.Lift("enter_off", "refused:enter_off:iPhone")
	d.Lift("hub_off", "refused:hub_off:iPhone")
	want := [][]string{
		{"paste-receive", "on", "-enter", "-console", "-no-lock-check"},
		{"global", "hub", "allow", "on"},
	}
	if len(ran) != 2 || !slices.Equal(ran[0], want[0]) || !slices.Equal(ran[1], want[1]) {
		t.Fatalf("ran %q", ran)
	}
}

// TestLiftEachSwitch: each refusal's Allow turns on its own switch and
// keeps the others (docs/apps.md, "Refusals"); a refusal no switch lifts
// opens the window, and turning remote paste off takes no other switch.
func TestLiftEachSwitch(t *testing.T) {
	var ran [][]string
	old := adminRun
	adminRun = func(a []string, _ string, _ bool) error {
		ran = append(ran, a)
		return nil
	}
	defer func() { adminRun = old }()
	d := &Desk{tr: map[string]string{}, socket: filepath.Join(t.TempDir(), "none.sock")}
	d.status = &control.Status{Paste: &control.Paste{Enter: true}}
	d.Lift("paste_off", "refused:paste_off:iPhone")
	d.Lift("console_off", "refused:console_off:iPhone")
	d.Lift("too_many", "refused:too_many:iPhone")
	d.SetPaste(false, true, true)
	want := [][]string{
		{"paste-receive", "on", "-enter"},
		{"paste-receive", "on", "-enter", "-console"},
		{"paste-receive", "off"},
	}
	if len(ran) != len(want) {
		t.Fatalf("ran %q", ran)
	}
	for i := range want {
		if !slices.Equal(ran[i], want[i]) {
			t.Fatalf("ran %q, want %q", ran, want)
		}
	}
}
