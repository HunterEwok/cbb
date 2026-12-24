// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// TestJoinInvite: Join with an invitation runs cbb pair -invite - -app FILE
// as the administrator (docs/apps.md, "The tray app"), with the invitation
// and then the yes to sync over the internet on standard input
// (docs/reference/cli.md); the window shows this computer's fingerprint
// while cbb waits for the admin, one join runs at a time, and giving it up
// says nothing.
func TestJoinInvite(t *testing.T) {
	type run struct{ args, input, path string }
	runs := make(chan run, 4)
	release := make(chan error)
	old := adminRun
	adminRun = func(args []string, input string, _ bool) error {
		r := run{strings.Join(args, " "), input, args[len(args)-1]}
		if err := os.WriteFile(r.path, []byte(`{"fingerprint":"8f3a 21c9"}`), 0o600); err != nil {
			t.Error(err)
		}
		runs <- r
		return <-release
	}
	t.Cleanup(func() { adminRun = old })
	off := false
	d := &Desk{tr: map[string]string{}}
	d.settings.Details = &off
	if j := d.JoinState(); j.Running {
		t.Fatalf("joining before a join: %+v", j)
	}
	d.CancelJoin() // nothing to give up

	done := make(chan struct{})
	go func() { d.JoinInvite(" cbb://join#pAFQ\nq83v EjRW "); close(done) }()
	r := <-runs
	if !strings.HasPrefix(r.args, "pair -invite - -app ") || r.input != "cbb://join#pAFQq83vEjRW\nyes\n" {
		t.Errorf("ran cbb %s with %q", r.args, r.input)
	}
	if j := d.JoinState(); !j.Running || j.Fingerprint != "8f3a 21c9" {
		t.Errorf("while waiting: %+v", j)
	}
	d.JoinInvite("cbb://join#other") // one join at a time: returns at once
	release <- nil
	<-done
	if d.message != "Joined the group." {
		t.Errorf("joined: the window says %q", d.message)
	}
	if _, err := os.Stat(r.path); !os.IsNotExist(err) {
		t.Errorf("the status file stays: %v", err)
	}
	if j := d.JoinState(); j.Running {
		t.Errorf("still joining: %+v", j)
	}

	// Given up: cbb sees its file gone; the window says nothing.
	done = make(chan struct{})
	go func() { d.JoinInvite("cbb://join#x"); close(done) }()
	r = <-runs
	d.CancelJoin()
	if _, err := os.Stat(r.path); !os.IsNotExist(err) {
		t.Errorf("the file stays after giving up: %v", err)
	}
	release <- &adminError{msg: "the invitation was withdrawn"}
	<-done
	if d.message != "" {
		t.Errorf("given up: the window says %q", d.message)
	}

	// Failed: the window says why.
	done = make(chan struct{})
	go func() { d.JoinInvite("cbb://join#x"); close(done) }()
	<-runs
	release <- &adminError{msg: "The invitation has ended."}
	<-done
	if d.message != "The invitation has ended." {
		t.Errorf("failed: the window says %q", d.message)
	}
}

// A failed invitation or pairing window says why in the window.
func TestInviteAndWindowFail(t *testing.T) {
	old := adminRun
	adminRun = func([]string, string, bool) error { return &adminError{msg: "No hub can take a guest now."} }
	t.Cleanup(func() { adminRun = old })
	off := false
	d := &Desk{tr: map[string]string{}}
	d.settings.Details = &off
	d.Invite()
	if d.message != "No hub can take a guest now." {
		t.Errorf("invite: the window says %q", d.message)
	}
	d.message = ""
	d.OpenWindow()
	if d.message != "No hub can take a guest now." {
		t.Errorf("pairing window: the window says %q", d.message)
	}
}

