// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux || freebsd

package desktop

import (
	"context"
	"errors"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/connector"
)

// TestWaylandPaste pastes and types into foot, a Wayland terminal that
// writes what it gets to a file, under a compositor with virtual keyboards
// such as a headless sway. It runs only when CBB_TEST_WAYLAND is set and
// foot is installed.
func TestWaylandPaste(t *testing.T) {
	if os.Getenv("CBB_TEST_WAYLAND") == "" {
		t.Skip("set CBB_TEST_WAYLAND in a session with a compositor with virtual keyboards and foot")
	}
	if _, err := exec.LookPath("foot"); err != nil {
		if os.Getenv("CI") != "" {
			t.Fatal("foot is not installed")
		}
		t.Skip("foot is not installed")
	}
	w, err := OpenWayland(t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = w.Close() }()
	if w.Target() != "desktop" {
		t.Fatalf("Target = %q: the compositor has no virtual keyboards", w.Target())
	}
	out := filepath.Join(t.TempDir(), "out")
	// A pipe: the read of it waits for the shell in foot to start.
	if err := syscall.Mkfifo(out+".ready", 0o600); err != nil {
		t.Fatal(err)
	}
	foot := exec.Command("foot", "sh", "-c", `stty -echo; echo ready >"$1.ready"; exec cat >"$1"`, "sh", out)
	foot.Env = append(os.Environ(), "LC_ALL=C.UTF-8")
	if err := foot.Start(); err != nil {
		t.Fatal(err)
	}
	defer func() { _ = foot.Process.Kill(); _ = foot.Wait() }()
	if _, err := os.ReadFile(out + ".ready"); err != nil {
		t.Fatal(err)
	}
	// The test's session is none that logind knows: the paste goes in as
	// on a device whose user allowed that.
	ctx := connector.WithoutLockCheck(context.Background(), true)
	// The window takes the focus when the compositor gets to it, which a
	// loaded machine may take seconds for: type a line until foot has it,
	// and check only what comes after.
	start := 0
	for i := 0; ; i++ {
		if i == 20 {
			t.Fatal("foot never got the keys: its window did not take the focus")
		}
		if err := w.Inject(ctx, "focus", "type", true, false); err != nil {
			t.Fatal(err)
		}
		time.Sleep(250 * time.Millisecond)
		if got, _ := os.ReadFile(out); strings.HasSuffix(string(got), "focus\n") {
			start = len(got)
			break
		}
	}

	if err := w.Write("there before", false); err != nil {
		t.Fatal(err)
	}
	if err := w.Inject(ctx, "pasted é αβγ€", "paste", true, false); err != nil {
		t.Fatal(err)
	}
	if it, ok, _ := w.Current(); !ok || it.Text != "there before" {
		t.Errorf("the clipboard after a paste holds %+v, %v", it, ok)
	}
	// More different characters than one keymap holds.
	var long strings.Builder
	for r := rune(0x4e00); r < 0x4e00+keysPerMap+50; r++ {
		long.WriteRune(r)
	}
	if err := w.Inject(ctx, "typed Text: é αβγ€ & ~|\tend "+long.String(), "type", true, false); err != nil {
		t.Fatal(err)
	}
	if err := w.Inject(ctx, "a secret", "paste", true, true); err != nil {
		t.Fatal(err)
	}
	// Images and files go in through the clipboard the same way: here a
	// text stands in for them.
	if err := w.InjectMedia(ctx, func() error { return w.Write("as media", false) }, true); err != nil {
		t.Fatal(err)
	}
	if err := w.InjectMedia(ctx, func() error { return errors.New("no media") }, true); err == nil {
		t.Error("pasted media it could not write")
	}
	var r *connector.Refusal
	if err := w.Inject(ctx, "x", "drag", false, false); !errors.As(err, &r) {
		t.Errorf("a way of pasting the desktop does not have: %v", err)
	}
	want := "pasted é αβγ€\ntyped Text: é αβγ€ & ~|\tend " + long.String() + "\na secret\nas media\n"
	var got []byte
	for range 50 {
		if got, _ = os.ReadFile(out); len(got) >= start && string(got[start:]) == want {
			break
		}
		time.Sleep(100 * time.Millisecond)
	}
	if len(got) >= start {
		got = got[start:]
	}
	if string(got) != want {
		t.Errorf("foot got %q, want %q", got, want)
	}
}

// TestWaylandPasteRefuses: with a session whose lock state is unknown and
// no leave from the user to paste anyway, a paste is refused, as is one
// on a compositor with no virtual keyboard and no uinput keys to press,
// whose desktop is then no paste target (docs/design.md, "Remote paste").
func TestWaylandPasteRefuses(t *testing.T) {
	if os.Getenv("CBB_TEST_WAYLAND") == "" {
		t.Skip("set CBB_TEST_WAYLAND in a session with a compositor with virtual keyboards")
	}
	w, err := OpenWayland(t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = w.Close() }()
	var r *connector.Refusal
	ctx := context.Background()
	if err := w.Inject(ctx, "x", "paste", false, false); !errors.As(err, &r) {
		t.Errorf("a paste with the lock state unknown: %v", err)
	}
	if err := w.InjectMedia(ctx, func() error { return nil }, false); !errors.As(err, &r) {
		t.Errorf("media with the lock state unknown: %v", err)
	}
	w.vkm, w.kb = 0, nil
	if got := w.Target(); got != "" {
		t.Errorf("Target without keys = %q", got)
	}
	ctx = connector.WithoutLockCheck(ctx, true)
	if err := w.Inject(ctx, "x", "paste", false, false); !errors.As(err, &r) {
		t.Errorf("a paste without keys: %v", err)
	}
	if err := w.InjectMedia(ctx, func() error { return nil }, false); !errors.As(err, &r) {
		t.Errorf("media without keys: %v", err)
	}
}
