// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package uinput

import (
	"os"
	"path/filepath"
	"strconv"
	"testing"

	"github.com/HunterEwok/cbb/internal/lockcheck"
)

// TestAllowedBySession checks each rule of Allowed against what logind
// tells of the session on seat0, through a loginctl of the test's: the
// keys go only to its user, in a graphical user session, unlocked.
func TestAllowedBySession(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("PATH", dir)
	const uid = 1000
	me := strconv.Itoa(uid)
	logind := func(session string) {
		t.Helper()
		script := "#!/bin/sh\ncase \"$1\" in\nshow-seat) echo c1 ;;\nshow-session) printf '" + session + "' ;;\nesac\n"
		if err := os.WriteFile(filepath.Join(dir, "loginctl"), []byte(script), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	allowed := ""
	if name := lockcheck.Locker(true); name != "" {
		allowed = "the screen is locked (" + name + " runs)"
	}
	for _, c := range []struct{ name, session, want string }{
		{"a login screen", `Class=greeter\nUser=` + me + `\nType=wayland\nLockedHint=no\n`, "the login screen is showing"},
		{"another user", `Class=user\nUser=1001\nType=wayland\nLockedHint=no\n`, "the keys go only to the user of the session on the screen"},
		{"a text console", `Class=user\nUser=` + me + `\nType=tty\nLockedHint=no\n`, "the session on the screen is not graphical"},
		{"a locked session", `Class=user\nUser=` + me + `\nType=x11\nLockedHint=yes\n`, "the session is locked"},
		{"the user's own session", `Class=user-early\nUser=` + me + `\nType=wayland\nLockedHint=no\n`, allowed},
	} {
		logind(c.session)
		if got := Allowed(uid); got != c.want {
			t.Errorf("%s: %q, want %q", c.name, got, c.want)
		}
	}
}
