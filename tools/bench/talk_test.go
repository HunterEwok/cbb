// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build unix

package main

import (
	"errors"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"
)

// here is a device whose commands run on this computer: an ssh that goes
// nowhere stands in for the real one. It becomes the command itself, whichever
// shell this system has, so that stopping it leaves nothing that waits.
func here(t *testing.T) *Device {
	dir := t.TempDir()
	const ssh = "#!/bin/sh\nwhile [ \"$1\" != -- ]; do shift; done\nshift\neval \"exec $*\"\n"
	if err := os.WriteFile(filepath.Join(dir, "ssh"), []byte(ssh), 0o700); err != nil {
		t.Fatal(err)
	}
	t.Setenv("PATH", dir+string(os.PathListSeparator)+os.Getenv("PATH"))
	return &Device{Name: "here", OS: "linux", SSH: "here"}
}

// TestTalk goes through a command that asks as it goes.
func TestTalk(t *testing.T) {
	d := here(t)
	yes, no := regexp.MustCompile(`Really\? `), regexp.MustCompile(`never shown`)
	const asks = `printf 'One\nReally? '; read a; echo "you said $a"; [ "$a" = y ]`

	run, err := startTalk(t.Context(), d, asks)
	if err != nil {
		t.Fatal(err)
	}
	defer run.stop()
	if _, err := run.see(yes, time.Minute); err != nil {
		t.Fatal(err)
	}
	if run.next(yes) != nil {
		t.Error("the same question was found twice")
	}
	if run.ended() {
		t.Error("it ended before its answer")
	}
	if err := errors.Join(run.say("y"), run.end(time.Minute)); err != nil {
		t.Error(err)
	}
	if !strings.Contains(run.shown(), "you said y") {
		t.Errorf("shown = %q", run.shown())
	}
	// It ended well, so it refused nothing.
	if run.refuses("you said y", time.Minute) == nil {
		t.Error("a command that ended well counts as refused")
	}

	bad, err := startTalk(t.Context(), d, asks)
	if err != nil {
		t.Fatal(err)
	}
	defer bad.stop()
	if err := bad.say("n"); err != nil {
		t.Fatal(err)
	}
	if err := bad.refuses("You said N", time.Minute); err != nil {
		t.Error(err)
	}
	if bad.refuses("something else", time.Minute) == nil {
		t.Error("a refusal without its words counts")
	}
	if bad.end(time.Minute) == nil {
		t.Error("a command that failed counts as ended well")
	}
	if _, err := bad.see(no, time.Minute); err == nil || !strings.Contains(err.Error(), "before it showed") {
		t.Errorf("waiting for what an ended command never showed: %v", err)
	}

	// Once the other end failed, nothing more comes here.
	long, err := startTalk(t.Context(), d, "exec sleep 600")
	if err != nil {
		t.Fatal(err)
	}
	var re *RunError
	if _, err := long.see(no, time.Minute, bad); !errors.As(err, &re) || !strings.Contains(re.Output, "you said n") {
		t.Errorf("the other end failed: %v", err)
	}
	long.stop()
	if !long.ended() {
		t.Error("it runs after stop")
	}
}
