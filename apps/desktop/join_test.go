// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
)

// TestJoinInvite: Join with an invitation runs cbb pair -invite - -yes -app
// FILE as the administrator, with the invitation on standard input alone
// (docs/reference/cli.md); the window shows this computer's fingerprint while
// the person who invited is asked, one join runs at a time, and giving it up
// says nothing.
func TestJoinInvite(t *testing.T) {
	type run struct {
		args  []string
		input string
	}
	ran := make(chan run, 4)
	release := make(chan error)
	d, s := inviteDesk(t, func(s *fakeService, args []string, input string) error {
		if err := os.WriteFile(args[len(args)-1], []byte(s.begins(pairingState{State: "connecting"})), 0o600); err != nil {
			t.Error(err)
		}
		ran <- run{args, input}
		return <-release // cbb stays until the end
	})
	if j := d.JoinState(); j.Running {
		t.Fatalf("joining before a join: %+v", j)
	}
	d.CancelJoin() // nothing to give up
	shows := func(j Joining) bool { return j.Fingerprint != "" }

	done := runs(func() { d.JoinInvite(" cbb://join#pAFQ\nq83v EjRW ") })
	r := <-ran
	if !slices.Equal(r.args[:5], []string{"pair", "-invite", "-", "-yes", "-app"}) || r.input != "cbb://join#pAFQq83vEjRW\n" {
		t.Errorf("ran cbb %q with %q", r.args, r.input)
	}
	d.JoinInvite("cbb://join#other") // one join at a time: returns at once
	s.stands(pairingState{State: "fingerprint", Fingerprint: testFingerprint})
	if j := waitFor(t, "the fingerprint shows", d.JoinState, shows); !j.Running || j.Fingerprint != testFingerprint {
		t.Errorf("while waiting: %+v", j)
	}
	s.stands(pairingState{State: "done"})
	release <- nil
	<-done
	if d.message != "Joined the group." {
		t.Errorf("joined: the window says %q", d.message)
	}
	if _, err := os.Stat(r.args[5]); !os.IsNotExist(err) {
		t.Errorf("the file with the code stays: %v", err)
	}
	if j := d.JoinState(); j != (Joining{}) {
		t.Errorf("still joining: %+v", j)
	}

	// Given up: the service closes it, and the window says nothing.
	done = runs(func() { d.JoinInvite("cbb://join#x") })
	<-ran
	s.stands(pairingState{State: "fingerprint", Fingerprint: testFingerprint})
	waitFor(t, "the fingerprint shows", d.JoinState, shows)
	d.CancelJoin()
	release <- &adminError{msg: "the process is gone"}
	<-done
	if got := s.did(); d.message != "" || got[len(got)-1] != "close" {
		t.Errorf("given up: the window says %q, the service heard %q", d.message, got)
	}

	// Failed: the window says why, by the service's code.
	for reason, says := range map[string]string{
		"join/invite_over":    "This invitation is no longer valid. Ask for a new one.",
		"join/invite_used":    "Another device used this invitation first. Tell the person who invited you, and ask for a new one.",
		"join/invite_refused": "The device was not let in, and the invitation is no longer valid. Make a new one.",
	} {
		done = runs(func() { d.JoinInvite("cbb://join#x") })
		<-ran
		s.stands(pairingState{State: "failed", Reason: reason, Error: "no"})
		release <- nil
		<-done
		if d.message != says {
			t.Errorf("%s: the window says %q", reason, d.message)
		}
	}

	// The device is in, but cbb could not do the rest: the window says that.
	done = runs(func() { d.JoinInvite("cbb://join#x") })
	<-ran
	s.stands(pairingState{State: "done"})
	release <- &adminError{msg: "The firewall kept its old rule."}
	<-done
	if d.message != "The firewall kept its old rule." {
		t.Errorf("the window says %q", d.message)
	}
}

