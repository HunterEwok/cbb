// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"errors"
	"os"
	"strings"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// Joining is a join by invitation as the window shows it: under way, and
// this computer's key fingerprint once the group was reached, which whoever
// invited it compares before admitting it.
type Joining struct {
	Running     bool   `json:"running"`
	Fingerprint string `json:"fingerprint,omitempty"`
}

// JoinInvite joins a group in another network by an invitation (cbb pair
// -invite - -app as the administrator). Its text goes on standard input: the
// arguments of a program are no secret. The window asked for the consent to
// sync over the internet, -yes. cbb writes the code of the process into a file
// and stays until the end, since it may have to let the service reach the
// group's server; the window follows the process meanwhile (invite.go).
func (d *Desk) JoinInvite(text string) {
	f := &d.joining
	if !f.begin() {
		return
	}
	defer f.end()
	details := d.showDetails()
	d.act(func() (string, error) {
		file, err := os.CreateTemp("", "cbb-join-*")
		if err != nil {
			return "", err
		}
		path := file.Name()
		file.Close()
		defer os.Remove(path)
		var ran error
		ended := make(chan struct{})
		go func() {
			defer close(ended)
			ran = adminRun([]string{"pair", "-invite", "-", "-yes", "-app", path}, strings.Join(strings.Fields(text), "")+"\n", details)
		}()
		code := begunJoin(path, ended)
		if code != "" {
			err = f.follow(d, code)
		}
		<-ended
		switch {
		case f.wasCancelled():
			return "", nil
		case err == nil && ran != nil:
			// cbb did not begin, or could not do the rest once the device was in.
			err = ran
		case err == nil && code == "":
			err = errors.New("cbb pair wrote no code")
		}
		if err != nil {
			return "", err
		}
		return d.T("Joined the group."), nil
	})
}

// begunJoin waits for the code that cbb writes into path: "" when cbb ended
// without one.
func begunJoin(path string, ended <-chan struct{}) string {
	look := time.NewTicker(50 * time.Millisecond)
	defer look.Stop()
	for running := true; running; {
		select {
		case <-ended:
			running = false
		case <-look.C:
		}
		if code, err := os.ReadFile(path); err == nil && len(code) > 0 {
			return string(code)
		}
	}
	return ""
}

// JoinState is the join by invitation now: its fingerprint as soon as the
// person who invited is asked about this computer.
func (d *Desk) JoinState() Joining {
	s, running := d.joining.now()
	return Joining{Running: running, Fingerprint: s.Fingerprint}
}

// CancelJoin gives up the join by invitation.
func (d *Desk) CancelJoin() { d.joining.cancel(d) }

// Dismiss hides the group's notice id on this computer, as a phone's user
// hides it (control.Status.Notices); it needs no administrator.
func (d *Desk) Dismiss(id string) {
	d.plain(control.Header{Op: control.OpDismiss, Value: id}, "")
}
