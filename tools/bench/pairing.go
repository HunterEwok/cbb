// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"regexp"
	"strings"
	"time"
)

// way is how the person brings the code from one device to the other
// (docs/bus-joining.md, "Three ways").
type way string

const (
	// The new device shows eight digits, which are typed on the main one; the
	// main device finds the new one by mDNS.
	byDigits way = "digits"
	// The line of the new device's QR code, typed on the main device, which
	// goes to the addresses in it.
	byNewLink way = "new-device-link"
	// The line of the main device's QR code, typed on the new device, which
	// goes to the addresses in it.
	byMainLink way = "main-device-link"
)

var ways = []way{byDigits, byNewLink, byMainLink}

// What cbb pair shows; keep these in step with member/src/pair_cli.rs.
var (
	digitsRE   = regexp.MustCompile(`(?m)^ {4}(\d{4}) (\d{4})\r?\n`)
	newLinkRE  = regexp.MustCompile(`(?m)^(cbb://joiner\?\S+)\r?\n`)
	mainLinkRE = regexp.MustCompile(`(?m)^(cbb://pair\?\S+)\r?\n`)
	typesRE    = regexp.MustCompile(`press Enter: `)
	asksRE     = regexp.MustCompile(`Add (.*) to the group\? \[y/N\] `)
	confirmRE  = regexp.MustCompile(`Confirm it there\.`)
	inGroupRE  = regexp.MustCompile(`is in the group\.`)
)

// saysOfItself is what a member of the fleet says of itself at the door, shown
// on the main device with the question whether to add it.
const saysOfItself = "The device says: Computer · Keys in a file"

// joinTime is how long one step of a joining may take: finding the other
// device, or the messages between the two.
const joinTime = 30 * time.Second

// showCode has the device show the code of the way w, and returns it.
func (w way) showCode(t *talk) (string, error) {
	re := map[way]*regexp.Regexp{byDigits: digitsRE, byNewLink: newLinkRE, byMainLink: mainLinkRE}[w]
	m, err := t.see(re, joinTime)
	if err != nil {
		return "", noSudo(t.d, err)
	}
	return strings.Join(m[1:], ""), nil
}

// pairing is a device that joins a group: cbb pair on both devices.
type pairing struct {
	main, new *talk
	code      string // what went from one to the other
	name      string // by which the main device asks about the new one
}

// typeCode runs cbb pair -code on d and types code there.
func typeCode(ctx context.Context, d *Device, code string) (*talk, error) {
	t, err := startTalk(ctx, d, adminCmd(d)+" pair -code")
	if err != nil {
		return nil, err
	}
	if _, err = t.see(typesRE, joinTime); err == nil {
		err = t.say(code)
	}
	if err != nil {
		t.stop()
		return nil, noSudo(d, err)
	}
	return t, nil
}

// showPair runs cbb pair on d, which shows the code of the way w.
func showPair(ctx context.Context, d *Device, w way) (*talk, string, error) {
	t, err := startTalk(ctx, d, adminCmd(d)+" pair")
	if err != nil {
		return nil, "", err
	}
	code, err := w.showCode(t)
	if err != nil {
		t.stop()
		return nil, "", err
	}
	return t, code, nil
}

// startPairing brings the code from one device to the other and waits until
// the main device asks its person about the new one.
func startPairing(ctx context.Context, main, d *Device, w way) (*pairing, error) {
	shows, types := d, main
	if w == byMainLink {
		shows, types = main, d
	}
	p := &pairing{}
	showing, code, err := showPair(ctx, shows, w)
	if err != nil {
		return nil, err
	}
	typing, err := typeCode(ctx, types, code)
	if err != nil {
		showing.stop()
		return nil, err
	}
	p.code, p.main, p.new = code, typing, showing
	if w == byMainLink {
		p.main, p.new = showing, typing
	}
	if err := p.asked(); err != nil {
		p.stop()
		return p, err
	}
	return p, nil
}

// asked waits until the main device asks about the new one.
func (p *pairing) asked() error {
	m, err := p.main.see(asksRE, joinTime, p.new)
	if err != nil {
		return err
	}
	p.name = m[1]
	return nil
}

// admit says yes, and waits until both devices say that the new one is in.
func (p *pairing) admit() error {
	if err := p.main.say("y"); err != nil {
		return err
	}
	if _, err := p.main.see(inGroupRE, joinTime, p.new); err != nil {
		return err
	}
	return errors.Join(p.main.end(joinTime), p.new.end(joinTime))
}

// stop ends what still runs of the pairing.
func (p *pairing) stop() {
	p.main.stop()
	p.new.stop()
}

// pairBy admits the device d into main's group by the way w. It returns the
// code that it used, also when the joining failed after it.
func pairBy(ctx context.Context, main, d *Device, w way) (string, error) {
	p, err := startPairing(ctx, main, d, w)
	if p == nil {
		return "", err
	}
	defer p.stop()
	if err == nil {
		err = p.admit()
	}
	if err != nil {
		return p.code, fmt.Errorf("%s did not join %s's group by %s: %w", d.Name, main.Name, w, err)
	}
	return p.code, nil
}

// pairOne admits a device into the main device's group and returns the code it used:
// the digits of the new device, or, where mDNS does not find it, the line of
// the main device's QR code. It turns sync over the internet off there, which is on
// after a joining (fleet/Q1-on-after-joining): the cases are about the local network,
// and the one that needs a server turns it on.
func pairOne(ctx context.Context, main, d *Device) (string, error) {
	w := byDigits
	if d.Peer {
		w = byMainLink
	}
	code, err := pairBy(ctx, main, d, w)
	if err == nil {
		_, err = RunFor(ctx, d, adminCmd(d)+" global off", "", time.Minute)
	}
	return code, noSudo(d, err)
}

// codeForms are the forms in which a log could hold the code of a pairing.
func codeForms(code string) []string {
	if len(code) == 8 {
		return []string{code, code[:4] + " " + code[4:]}
	}
	return []string{code}
}
