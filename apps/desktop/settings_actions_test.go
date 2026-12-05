// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// adminRuns replaces the administrator's cbb for one test and returns
// what each run asked for, as "args|input".
func adminRuns(t *testing.T) *[]string {
	t.Helper()
	var runs []string
	old := adminRun
	adminRun = func(args []string, input string, _ bool) error {
		runs = append(runs, strings.Join(args, " ")+"|"+input)
		return nil
	}
	t.Cleanup(func() { adminRun = old })
	return &runs
}

// Sync away from home is turned on with cbb global on, which asks first
// about where the keys are kept, so the window's yes goes with it; off is
// cbb global off (docs/reference/cli.md).
func TestDeskSetAway(t *testing.T) {
	runs := adminRuns(t)
	d := &Desk{tr: map[string]string{}, socket: filepath.Join(t.TempDir(), "none.sock")}
	d.SetAway(true)
	if d.message != "Sync away from home is on." {
		t.Errorf("on: the window says %q", d.message)
	}
	d.SetAway(false)
	if d.message != "Sync away from home is off." {
		t.Errorf("off: the window says %q", d.message)
	}
	if want := []string{"global on|yes\n", "global off|"}; strings.Join(*runs, ";") != strings.Join(want, ";") {
		t.Errorf("ran %q, want %q", *runs, want)
	}
}

// This computer's own sync goes over the control socket with no rights
// (docs/design.md, "Sync on and off"); another device's is a signed
// command, cbb sync -on DEVICE on|off, as the administrator.
func TestDeskSetSync(t *testing.T) {
	svc := newFakeService(t)
	runs := adminRuns(t)
	d := &Desk{tr: map[string]string{}, socket: svc.path}
	d.SetSync("", false, 15*60*1000)
	svc.mu.Lock()
	h := svc.sync
	svc.mu.Unlock()
	if h.Op != control.OpSync || h.On == nil || *h.On || h.ForMS != 15*60*1000 {
		t.Errorf("off for 15 minutes: the service heard %+v", h)
	}
	if !strings.Contains(d.message, "the clipboard is this computer's own") {
		t.Errorf("off: the window says %q", d.message)
	}
	if st := d.snapshot(); st.Status == nil || st.Status.Mode != "own" {
		t.Errorf("the window did not read the service again: %+v", st.Status)
	}
	d.SetSync("", true, 0)
	svc.mu.Lock()
	h = svc.sync
	svc.mu.Unlock()
	if h.On == nil || !*h.On || h.ForMS != 0 {
		t.Errorf("on: the service heard %+v", h)
	}
	if !strings.Contains(d.message, "copies go to the group and come from it") {
		t.Errorf("on: the window says %q", d.message)
	}
	if len(*runs) != 0 {
		t.Errorf("this computer's sync ran cbb as the administrator: %q", *runs)
	}
	d.SetSync("mac", false, 0)
	d.SetSync("mac", true, 0)
	if want := "sync -on mac off|;sync -on mac on|"; strings.Join(*runs, ";") != want {
		t.Errorf("another device: ran %q, want %q", *runs, want)
	}
	if d.message != "Sync is set." {
		t.Errorf("another device: the window says %q", d.message)
	}
}

// A refused request on the socket says why, and turns nothing.
func TestDeskSetSyncNoService(t *testing.T) {
	off := false
	d := &Desk{tr: map[string]string{}, socket: filepath.Join(t.TempDir(), "none.sock")}
	d.settings.Details = &off
	d.SetSync("", false, 0)
	if d.message != "The CBB service is not running on this computer." {
		t.Errorf("the window says %q", d.message)
	}
}

// Another device is muted with cbb mute -on DEVICE, for a time as -for
// with a unit (docs/reference/cli.md); this computer on the socket.
func TestDeskMute(t *testing.T) {
	svc := newFakeService(t)
	runs := adminRuns(t)
	d := &Desk{tr: map[string]string{}, socket: svc.path, status: &control.Status{Device: "self", Group: "cbb-7f3a"}}
	d.Mute("mac", 0)
	d.Mute("mac", 3600000)
	if want := "mute -on mac|;mute -on mac -for 3600000ms|"; strings.Join(*runs, ";") != want {
		t.Errorf("ran %q, want %q", *runs, want)
	}
	if d.message != "It is muted: its copies do not reach the group." {
		t.Errorf("the window says %q", d.message)
	}
	*runs = nil
	d.Mute("self", 60000)
	if got := svc.requests(); len(got) != 1 || got[0].Op != control.OpMute || got[0].Device != "self" || got[0].ForMS != 60000 {
		t.Errorf("this computer: the service heard %+v", got)
	}
	if len(*runs) != 0 {
		t.Errorf("this computer ran cbb as the administrator: %q", *runs)
	}
}

