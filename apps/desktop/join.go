// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"encoding/base64"
	"encoding/json"
	"os"
	"strings"

	"rsc.io/qr"

	"github.com/HunterEwok/cbb/internal/control"
)

// JoinGroup joins a group by the six digits of a pairing window open on
// one of its devices (cbb pair -code as the administrator): on 0.6 a
// device in no group dials the window, and none waits for a phone to dial
// it (D-119). The digits go on standard input, never the command line.
func (d *Desk) JoinGroup(code string) {
	d.adminWith([]string{"pair", "-code"}, strings.TrimSpace(code)+"\n", "Joined the group.")
}

// Joining is a join by invitation as the window shows it: under way, and
// this computer's key fingerprint once cbb wrote it, which whoever invited
// it compares before admitting it.
type Joining struct {
	Running     bool   `json:"running"`
	Fingerprint string `json:"fingerprint,omitempty"`
}

// appJoin is what cbb pair -invite -app writes (member/src/lib.rs,
// join_invited).
type appJoin struct {
	Fingerprint string `json:"fingerprint"`
	Done        bool   `json:"done"`
}

// JoinInvite joins a group far away by an invitation (cbb pair -invite -
// -app as the administrator): its text and the user's consent to sync
// over the internet, which the window asked for, go on standard input, and
// cbb writes the fingerprint into a file the window reads while it waits
// (JoinState). Removing the file gives up (CancelJoin).
func (d *Desk) JoinInvite(text string) {
	f, err := os.CreateTemp("", "cbb-join-*.json")
	if err != nil {
		msg := d.describe(err) // describe takes d.mu
		d.mu.Lock()
		d.message = msg
		d.mu.Unlock()
		return
	}
	path := f.Name()
	f.Close()
	defer os.Remove(path)
	d.mu.Lock()
	if d.joinPath != "" {
		d.mu.Unlock()
		return
	}
	d.joinPath, d.joinCancelled = path, false
	d.mu.Unlock()
	defer func() {
		d.mu.Lock()
		d.joinPath = ""
		d.mu.Unlock()
	}()
	// One line each: the invitation, then yes to sync over the internet.
	input := strings.Join(strings.Fields(text), "") + "\nyes\n"
	details := d.showDetails()
	d.act(func() (string, error) {
		err := adminRun([]string{"pair", "-invite", "-", "-app", path}, input, details)
		d.mu.Lock()
		cancelled := d.joinCancelled
		d.mu.Unlock()
		switch {
		case cancelled:
			return "", nil
		case err != nil:
			return "", err
		}
		return d.T("Joined the group."), nil
	})
}

// readAppJoin reads what cbb pair -invite -app wrote, if it wrote a whole
// line.
func readAppJoin(path string) (appJoin, bool) {
	var a appJoin
	data, err := os.ReadFile(path)
	if err != nil || len(bytes.TrimSpace(data)) == 0 {
		return a, false
	}
	if err := json.Unmarshal(data, &a); err != nil || a.Fingerprint == "" {
		return a, false // cbb is still writing it
	}
	return a, true
}

// JoinState is the join by invitation now: its fingerprint as soon as cbb
// wrote it.
func (d *Desk) JoinState() Joining {
	d.mu.Lock()
	path := d.joinPath
	d.mu.Unlock()
	if path == "" {
		return Joining{}
	}
	j := Joining{Running: true}
	if a, ok := readAppJoin(path); ok {
		j.Fingerprint = a.Fingerprint
	}
	return j
}

// CancelJoin gives up the join by invitation: cbb sees its file gone and
// hangs up.
func (d *Desk) CancelJoin() {
	d.mu.Lock()
	path := d.joinPath
	if path != "" {
		d.joinCancelled = true
	}
	d.mu.Unlock()
	if path != "" {
		os.Remove(path)
	}
}

// OwnCode is a join by this computer's own code as the window shows it
// (D-154): under way, and the code once cbb wrote it, as its text and as
// a QR code (a data: URL of a PNG) that a phone of the group scans.
type OwnCode struct {
	Running bool   `json:"running"`
	Text    string `json:"text,omitempty"`
	Image   string `json:"image,omitempty"`
}

// appOwnCode is what cbb pair -app writes in no group (member/src/lib.rs,
// join_by_own_code).
type appOwnCode struct {
	Code string `json:"code"`
	Done bool   `json:"done"`
}

// JoinOwnCode joins a group by this computer's own code (cbb pair -app as
// the administrator, in no group): cbb writes the code into a file the
// window reads while it waits (OwnCodeState), a phone of the group scans
// it and opens a pairing window for this computer's key, and cbb dials
// it. Removing the file gives up (CancelOwnCode), as the window does
// before it joins by digits instead.
func (d *Desk) JoinOwnCode() {
	f, err := os.CreateTemp("", "cbb-own-*.json")
	if err != nil {
		msg := d.describe(err) // describe takes d.mu
		d.mu.Lock()
		d.message = msg
		d.mu.Unlock()
		return
	}
	path := f.Name()
	f.Close()
	defer os.Remove(path)
	d.mu.Lock()
	if d.ownPath != "" {
		d.mu.Unlock()
		return
	}
	d.ownPath, d.ownCancelled = path, false
	d.mu.Unlock()
	defer func() {
		d.mu.Lock()
		d.ownPath = ""
		d.mu.Unlock()
	}()
	details := d.showDetails()
	d.act(func() (string, error) {
		err := adminRun([]string{"pair", "-app", path}, "", details)
		d.mu.Lock()
		cancelled := d.ownCancelled
		d.mu.Unlock()
		switch {
		case cancelled:
			return "", nil
		case err != nil:
			return "", err
		}
		return d.T("Joined the group."), nil
	})
}

// OwnCodeState is the join by this computer's own code now: its code as
// soon as cbb wrote it.
func (d *Desk) OwnCodeState() OwnCode {
	d.mu.Lock()
	path := d.ownPath
	d.mu.Unlock()
	if path == "" {
		return OwnCode{}
	}
	o := OwnCode{Running: true}
	data, err := os.ReadFile(path)
	if err != nil || len(bytes.TrimSpace(data)) == 0 {
		return o
	}
	var a appOwnCode
	if json.Unmarshal(data, &a) != nil || a.Code == "" {
		return o // cbb is still writing it
	}
	o.Text = a.Code
	if code, err := qr.Encode(a.Code, qr.M); err == nil {
		code.Scale = 8
		o.Image = "data:image/png;base64," + base64.StdEncoding.EncodeToString(code.PNG())
	}
	return o
}

// CancelOwnCode gives up the join by this computer's own code: cbb sees
// its file gone and hangs up.
func (d *Desk) CancelOwnCode() {
	d.mu.Lock()
	path := d.ownPath
	if path != "" {
		d.ownCancelled = true
	}
	d.mu.Unlock()
	if path != "" {
		os.Remove(path)
	}
}

// Dismiss hides the group's notice id on this computer, as a phone's user
// hides it (control.Status.Notices); it needs no administrator.
func (d *Desk) Dismiss(id string) {
	d.plain(control.Header{Op: control.OpDismiss, Value: id}, "")
}
