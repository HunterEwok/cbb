// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"os"

	"rsc.io/qr"

	"github.com/HunterEwok/cbb/internal/control"
)

// A device that joins, on both of its ends: on the main device the dialog
// that adds one, in no group the dialog that joins one. cbb pair -app runs
// once as the administrator (admin.go), begins it and writes its code into a
// file; whoever has that code follows it on the service's socket and answers
// for the person (docs/core-api.md). The service ends it when nobody asks.

// Pairing is where that stands, as the dialogs show it.
type Pairing struct {
	// State is empty when there is none: the window's message says why.
	// Otherwise it is one of show, connecting, confirm, asked, failed and
	// done (member/src/control.rs, Process).
	State   string `json:"state"`
	Version uint64 `json:"version"`
	// Text is the code this computer shows, and Image its QR code as a data:
	// URL of a PNG.
	Text  string `json:"text,omitempty"`
	Image string `json:"image,omitempty"`
	// Digits are the eight digits of a new device, in two groups.
	Digits string `json:"digits,omitempty"`
	// Ends is when the code is over, in Unix milliseconds.
	Ends int64 `json:"ends,omitempty"`
	// Name is the other device's.
	Name string `json:"name,omitempty"`
	// Kind and Store are what a new device says it is and where its keys
	// are, with the question whether to let it in: computer, phone, watch or
	// board, and file or hardware. Each is empty when it does not say.
	Kind  string `json:"kind,omitempty"`
	Store string `json:"store,omitempty"`
	// Error says why the digits are of no use, or what failed.
	Error string `json:"error,omitempty"`
	// Strange is whether this computer is on a network that is none of the
	// group's: a new device there cannot use the code.
	Strange bool `json:"strange,omitempty"`
}

// pairingState is what the service answers (member/src/control.rs, Process).
type pairingState struct {
	Version uint64 `json:"version"`
	State   string `json:"state"`
	QR      string `json:"qr"`
	// Invite is the text of an invitation, Fingerprint the new device's when
	// it comes in by one.
	Invite      string   `json:"invite"`
	Fingerprint string   `json:"fingerprint"`
	Digits      string   `json:"digits"`
	Expires     int64    `json:"expires_ms"`
	Name        string   `json:"name"`
	Kind        string   `json:"kind"`
	Store       string   `json:"store"`
	Error       string   `json:"error"`
	Reason      string   `json:"reason"`
	Strange     []string `json:"strange"`
}

// BeginPairing begins to add a device or to join a group, whichever this
// computer can do. While it joins, cbb stays until the end and then does what
// takes the administrator: the system lets the service reach the group's
// server, and remote paste may press Enter in this session.
func (d *Desk) BeginPairing() Pairing {
	var p Pairing
	details := d.showDetails()
	st := d.State().Status
	d.mu.Lock()
	d.pairingAdds = st != nil && st.Group != ""
	d.mu.Unlock()
	d.act(func() (string, error) {
		begins := appCode
		if st != nil && st.Group == "" {
			begins = d.joinCode
		}
		code, err := begins([]string{"pair", "-app"}, details)
		if err != nil {
			return "", err
		}
		p, err = d.askPairing(control.Header{Code: code, Name: "next"}, "")
		return "", err
	})
	return p
}

// appCode runs cbb with args and a file of its own as the administrator, and
// returns the code of the process that it began.
func appCode(args []string, details bool) (string, error) {
	f, err := os.CreateTemp("", "cbb-"+args[0]+"-*")
	if err != nil {
		return "", err
	}
	path := f.Name()
	f.Close()
	defer os.Remove(path)
	if err := adminRun(append(args, path), "", details); err != nil {
		return "", err
	}
	code, err := os.ReadFile(path)
	if err == nil && len(code) == 0 {
		err = fmt.Errorf("cbb %s wrote no code", args[0])
	}
	return string(code), err
}

