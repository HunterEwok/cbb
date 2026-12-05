// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !windows

package main

import (
	"os"
	"path/filepath"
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
