// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

// pkexec gets each argument as it is, with CBB_DEBUG through env.
func TestPkexecArgs(t *testing.T) {
	got := pkexecArgs("/usr/local/bin/cbb", []string{"rename", "ab12", "Bob's $(x)"}, true)
	want := []string{"/usr/bin/env", "CBB_DEBUG=1", "/usr/local/bin/cbb", "rename", "ab12", "Bob's $(x)"}
	if !slices.Equal(got, want) {
		t.Errorf("pkexecArgs = %q, want %q", got, want)
	}
	if got := pkexecArgs("/usr/local/bin/cbb", []string{"remove", "x"}, false); got[0] != "/usr/local/bin/cbb" {
		t.Errorf("without details: %q", got)
	}
}

// pkexec runs cbb only from a place that root owns and no one else may change.
func TestRootOnly(t *testing.T) {
	if !rootOnly("/bin/sh") && !rootOnly("/usr/bin/env") {
		t.Error("neither /bin/sh nor /usr/bin/env counts as root's")
	}
	mine := filepath.Join(t.TempDir(), "cbb")
	if err := os.WriteFile(mine, []byte("#!/bin/sh\n"), 0o755); err != nil {
		t.Fatal(err)
	}
	if os.Geteuid() != 0 && rootOnly(mine) {
		t.Error("a file of the user's own counts as root's")
	}
	if rootOnly("/tmp") || rootOnly("/nonexistent/cbb") {
		t.Error("a directory or a missing file counts")
	}
}

// Without a cbb that root owns in its places, nothing is run as root: the
// tray says what to do instead.
func TestRunAdminWithoutRootsCbb(t *testing.T) {
	// A folder anyone may change, so the file counts as no one's but the
	// user's even when the test runs as root.
	dir := t.TempDir()
	if err := os.Chmod(dir, 0o777); err != nil {
		t.Fatal(err)
	}
	mine := filepath.Join(dir, "cbb")
	if err := os.WriteFile(mine, []byte("#!/bin/sh\nexit 0\n"), 0o755); err != nil {
		t.Fatal(err)
	}
	saved := cbbPlaces
	t.Cleanup(func() { cbbPlaces = saved })
	cbbPlaces = []string{mine, "/nonexistent/cbb"}
	if p := cbbPath(); p != "" {
		t.Fatalf("cbbPath = %q, want none", p)
	}
	err := runAdmin([]string{"remove", "ab12"}, "", false)
	var ae *adminError
	if !errors.As(err, &ae) || !strings.Contains(ae.detail, "sudo cbb remove ab12") || !strings.Contains(ae.detail, mine) {
		t.Fatalf("runAdmin = %#v", err)
	}
	cbbPlaces = []string{"/nonexistent/cbb", "/bin/sh"}
	if !rootOnly("/bin/sh") {
		return
	}
	if p := cbbPath(); p != "/bin/sh" {
		t.Errorf("cbbPath = %q, want the place root owns", p)
	}
}

// TestRunAsUser: cbb run as the user; its exit codes say a cancelled
// prompt and an action only the administrator may take, and its last line
// is the error.
func TestRunAsUser(t *testing.T) {
	fake := func(script string) string {
		p := filepath.Join(t.TempDir(), "cbb")
		if err := os.WriteFile(p, []byte("#!/bin/sh\n"+script+"\n"), 0o755); err != nil {
			t.Fatal(err)
		}
		return p
	}
	if err := runAsUser(fake(`[ "$1 $2 $CBB_DEBUG" = "remove ab12 1" ] && read l && [ "$l" = yes ]`), []string{"remove", "ab12"}, "yes\n", true); err != nil {
		t.Fatalf("a run that succeeds: %v", err)
	}
	if err := runAsUser(fake("exit 75"), nil, "", false); !errors.Is(err, errCancelled) {
		t.Fatalf("a cancelled prompt: %v", err)
	}
	if err := runAsUser(fake("exit 77"), nil, "", false); !errors.Is(err, errNeedsAdmin) {
		t.Fatalf("an action for the administrator: %v", err)
	}
	if err := runAsUser(fake("exit 79"), nil, "", false); !errors.Is(err, errNeedsFile) {
		t.Errorf("exit 79: %v", err)
	}
	if err := runAsUser(fake("exit 78"), nil, "", false); !errors.Is(err, errKeysGone) {
		t.Fatalf("a group that cannot be closed: %v", err)
	}
	var ae *adminError
	if err := runAsUser(fake(`echo "cbb: no device \"x\" in the group" >&2; exit 1`), nil, "", false); !errors.As(err, &ae) || ae.msg != `no device "x" in the group` {
		t.Fatalf("a failure: %v", err)
	}
	if err := runAsUser("", nil, "", false); !errors.Is(err, errNeedsAdmin) {
		t.Fatalf("no cbb: %v", err)
	}
	if !needsRoot([]string{"update"}) || !needsRoot([]string{"pair", "-app", "f"}) || needsRoot([]string{"pair", "-qr"}) || needsRoot(nil) {
		t.Fatal("needsRoot")
	}
}