// Each refusal names the device that asked and says what was refused,
// in its own sentence; one the app does not know still names the device.
func TestRefusalText(t *testing.T) {
	d := &Desk{tr: map[string]string{}}
	seen := map[string]string{}
	for why, words := range map[string]string{
		"paste_off":          "remote paste is off",
		"enter_off":          "Enter or line breaks",
		"console_off":        "pasting into consoles is off",
		"app_closed":         "the CBB app was closed",
		"hub_off":            "make this computer a hub",
		"action_off":         "sudo cbb action enable",
		"action_key_in_file": "keys are in hardware",
		"something new":      "refused a command from",
	} {
		got := d.refusalText(control.Notice{Args: map[string]any{"by": "MacBook", "why": why}})
		if !strings.Contains(got, "MacBook") || !strings.Contains(got, words) {
			t.Errorf("%s: %q", why, got)
		}
		if other, ok := seen[got]; ok {
			t.Errorf("%s and %s say the same: %q", why, other, got)
		}
		seen[got] = why
	}
	// The translation is used where there is one.
	d.tr = map[string]string{"This computer refused a command from %s.": "X: %s."}
	if got := d.refusalText(control.Notice{Args: map[string]any{"by": "Mac"}}); got != "X: Mac." {
		t.Errorf("translated: %q", got)
	}
}

// Starting with each sign-in follows the XDG Autostart specification: the
// system's entry starts the app, and the user's own entry of the same
// name with Hidden=true turns that off; turning it on again removes only
// such an entry, never one the user wrote.
func TestAtLogin(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("XDG_CONFIG_HOME", dir)
	entry := filepath.Join(dir, "autostart", "cbb-tray.desktop")
	if !atLogin() {
		t.Fatal("off with no entry of the user's")
	}
	if err := setAtLogin(false); err != nil {
		t.Fatal(err)
	}
	if atLogin() {
		t.Fatal("on after it was turned off")
	}
	if data, err := os.ReadFile(entry); err != nil || !strings.Contains(string(data), "\nHidden=true\n") || !strings.HasPrefix(string(data), "[Desktop Entry]\n") {
		t.Fatalf("the entry: %q, %v", data, err)
	}
	if err := setAtLogin(true); err != nil {
		t.Fatal(err)
	}
	if _, err := os.Stat(entry); !errors.Is(err, fs.ErrNotExist) || !atLogin() {
		t.Fatalf("the entry stays after on: %v", err)
	}
	if err := setAtLogin(true); err != nil {
		t.Fatalf("on twice: %v", err)
	}
	// An entry the user wrote stays, and the window says why.
	mine := "[Desktop Entry]\nType=Application\nName=Mine\nHidden=true\nX-Note=keep\n"
	if err := os.WriteFile(entry, []byte(mine), 0o644); err != nil {
		t.Fatal(err)
	}
	if atLogin() {
		t.Error("the user's hidden entry does not count")
	}
	d := &Desk{tr: map[string]string{}}
	off := false
	d.settings.Details = &off
	if err := d.SetAtLogin(true); err == nil {
		t.Error("the user's own entry was taken as the app's")
	}
	if data, _ := os.ReadFile(entry); string(data) != mine {
		t.Errorf("the user's entry changed: %q", data)
	}
	// An entry that does not hide the app leaves it on.
	if err := os.WriteFile(entry, []byte("[Desktop Entry]\nType=Application\nHidden=false\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if !atLogin() {
		t.Error("Hidden=false taken as off")
	}
}

// The window's choices live in <UserConfigDir>/cbb/desktop.json (docs/apps.md,
// "The tray app"): a new desk reads them and speaks the language picked
// there; with no file it starts with the system appearance and tiles.
func TestNewDeskReadsSettings(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("XDG_CONFIG_HOME", dir)
	t.Setenv("LANGUAGE", "")
	t.Setenv("LC_ALL", "")
	t.Setenv("LC_MESSAGES", "")
	t.Setenv("LANG", "C")
	d := NewDesk()
	if d.settings.Appearance != "system" || d.settings.Layout != "tiles" || d.lang != "en" {
		t.Errorf("defaults: %+v, %s", d.settings, d.lang)
	}
	if d.settingsPath != filepath.Join(dir, "cbb", "desktop.json") {
		t.Errorf("settings at %s", d.settingsPath)
	}
	if err := os.MkdirAll(filepath.Dir(d.settingsPath), 0o700); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(d.settingsPath, []byte(`{"theme":"t","appearance":"dark","layout":"orbit","lang":"ru","advanced":true}`), 0o600); err != nil {
		t.Fatal(err)
	}
	d = NewDesk()
	if d.settings.Appearance != "dark" || d.settings.Layout != "orbit" || !d.settings.Advanced || d.lang != "ru" {
		t.Errorf("read: %+v, %s", d.settings, d.lang)
	}
	if d.T("Quit") == "Quit" {
		t.Error("no Russian after ru was picked")
	}
	// A file that does not read leaves the defaults.
	if err := os.WriteFile(d.settingsPath, []byte(`{"layout":`), 0o600); err != nil {
		t.Fatal(err)
	}
	if d = NewDesk(); d.settings.Layout != "tiles" {
		t.Errorf("a broken file: %+v", d.settings)
	}
	// A language the app does not speak falls back to the system's.
	if got := pickLang("xx"); got != "en" {
		t.Errorf("pickLang(xx) = %s", got)
	}
	if got := translations("xx"); len(got) != 0 {
		t.Errorf("translations of a language the app lacks: %d", len(got))
	}
	// With no configuration folder nothing is saved, and the window says so.
	d = &Desk{tr: map[string]string{}}
	if err := d.SaveSettings(Settings{Layout: "list"}); err == nil {
		t.Error("saved with no configuration folder")
	}
}
