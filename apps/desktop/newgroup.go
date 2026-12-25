// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"encoding/base64"
	"encoding/json"
	"errors"
	"strings"

	"rsc.io/qr"

	"github.com/HunterEwok/cbb/internal/control"
)

// NewGroup is the recovery key of a group being made, as the window shows
// it: the lines of its text, and its QR code (a data: URL of a PNG). Both
// are empty when the group is not being made; the window's message says
// why.
type NewGroup struct {
	Lines []string `json:"lines,omitempty"`
	Image string   `json:"image,omitempty"`
	// NeedsFile is that nothing is made yet: this computer has no hardware
	// that keeps the group's keys, so the person decides about a file.
	NeedsFile bool `json:"needs_file,omitempty"`
}

// recoverySheet is what the service answers about the recovery key
// (member/src/service/group.rs, new_group).
type recoverySheet struct {
	Sheet string `json:"sheet"`
	QR    string `json:"qr"`
}

// CreateGroup begins a new group with this computer as its main device
// (cbb new -app as the administrator) and returns its recovery key, which
// nothing here keeps: cbb writes the code of the group being made into a
// file, and with that code the service shows the key. The group is there
// once the window says what the person did with the key (FinishGroup).
// keysInFile is the person's yes to keep the group's keys in a file, without
// which a computer that has no hardware for them makes no group.
func (d *Desk) CreateGroup(keysInFile bool) NewGroup {
	var made NewGroup
	details := d.showDetails()
	d.act(func() (string, error) {
		args := []string{"new", "-app"}
		if keysInFile {
			args = []string{"new", "-keys-in-file", "-app"}
		}
		code, err := appCode(args, details)
		if errors.Is(err, errNeedsFile) && !keysInFile {
			made.NeedsFile = true
			return "", nil
		}
		if err != nil {
			return "", err
		}
		made, err = d.recoveryKey(code)
		if err != nil {
			_, _, _ = d.answerRecovery(code, control.RecoveryClose)
			return "", err
		}
		d.mu.Lock()
		d.newGroup = code
		d.mu.Unlock()
		return "", nil
	})
	return made
}

// recoveryKey asks the service for the recovery key of the group code.
func (d *Desk) recoveryKey(code string) (NewGroup, error) {
	_, payload, err := d.answerRecovery(code, control.RecoveryShow)
	if err != nil {
		return NewGroup{}, err
	}
	var s recoverySheet
	if err := json.Unmarshal(payload, &s); err != nil {
		return NewGroup{}, err
	}
	image, err := qr.Encode(s.QR, qr.M)
	if err != nil {
		return NewGroup{}, err
	}
	image.Scale = 8
	return NewGroup{
		Lines: strings.Split(strings.TrimSpace(s.Sheet), "\n"),
		Image: "data:image/png;base64," + base64.StdEncoding.EncodeToString(image.PNG()),
	}, nil
}

func (d *Desk) answerRecovery(code, answer string) (*control.Message, []byte, error) {
	return d.requestHeader(control.Header{Op: control.OpRecoveryKey, Name: answer, Code: code}, nil)
}

// FinishGroup has the group being made stay: the person kept its recovery
// key, or goes without it. It returns false when that failed and the group
// waits still, so that the window shows the key again.
func (d *Desk) FinishGroup(kept bool) bool {
	answer := control.RecoverySkip
	if kept {
		answer = control.RecoverySaved
	}
	over := true
	d.act(func() (string, error) {
		d.mu.Lock()
		code := d.newGroup
		d.mu.Unlock()
		if _, _, err := d.answerRecovery(code, answer); err != nil {
			// A service that does not answer now may have the group still.
			_, _, gone := d.answerRecovery(code, control.RecoveryShow)
			var refused *control.RequestError
			over = errors.As(gone, &refused)
			return "", err
		}
		d.mu.Lock()
		d.newGroup = ""
		d.mu.Unlock()
		return d.T("The group is made: this computer is its main device. Add a device with the + button."), nil
	})
	return over
}