// pkexec comes from the system's folders, never from PATH.
func TestPkexecFromTheSystem(t *testing.T) {
	dir := t.TempDir()
	fake := filepath.Join(dir, "pkexec")
	if err := os.WriteFile(fake, []byte("#!/bin/sh\n"), 0o755); err != nil {
		t.Fatal(err)
	}
	t.Setenv("PATH", dir)
	if p, err := pkexecPath([]string{filepath.Join(dir, "none"), "/nonexistent/pkexec"}); err == nil {
		t.Fatalf("found %s on PATH", p)
	}
	if p, err := pkexecPath([]string{"/nonexistent/pkexec", fake}); err != nil || p != fake {
		t.Fatalf("%q, %v", p, err)
	}
	if pkexecPlaces[0] != "/usr/bin/pkexec" {
		t.Errorf("places %v", pkexecPlaces)
	}
}

// With cbb nowhere the installer puts it as root's, an action asks for
// nothing and says how to go on: install again, or sudo in a terminal
// (docs/apps.md, "Privilege confirmation").
func TestRunConfirmedWithoutCbb(t *testing.T) {
	old := cbbPlaces
	cbbPlaces = []string{filepath.Join(t.TempDir(), "cbb")}
	t.Cleanup(func() { cbbPlaces = old })
	err := runConfirmed([]string{"remove", "mac"}, "", false)
	var e *adminError
	if !errors.As(err, &e) || !strings.Contains(e.Error(), "install it again") || !strings.Contains(e.detail, "sudo cbb remove mac") {
		t.Fatalf("got %v", err)
	}
	// update needs root at once, and says the same.
	if err := runConfirmed([]string{"update"}, "", false); !errors.As(err, &e) || !strings.Contains(e.detail, "sudo cbb update") {
		t.Fatalf("update: %v", err)
	}
}

// The cbb the window runs speaks the window's language (CBB_LANG), as the
// user and through pkexec, which clears the environment.
func TestCbbSpeaksTheWindowsLanguage(t *testing.T) {
	before, _ := cbbLang.Load().(string)
	defer cbbLang.Store(before)
	cbbLang.Store("")
	if got := pkexecArgs("/usr/local/bin/cbb", nil, false); got[0] != "/usr/local/bin/cbb" {
		t.Fatalf("a language before the window has one: %q", got)
	}
	cbbLang.Store("ru")
	got := pkexecArgs("/usr/local/bin/cbb", []string{"remove", "x"}, false)
	if want := []string{"/usr/bin/env", "CBB_LANG=ru", "/usr/local/bin/cbb", "remove", "x"}; !slices.Equal(got, want) {
		t.Errorf("pkexecArgs = %q, want %q", got, want)
	}
	p := filepath.Join(t.TempDir(), "cbb")
	if err := os.WriteFile(p, []byte("#!/bin/sh\n[ \"$CBB_LANG\" = ru ]\n"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := runAsUser(p, nil, "", false); err != nil {
		t.Fatalf("cbb did not hear the language: %v", err)
	}
}
