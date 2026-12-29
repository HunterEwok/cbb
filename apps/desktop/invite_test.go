// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"
	"time"
)

const (
	testInvite      = "cbb://join#pAFQq83vEjRWeJA"
	testFingerprint = "95033 69295 39689 82151 53342 19187"
)

// invites stands for cbb invite -app as the administrator: the service opens
// the invitation, and cbb writes the code of its process into the window's
// file.
func (s *fakeService) invites(args []string) error {
	if len(args) != 5 || !slices.Equal(args[:4], []string{"invite", "-for", "1h", "-app"}) {
		s.t.Errorf("cbb %v", args)
		return errCancelled
	}
	open := pairingState{State: "show", Invite: testInvite, Expires: time.Now().Add(time.Hour).UnixMilli()}
	return os.WriteFile(args[4], []byte(s.begins(open)), 0o600)
}

// uses has a device use the open invitation.
func (s *fakeService) uses() {
	s.stands(pairingState{State: "confirm", Name: "Anna's laptop", Kind: "computer", Fingerprint: testFingerprint})
}

// inviteDesk is a desk on the stand-in service whose cbb runs run.
func inviteDesk(t *testing.T, run func(s *fakeService, args []string, input string) error) (*Desk, *fakeService) {
	s := newFakeService(t)
	old := adminRun
	adminRun = func(args []string, input string, _ bool) error { return run(s, args, input) }
	t.Cleanup(func() { adminRun = old })
	off := false
	d := &Desk{tr: map[string]string{}, socket: s.path}
	d.settings.Details = &off
	return d, s
}

// runs begins do and returns the channel that closes at its end.
func runs(do func()) chan struct{} {
	done := make(chan struct{})
	go func() { do(); close(done) }()
	return done
}

// waitFor waits until ok, and fails with what the window shows otherwise.
func waitFor[T any](t *testing.T, what string, read func() T, ok func(T) bool) T {
	t.Helper()
	var v T
	for end := time.Now().Add(20 * time.Second); time.Now().Before(end); time.Sleep(10 * time.Millisecond) {
		if v = read(); ok(v) {
			return v
		}
	}
	t.Fatalf("never: %s: %+v", what, v)
	return v
}

// TestInvite walks an invitation from the window: its QR code once it is
// open, the device that used it, the user's answer, and how it ended; a second
// invitation waits for none; a cancelled one says nothing.
func TestInvite(t *testing.T) {
	d, s := inviteDesk(t, func(s *fakeService, args []string, _ string) error { return s.invites(args) })
	if inv := d.InviteState(); inv.Running {
		t.Fatalf("an invitation before one opened: %+v", inv)
	}
	d.AnswerInvite(true) // nobody asks: nothing happens
	d.CancelInvite()
	isOpen := func(i Invitation) bool { return i.Text != "" }
	asks := func(i Invitation) bool { return i.Joining != nil }

	done := runs(d.Invite)
	inv := waitFor(t, "it is open", d.InviteState, isOpen)
	if inv.Joining != nil || !inv.Running || !strings.HasPrefix(inv.Image, "data:image/png;base64,") || inv.Text != testInvite {
		t.Fatalf("the invitation: %+v", inv)
	}
	if left := time.Until(time.UnixMilli(inv.Ends)); left < 59*time.Minute || left > time.Hour {
		t.Errorf("it ends in %v", left)
	}
	d.AnswerInvite(true) // before a device asks there is nothing to answer
	d.Invite()           // one at a time: a second returns at once
	s.uses()
	inv = waitFor(t, "a device asks", d.InviteState, asks)
	if j := *inv.Joining; j != (InviteJoining{Name: "Anna's laptop", Kind: "computer", Fingerprint: testFingerprint}) {
		t.Errorf("the device: %+v", j)
	}
	if got := s.did(); len(got) != 0 {
		t.Errorf("the service heard %q before the answer", got)
	}
	d.AnswerInvite(true)
	waitFor(t, "it is added", d.InviteState, func(i Invitation) bool { return i.Adding == "Anna's laptop" && i.Joining == nil })
	s.stands(pairingState{State: "done", Name: "Anna's laptop"})
	<-done
	if d.message != "The device joined the group; it appears in the list once it connects." {
		t.Errorf("the window says %q", d.message)
	}
	if inv := d.InviteState(); inv != (Invitation{}) {
		t.Errorf("something of it stays after it ended: %+v", inv)
	}

	// A no: the invitation is over with it, and the window offers a new one.
	done = runs(d.Invite)
	waitFor(t, "it is open", d.InviteState, isOpen)
	s.uses()
	waitFor(t, "a device asks", d.InviteState, asks)
	d.AnswerInvite(false)
	<-done
	if d.message != "The device was not let in, and the invitation is no longer valid. Make a new one." {
		t.Errorf("after a no the window says %q", d.message)
	}

	// Cancelled: nobody can use it any more, and the window says nothing.
	done = runs(d.Invite)
	waitFor(t, "it is open", d.InviteState, isOpen)
	d.CancelInvite()
	<-done
	if d.message != "" {
		t.Errorf("after a cancel the window says %q", d.message)
	}
	if got := s.did(); got[0] != "yes" || !slices.Contains(got, "no") || got[len(got)-1] != "close" {
		t.Errorf("the service heard %q", got)
	}
}

