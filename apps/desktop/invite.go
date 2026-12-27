// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"encoding/base64"
	"encoding/json"
	"sync"

	"rsc.io/qr"

	"github.com/HunterEwok/cbb/internal/control"
)

// An invitation for a device in another network, from the window of the main
// device (docs/bus-joining.md): cbb invite -app runs once as the administrator
// (admin.go) and writes the code of the process that it began into a file;
// whoever has that code follows it on the service's socket and answers for the
// person, as when a device is added beside this one (pairing.go).

// Invitation is the window's picture of an invitation: its QR code once it is
// open, when it ends, and the device that asks to join.
type Invitation struct {
	Running bool `json:"running"`
	// Image is the QR code as a data: URL of a PNG, Text what it says.
	Image string `json:"image,omitempty"`
	Text  string `json:"text,omitempty"`
	// Ends is when it ends, in Unix milliseconds.
	Ends    int64          `json:"ends,omitempty"`
	Joining *InviteJoining `json:"joining,omitempty"`
	// Adding is the name of the device that was admitted, until it is in the
	// group.
	Adding string `json:"adding,omitempty"`
}

// InviteJoining is the device that used the invitation, which the user
// admits only if it shows the same fingerprint.
type InviteJoining struct {
	Name string `json:"name"`
	// Kind is computer, phone, watch or board, empty when it does not say.
	Kind        string `json:"kind,omitempty"`
	Fingerprint string `json:"fingerprint"`
}

// A follower goes along with a process of the service until it ends: one that
// an invitation began, on either end.
type follower struct {
	mu        sync.Mutex
	running   bool
	cancelled bool
	// code is the process's, "" before cbb wrote it; state what it is at.
	code  string
	state pairingState
}

// begin says whether this one began: one goes at a time.
func (f *follower) begin() bool {
	f.mu.Lock()
	defer f.mu.Unlock()
	if f.running {
		return false
	}
	f.running, f.cancelled, f.code, f.state = true, false, "", pairingState{}
	return true
}

func (f *follower) end() {
	f.mu.Lock()
	defer f.mu.Unlock()
	// What an invitation holds is kept no longer than it.
	f.running, f.code, f.state = false, "", pairingState{}
}

// now is the process as it stands, and whether there is one.
func (f *follower) now() (pairingState, bool) {
	f.mu.Lock()
	defer f.mu.Unlock()
	return f.state, f.running
}

func (f *follower) wasCancelled() bool {
	f.mu.Lock()
	defer f.mu.Unlock()
	return f.cancelled
}

// cancel gives the process up; one that cbb is still beginning is closed as
// soon as its code is there.
func (f *follower) cancel(d *Desk) {
	f.mu.Lock()
	code := f.code
	f.cancelled = f.running
	f.mu.Unlock()
	f.close(d, code)
}

func (f *follower) close(d *Desk, code string) {
	if code == "" {
		return
	}
	h := control.Header{Op: control.OpProcess, Code: code, Name: "close"}
	if _, _, err := d.requestHeader(h, nil); err != nil {
		d.describe(err) // for the log: one that ended is gone already
	}
}

// follow goes along with the process code to its end: nil once the device is
// in the group or the person gave it up, otherwise why it failed.
func (f *follower) follow(d *Desk, code string) error {
	f.mu.Lock()
	f.code = code
	f.mu.Unlock()
	defer f.close(d, code)
	var version uint64
	for !f.wasCancelled() {
		h := control.Header{Op: control.OpProcess, Code: code, Name: "next", Seq: version}
		_, payload, err := d.requestHeader(h, nil)
		var s pairingState
		if err == nil {
			err = json.Unmarshal(payload, &s)
		}
		switch {
		case f.wasCancelled():
			return nil
		case err != nil:
			return err
		case s.State == "done":
			return nil
		case s.State == "failed":
			return &control.RequestError{Msg: s.Error, Detail: s.Reason}
		case s.State == "closed":
			return &adminError{msg: "Another program began to add a device, or to join a group."}
		}
		version = s.Version
		f.mu.Lock()
		f.state = s
		f.mu.Unlock()
	}
	return nil
}

// Invite opens an invitation for a device in another network; it returns when
// the invitation ends, while the window asks InviteState for its code.
func (d *Desk) Invite() {
	f := &d.inviting
	if !f.begin() {
		return
	}
	defer f.end()
	details := d.showDetails()
	d.act(func() (string, error) {
		code, err := appCode([]string{"invite", "-for", "1h", "-app"}, details)
		if err == nil {
			err = f.follow(d, code)
		}
		if f.wasCancelled() {
			return "", nil
		}
		if err != nil {
			return "", err
		}
		return d.T("The device joined the group; it appears in the list once it connects."), nil
	})
}

// InviteState is the invitation now: its QR code as soon as it is open, and the
// device it asks about.
func (d *Desk) InviteState() Invitation {
	s, running := d.inviting.now()
	inv := Invitation{Running: running}
	if s.Invite != "" {
		inv.Text, inv.Ends = s.Invite, s.Expires
		if code, err := qr.Encode(s.Invite, qr.M); err != nil {
			d.describe(err) // for the log: the text is there to copy
		} else {
			code.Scale = 8
			inv.Image = "data:image/png;base64," + base64.StdEncoding.EncodeToString(code.PNG())
		}
	}
	switch s.State {
	case "connecting":
		inv.Adding = s.Name
	case "confirm":
		inv.Joining = &InviteJoining{Name: s.Name, Kind: s.Kind, Fingerprint: s.Fingerprint}
	}
	return inv
}

// AnswerInvite is the user's answer about the device that used the
// invitation: yes admits it.
func (d *Desk) AnswerInvite(yes bool) {
	f := &d.inviting
	f.mu.Lock()
	h := control.Header{Op: control.OpProcess, Code: f.code, Name: "no", Seq: f.state.Version}
	asks := f.state.State == "confirm"
	f.mu.Unlock()
	if !asks {
		return
	}
	if yes {
		h.Name = "yes"
	}
	if _, _, err := d.requestHeader(h, nil); err != nil {
		d.describe(err) // for the log: the window hears how the invitation ended
	}
}

// CancelInvite ends the invitation.
func (d *Desk) CancelInvite() { d.inviting.cancel(d) }
