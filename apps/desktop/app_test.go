// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"runtime"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/wailsapp/wails/v3/pkg/application"
)

// The tray follows the service: its glyph changes with where the group
// stands (trayState; docs/apps.md, "The tray app"). The Wails app is not
// run, so its window cannot show: opening it from the tray is only asked
// for here, and what the window then asks for is checked.
func TestTrayFollowsTheService(t *testing.T) {
	svc := newFakeService(t)
	app := application.New(application.Options{Name: "CBB test"})
	d := &Desk{tr: map[string]string{}, socket: svc.path, app: app}
	d.window = app.Window.NewWithOptions(application.WebviewWindowOptions{Name: "main", Hidden: true})
	d.tray = app.SystemTray.New()
	d.refresh()
	d.updateTray()
	if want := trayState(d.snapshot()); d.trayState != want || want != "tray-online" {
		t.Errorf("in a group with devices online: the tray shows %q, want %q", d.trayState, want)
	}
	svc.mu.Lock()
	svc.status = control.Status{}
	svc.mu.Unlock()
	d.refresh()
	d.updateTray()
	if d.trayState != "tray" {
		t.Errorf("in no group: the tray shows %q", d.trayState)
	}
	// Settings in the tray opens the window on its settings, once.
	d.openIfNoGroup()
	d.openFor("settings")
	if a := d.TakeAsk(); a != "settings" {
		t.Errorf("the window was asked for %q", a)
	}
	if a := d.TakeAsk(); a != "" {
		t.Errorf("asked twice: %q", a)
	}
}

// The app around the desk: the window starts hidden, named main, and the
// tray item shows where the group stands; on Linux the tray is named CBB,
// which Wails takes from the label the tray has when it starts. One
// running copy (the single-instance lock) needs the session bus, so it is
// left out here.
func TestNewApp(t *testing.T) {
	svc := newFakeService(t)
	d := &Desk{tr: map[string]string{}, socket: svc.path}
	d.refresh()
	app := newApp(d, nil)
	if app == nil || d.app != app || d.window == nil || d.tray == nil || d.notes == nil {
		t.Fatalf("the desk is not wired: app %v, window %v, tray %v", d.app, d.window, d.tray)
	}
	if d.window.Name() != "main" || d.window.IsVisible() {
		t.Errorf("the window %q starts visible: %v", d.window.Name(), d.window.IsVisible())
	}
	if want := trayState(d.snapshot()); d.trayState != want {
		t.Errorf("the tray shows %q, want %q", d.trayState, want)
	}
	if runtime.GOOS == "linux" && d.tray.Label() != "CBB" {
		t.Errorf("the tray's label is %q", d.tray.Label())
	}
}
