// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !windows

package main

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// Where the user's autostart folder cannot be found or written, the app
// still starts with each sign-in, as the system's entry says, and turning
// that off fails rather than doing nothing; the window's switch works.
func TestAtLoginWithoutAFolder(t *testing.T) {
	t.Setenv("XDG_CONFIG_HOME", "")
	t.Setenv("HOME", "")
	if !atLogin() {
		t.Error("off without a home folder")
	}
	if err := setAtLogin(false); err == nil {
		t.Error("turned off without a home folder")
	}

	file := filepath.Join(t.TempDir(), "file")
	os.WriteFile(file, nil, 0o600)
	t.Setenv("XDG_CONFIG_HOME", file)
	if err := setAtLogin(false); err == nil {
		t.Error("an entry written under a file")
	}

	dir := t.TempDir()
	t.Setenv("XDG_CONFIG_HOME", dir)
	if err := os.MkdirAll(filepath.Join(dir, "autostart", autostartName), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := setAtLogin(true); err == nil {
		t.Error("an entry that is a folder was taken as none")
	}

	t.Setenv("XDG_CONFIG_HOME", t.TempDir())
	d := &Desk{tr: map[string]string{}}
	if err := d.SetAtLogin(false); err != nil || atLogin() {
		t.Fatalf("the window's switch: %v, %v", err, atLogin())
	}
	if err := d.SetAtLogin(true); err != nil || !atLogin() {
		t.Fatalf("on again: %v, %v", err, atLogin())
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