// TestInviteEnds: the window says the service's own cause when an invitation
// fails, and when another program put its own in its place.
func TestInviteEnds(t *testing.T) {
	d, s := inviteDesk(t, func(s *fakeService, args []string, _ string) error { return s.invites(args) })
	for _, end := range []struct {
		p    pairingState
		says string
	}{
		{pairingState{State: "failed", Reason: "join/invite_late", Error: "too late"}, "The time of this invitation is over. Ask for a new one."},
		{pairingState{State: "failed", Reason: "join/invite_ended", Error: "no server"}, "The invitation is no longer valid: this device uses another server now, or none. Make a new one."},
		{pairingState{State: "closed"}, "Another program began to add a device, or to join a group."},
	} {
		done := runs(d.Invite)
		waitFor(t, "it is open", d.InviteState, func(i Invitation) bool { return i.Text != "" })
		s.stands(end.p)
		<-done
		if d.message != end.says {
			t.Errorf("%+v: the window says %q", end.p, d.message)
		}
	}
}

// TestInviteCancelledAtThePrompt: an invitation that the user gives up while
// the system still asks for the administrator is closed as soon as it opens.
func TestInviteCancelledAtThePrompt(t *testing.T) {
	prompt := make(chan struct{})
	d, s := inviteDesk(t, func(s *fakeService, args []string, _ string) error {
		<-prompt
		return s.invites(args)
	})
	done := runs(d.Invite)
	waitFor(t, "it began", d.InviteState, func(i Invitation) bool { return i.Running })
	d.CancelInvite()
	close(prompt)
	<-done
	if got := s.did(); !slices.Equal(got, []string{"close"}) || d.message != "" {
		t.Errorf("the service heard %q, the window says %q", got, d.message)
	}
}

// The service went away in the middle: the window stops showing the code of a
// device's way in, keeps the question about the device of an invitation, and
// gets no recovery key. An invitation too long for a QR code still has its text.
func TestServiceGoneMidway(t *testing.T) {
	d := &Desk{tr: map[string]string{}, socket: filepath.Join(t.TempDir(), "none.sock"), pairing: "7"}
	d.EndPairing()
	if d.pairing != "" {
		t.Errorf("the pairing %q goes on", d.pairing)
	}
	d.EndPairing() // nothing left to end

	long := "cbb://join#" + strings.Repeat("A", 4000)
	d.inviting.state = pairingState{State: "confirm", Name: "Anna's laptop", Invite: long}
	d.AnswerInvite(true)
	if inv := d.InviteState(); inv.Joining == nil || inv.Joining.Name != "Anna's laptop" || inv.Text != long || inv.Image != "" {
		t.Errorf("the invitation: %+v", inv)
	}

	if key, err := d.recoveryKey("7"); err == nil || len(key.Lines) != 0 {
		t.Errorf("the recovery key: %+v, %v", key, err)
	}
}