// TestJoinInviteDoesNotBegin: cbb that ends without a code says why, and one
// that says nothing at all is an error too.
func TestJoinInviteDoesNotBegin(t *testing.T) {
	var ends error
	d, _ := inviteDesk(t, func(*fakeService, []string, string) error { return ends })
	ends = &adminError{msg: "This is not a CBB invitation."}
	d.JoinInvite("cbb://join#x")
	if d.message != "This is not a CBB invitation." {
		t.Errorf("the window says %q", d.message)
	}
	ends = nil
	d.JoinInvite("cbb://join#x")
	if d.message != "Something failed on this computer." {
		t.Errorf("without a word of cbb the window says %q", d.message)
	}
	ends = errCancelled
	d.JoinInvite("cbb://join#x")
	if d.message != "" {
		t.Errorf("after a closed prompt the window says %q", d.message)
	}
}

// TestJoinByCodeStays: while this computer in no group joins by a code, cbb pair
// -app stays as the administrator, for what the system allows the service once it
// is in; the window goes on with the code meanwhile and says what failed after.
func TestJoinByCodeStays(t *testing.T) {
	files := make(chan string, 1)
	release := make(chan error)
	d, s := inviteDesk(t, func(s *fakeService, args []string, _ string) error {
		if len(args) != 3 || !slices.Equal(args[:2], []string{"pair", "-app"}) {
			t.Errorf("ran cbb %q", args)
		}
		if err := os.WriteFile(args[2], []byte(s.begins(pairingState{State: "show", Digits: "12345678"})), 0o600); err != nil {
			t.Error(err)
		}
		files <- args[2]
		return <-release
	})
	s.mu.Lock()
	s.status.Group = ""
	s.mu.Unlock()
	d.refresh()
	says := func() string {
		d.mu.Lock()
		defer d.mu.Unlock()
		return d.message
	}
	for _, fails := range []error{nil, &adminError{msg: "The firewall kept its old rule."}} {
		if p := d.BeginPairing(); p.State != "show" || p.Digits != "1234 5678" {
			t.Fatalf("while cbb stays: %+v, the window says %q", p, says())
		}
		file := <-files
		release <- fails
		waitFor(t, "the file with the code goes", func() bool {
			_, err := os.Stat(file)
			return os.IsNotExist(err)
		}, func(gone bool) bool { return gone })
		if fails != nil {
			waitFor(t, "the window says why", says, func(m string) bool { return m == "The firewall kept its old rule." })
		} else if m := says(); m != "" {
			t.Errorf("all went well: the window says %q", m)
		}
	}
}

// A failed invitation or pairing says why in the window.
func TestInviteAndWindowFail(t *testing.T) {
	old := adminRun
	adminRun = func([]string, string, bool) error { return &adminError{msg: "The server takes no guest now."} }
	t.Cleanup(func() { adminRun = old })
	off := false
	d := &Desk{tr: map[string]string{}}
	d.settings.Details = &off
	d.Invite()
	if d.message != "The server takes no guest now." {
		t.Errorf("invite: the window says %q", d.message)
	}
	d.message = ""
	if p := d.BeginPairing(); p.State != "" || d.message != "The server takes no guest now." {
		t.Errorf("pairing: %+v, the window says %q", p, d.message)
	}
}

// With no temporary folder to write the code into, each of them says why in
// the window and runs no cbb.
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
		"invite":    d.Invite,
		"pairing":   func() { d.BeginPairing() },
		"join":      func() { d.JoinInvite("cbb://join#x") },
		"new group": func() { d.CreateGroup(false) },
	} {
		d.message = ""
		do()
		if d.message == "" {
			t.Errorf("%s: the window says nothing", name)
		}
	}
}

// Other users of this computer read the arguments of a program: an invitation
// is never among them.
func TestNoInvitationInArguments(t *testing.T) {
	d, _ := inviteDesk(t, func(_ *fakeService, args []string, _ string) error {
		if s := strings.Join(args, " "); strings.Contains(s, "cbb://") {
			t.Errorf("cbb %s", s)
		}
		return errCancelled
	})
	d.JoinInvite(testInvite)
	d.Invite()
}