// joinCode is appCode for a cbb that stays until this computer is in the group.
// The window hears later what it could not do then.
func (d *Desk) joinCode(args []string, details bool) (string, error) {
	f, err := os.CreateTemp("", "cbb-"+args[0]+"-*")
	if err != nil {
		return "", err
	}
	path := f.Name()
	f.Close()
	var ran error
	ended := make(chan struct{})
	go func() {
		defer close(ended)
		ran = adminRun(append(args, path), "", details)
	}()
	code := begunJoin(path, ended)
	if code == "" {
		<-ended
		os.Remove(path)
		if ran == nil {
			ran = fmt.Errorf("cbb %s wrote no code", args[0])
		}
		return "", ran
	}
	go func() {
		<-ended
		os.Remove(path)
		if ran == nil {
			return
		}
		msg := d.describe(ran) // describe takes d.mu
		d.mu.Lock()
		d.message = msg
		d.mu.Unlock()
		d.updateTray()
	}()
	return code, nil
}

// AskPairing does what the person did, and returns what came of it: "next"
// waits a little for news after version, "yes" and "no" answer the question
// that version was, "digits" shows other digits, and "typed" goes on with the
// code of the other device or, with none, with a new one of this computer.
func (d *Desk) AskPairing(did, typed string, version uint64) Pairing {
	d.mu.Lock()
	code := d.pairing
	d.mu.Unlock()
	p, err := d.askPairing(control.Header{Code: code, Name: did, Seq: version}, typed)
	if err != nil {
		msg := d.describe(err) // describe takes d.mu
		d.mu.Lock()
		d.message = msg
		d.mu.Unlock()
		return Pairing{Error: msg}
	}
	return p
}

// EndPairing leaves it: nobody can join by its code any more.
func (d *Desk) EndPairing() {
	d.mu.Lock()
	code := d.pairing
	d.pairing = ""
	d.mu.Unlock()
	if code == "" {
		return
	}
	h := control.Header{Op: control.OpProcess, Code: code, Name: "close"}
	if _, _, err := d.requestHeader(h, nil); err != nil {
		d.describe(err) // for the log: one that ended is gone already
	}
}

func (d *Desk) askPairing(h control.Header, typed string) (Pairing, error) {
	h.Op = control.OpProcess
	m, payload, err := d.requestHeader(h, []byte(typed))
	if err != nil {
		return Pairing{}, err
	}
	var s pairingState
	if err := json.Unmarshal(payload, &s); err != nil {
		return Pairing{}, err
	}
	if s.State == "closed" && h.Name == "no" {
		return Pairing{State: s.State}, nil
	}
	if s.State == "closed" {
		return Pairing{}, &adminError{msg: "Another program began to add a device, or to join a group."}
	}
	if s.State == "done" {
		d.paired(s.Name)
	}
	d.mu.Lock()
	d.pairing = m.Code
	d.mu.Unlock()
	p := Pairing{State: s.State, Version: s.Version, Text: s.QR, Digits: s.Digits, Ends: s.Expires, Name: s.Name, Kind: s.Kind, Store: s.Store, Strange: len(s.Strange) > 0}
	if len(s.Digits) == 8 {
		p.Digits = s.Digits[:4] + " " + s.Digits[4:]
	}
	if s.Error != "" {
		text, detail := d.summary(&control.RequestError{Msg: s.Error, Detail: s.Reason})
		if s.Version != h.Seq { // once, not at each look
			log.Printf("%s: %s", text, detail)
		}
		p.Error = d.withDetail(text, detail)
	}
	if s.QR != "" {
		image, err := qr.Encode(s.QR, qr.M)
		if err != nil {
			return Pairing{}, errors.Join(errors.New("the code does not fit a QR code"), err)
		}
		image.Scale = 8
		p.Image = "data:image/png;base64," + base64.StdEncoding.EncodeToString(image.PNG())
	}
	return p, nil
}

// paired says in the window that the device name joined, or this computer.
func (d *Desk) paired(name string) {
	d.mu.Lock()
	adds := d.pairingAdds
	d.mu.Unlock()
	msg := d.T("Joined the group.")
	if adds {
		msg = fmt.Sprintf(d.T("%s joined the group."), name)
	}
	d.mu.Lock()
	d.message = msg
	d.mu.Unlock()
}