// TestJoinOwnCode: Join a group runs cbb pair -app FILE as the
// administrator in no group (D-154); the window shows this computer's own
// code, as text and as a QR code, while cbb waits for a phone to scan it;
// one runs at a time, and giving it up (before digits are typed instead)
// removes the file and says nothing.
func TestJoinOwnCode(t *testing.T) {
	type run struct{ args, input, path string }
	runs := make(chan run, 4)
	release := make(chan error)
	old := adminRun
	adminRun = func(args []string, input string, _ bool) error {
		r := run{strings.Join(args, " "), input, args[len(args)-1]}
		runs <- r
		return <-release
	}
	t.Cleanup(func() { adminRun = old })
	off := false
	d := &Desk{tr: map[string]string{}}
	d.settings.Details = &off
	if o := d.OwnCodeState(); o.Running {
		t.Fatalf("a code before a join: %+v", o)
	}
	d.CancelOwnCode() // nothing to give up

	done := make(chan struct{})
	go func() { d.JoinOwnCode(); close(done) }()
	r := <-runs
	if !strings.HasPrefix(r.args, "pair -app ") || r.input != "" {
		t.Errorf("ran cbb %s with %q", r.args, r.input)
	}
	if o := d.OwnCodeState(); !o.Running || o.Text != "" || o.Image != "" {
		t.Errorf("before cbb wrote the code: %+v", o)
	}
	for _, text := range []string{" \n", `{"code":"cbb://jo`, `{"done":true}`} {
		os.WriteFile(r.path, []byte(text), 0o600)
		if o := d.OwnCodeState(); o.Text != "" {
			t.Errorf("%q read as %+v", text, o)
		}
	}
	code := "cbb://joiner?s=" + strings.Repeat("ab", 32) + "&fp=" + strings.Repeat("cd", 32) + "&n=desk"
	os.WriteFile(r.path, []byte(`{"code":"`+code+`"}`+"\n"), 0o600)
	o := d.OwnCodeState()
	if !o.Running || o.Text != code || !strings.HasPrefix(o.Image, "data:image/png;base64,") {
		t.Errorf("while waiting: %+v", o)
	}
	d.JoinOwnCode() // one at a time: returns at once
	d.CancelOwnCode()
	if _, err := os.Stat(r.path); !os.IsNotExist(err) {
		t.Errorf("giving up left the file: %v", err)
	}
	release <- os.ErrNotExist // cbb hung up as the file went
	<-done
	if d.message != "" {
		t.Errorf("given up: the window says %q", d.message)
	}
	if o := d.OwnCodeState(); o.Running {
		t.Errorf("still joining: %+v", o)
	}

	// Joined: the window says so.
	go func() { d.JoinOwnCode(); close(runs) }()
	<-runs
	release <- nil
	for range runs {
	}
	if d.message != "Joined the group." {
		t.Errorf("joined: the window says %q", d.message)
	}
}

// With no temporary folder to write the status file in, each of them says
// why in the window and runs no cbb.
func TestNoTemporaryFolder(t *testing.T) {
	old := adminRun
	adminRun = func(args []string, _ string, _ bool) error {
		t.Errorf("ran cbb %v", args)
		return nil
	}
	t.Cleanup(func() { adminRun = old })
	// The temporary folder, as each system names it.
	gone := filepath.Join(t.TempDir(), "gone")
	t.Setenv("TMPDIR", gone)
	t.Setenv("TMP", gone)
	t.Setenv("TEMP", gone)
	off := false
	d := &Desk{tr: map[string]string{}}
	d.settings.Details = &off
	for name, do := range map[string]func(){
		"invite":         d.Invite,
		"pairing window": func() { d.OpenWindow() },
		"join":           func() { d.JoinInvite("cbb://join#x") },
		"own code":       d.JoinOwnCode,
		"new group":      func() { d.CreateGroup() },
	} {
		d.message = ""
		do()
		if d.message == "" {
			t.Errorf("%s: the window says nothing", name)
		}
	}
}

// TestReadAppJoin: a line cbb has not finished, or one without the
// fingerprint, is not what cbb pair -invite -app writes yet.
func TestReadAppJoin(t *testing.T) {
	path := filepath.Join(t.TempDir(), "join.json")
	if _, ok := readAppJoin(path); ok {
		t.Error("a missing file read")
	}
	for _, text := range []string{"", " \n", `{"fingerprint":"AB`, `{"done":true}`} {
		os.WriteFile(path, []byte(text), 0o600)
		if _, ok := readAppJoin(path); ok {
			t.Errorf("%q read", text)
		}
	}
	os.WriteFile(path, []byte(`{"fingerprint":"AB12 CD34","done":true}`+"\n"), 0o600)
	if a, ok := readAppJoin(path); !ok || !a.Done || a.Fingerprint != "AB12 CD34" {
		t.Errorf("%+v, %v", a, ok)
	}
}
