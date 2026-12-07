// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"slices"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/actions"
	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/remotepaste"
)

// joinFull pairs a Rust member with the root's code window as a full
// member named rust and returns its state folder.
func joinFull(t *testing.T, bin string, root *testService) string {
	t.Helper()
	// Home pairing of 0.6: the window's QR link, as joinAloneAs gives it.
	return joinAloneAs(t, bin, root, "rust", nil)
}

// TestAloneAdminCommands checks the commands an admin Rust service signs
// for another device: a quick action, a paste, and turning remote paste
// and the quick actions off there, one device or all.
func TestAloneAdminCommands(t *testing.T) {
	bin := aloneBin(t)
	cli := cbbCLI(t)
	var h hub
	runner := newFakeRunner(t, nil)
	desk := startService(t, &h, "desk")
	clock := newTestClock(t, 0) // deck's, for its limit of one action a second
	deck := startEnv(t, &h, "deck", runner.env(), clock.env())
	pairWith(t, desk, deck)
	dir := joinFull(t, bin, desk)
	rust := startAlone(t, bin, dir, "-no-mdns", "-no-listen", "-peer", desk.addr(), "-peer", deck.addr())
	waitFor(t, "the Rust member connected to both", func() bool {
		st, err := rust.do(t, control.Header{Op: control.OpStatus}, "")
		return err == nil && st.Status != nil && len(st.Status.Peers) == 2
	})
	waitFor(t, "the deck has the Rust member", func() bool { return len(deck.status(t).Peers) == 2 })
	if _, err := rust.do(t, control.Header{Op: control.OpActionOn, Device: "deck", Name: actions.Lock}, ""); err == nil || !strings.Contains(err.Error(), "only an admin") {
		t.Errorf("an action from a member that is no admin: %v", err)
	}
	adminOn(t, cli, desk, "rust")
	// The deck takes a command only from a key its records name: one
	// signed before the root's new record reaches it goes unanswered, as
	// any unknown signer's (commands::accept_member in the core), and the
	// Rust member waits for it longer than this test reads.
	waitFor(t, "the deck lists the Rust member as an admin", func() bool {
		return slices.ContainsFunc(deck.devices(t), func(d control.Device) bool { return d.Name == "rust" && d.Admin })
	})
	if _, err := deck.do(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{{Name: actions.Lock, On: true}}}, ""); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "the Rust admin locks the deck", func() bool {
		_, err := rust.do(t, control.Header{Op: control.OpActionOn, Device: "deck", Name: actions.Lock}, "")
		if err != nil && !strings.Contains(err.Error(), "only an admin") {
			t.Fatalf("cbb action lock -on deck: %v", err)
		}
		return err == nil
	})
	if got := runner.took(); !slices.Equal(got, []string{actions.Lock}) {
		t.Errorf("the deck ran %v", got)
	}
	if _, err := rust.do(t, control.Header{Op: control.OpActionOn, Device: "rust", Name: actions.Lock}, ""); err == nil || !strings.Contains(err.Error(), "another device") {
		t.Errorf("an action on itself: %v", err)
	}

	// A paste reaches the deck sealed, whose remote paste is on from the
	// join (D-152) with nothing there that pastes.
	if _, err := rust.do(t, control.Header{Op: control.OpPasteOn, Device: "deck", Kind: control.KindSecret}, "hello"); err == nil || !strings.Contains(err.Error(), "nothing on this device can paste") {
		t.Errorf("a paste on the deck: %v", err)
	}
	if _, err := rust.do(t, control.Header{Op: control.OpPasteOn, Device: "deck"}, "\x01"); err == nil || !strings.Contains(err.Error(), "nothing to paste") {
		t.Errorf("an empty paste: %v", err)
	}

	// Off on the deck, then on every device.
	if _, err := deck.do(t, control.Header{Op: control.OpReceive, Name: "on"}, ""); err != nil {
		t.Fatal(err)
	}
	if _, err := rust.do(t, control.Header{Op: control.OpReceive, Name: "off", Device: "deck"}, ""); err != nil {
		t.Fatal(err)
	}
	if set, err := remotepaste.Load(deck.dir); err != nil || set.On {
		t.Errorf("remote paste on the deck: %+v, %v", set, err)
	}
	clock.nextSecond(t)
	if _, err := rust.do(t, control.Header{Op: control.OpPasteOn, Device: "deck"}, "hello"); err == nil || !strings.Contains(err.Error(), "remote paste is off on this device") {
		t.Errorf("a paste on the deck with remote paste off: %v", err)
	}
	if _, err := rust.do(t, control.Header{Op: control.OpReceive, Name: "on", Device: "deck"}, ""); err == nil || !strings.Contains(err.Error(), "own user") {
		t.Errorf("remote paste on for another device: %v", err)
	}
	if _, err := rust.do(t, control.Header{Op: control.OpActionOff, All: true}, ""); err != nil {
		t.Fatal(err)
	}
	if set, err := actions.Load(deck.dir); err != nil || len(set.On()) != 0 {
		t.Errorf("the deck's actions after cbb action off -all: %v, %v", set.On(), err)
	}
	clock.nextSecond(t) // one action a second from one sender
	if _, err := rust.do(t, control.Header{Op: control.OpActionOn, Device: "deck", Name: actions.Lock}, ""); err == nil || !strings.Contains(err.Error(), "is off on this device") {
		t.Errorf("an action turned off: %v", err)
	}
}

// TestAloneOwnActions checks the user's own quick actions on the Rust
// service: added with a program by its full path, run by CBB's agent in the
// user's session at an admin's command, and removed again.
func TestAloneOwnActions(t *testing.T) {
	bin := aloneBin(t)
	var h hub
	pi := startService(t, &h, "pi")
	dir := joinAlone(t, bin, pi)
	clock := newTestClock(t, 0) // the small device's, for its limit of one action a second
	small := startAloneEnv(t, bin, dir, []string{clock.env()}, "-no-mdns", "-no-listen", "-peer", pi.addr())
	waitFor(t, "connected", func() bool { return len(pi.status(t).Peers) == 1 && len(small.status(t).Peers) == 1 })
	set := func(a control.Action) error {
		_, err := small.do(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{a}}, "")
		return err
	}
	for _, c := range []struct {
		a    control.Action
		want string
	}{
		{control.Action{Name: actions.Lock, On: true, Command: []string{"/bin/true"}}, "is a preset"},
		{control.Action{Name: "backup", On: true, Command: []string{"backup.sh"}}, "full path"},
		{control.Action{Name: "backup", On: true}, "has no action"},
	} {
		if err := set(c.a); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%+v: %v, want %q", c.a, err, c.want)
		}
	}
	prog := "/usr/local/bin/backup"
	if err := set(control.Action{Name: "backup", On: true, Command: []string{prog, "--quick"}}); err != nil {
		t.Fatal(err)
	}
	if a := small.status(t).Actions; !slices.ContainsFunc(a, func(a control.Action) bool {
		return a.Name == "backup" && a.On && strings.Join(a.Command, " ") == prog+" --quick"
	}) {
		t.Fatalf("the status lists %+v", a)
	}
	run := func() error {
		clock.nextSecond(t) // one action a second from one sender
		_, err := pi.do(t, control.Header{Op: control.OpActionOn, Device: "small", Name: "backup"}, "")
		return err
	}
	if err := run(); err == nil || !strings.Contains(err.Error(), "agent running") {
		t.Errorf("an action without the agent: %v", err)
	}

	w := small.dial(t)
	defer func() { _ = w.Close() }()
	if _, err := w.Do(&control.Message{Header: control.Header{Op: control.OpWatch, Act: true}}); err != nil {
		t.Fatal(err)
	}
	got := make(chan *control.Message, 2)
	refuse := make(chan string, 1)
	refuse <- ""
	go func() {
		for {
			m, err := w.Receive()
			if err != nil {
				return
			}
			if m.Op == control.OpAct {
				got <- m
				why := <-refuse
				_ = w.Send(&control.Message{Header: control.Header{Op: control.OpActed, Seq: m.Seq, Error: why, Refused: why != ""}})
			}
		}
	}()
	if err := run(); err != nil {
		t.Fatal(err)
	}
	if m := <-got; m.Name != "backup" || strings.Join(m.Command, " ") != prog+" --quick" {
		t.Errorf("the agent got %+v", m.Header)
	}
	refuse <- "the session is locked"
	if err := run(); err == nil || !strings.Contains(err.Error(), "refused it: the session is locked") {
		t.Errorf("an action the agent refused: %v", err)
	}
	<-got

	// Disabling keeps the command; removing takes it away, and a preset
	// stays.
	if err := set(control.Action{Name: "backup"}); err != nil {
		t.Fatal(err)
	}
	if a, err := actions.Load(dir); err != nil || a.Get("backup").On || len(a.Get("backup").Command) != 2 {
		t.Errorf("after disable: %+v, %v", a, err)
	}
	if _, err := small.do(t, control.Header{Op: control.OpActionDel, Name: actions.Lock}, ""); err == nil || !strings.Contains(err.Error(), "is a preset") {
		t.Errorf("removing a preset: %v", err)
	}
	if _, err := small.do(t, control.Header{Op: control.OpActionDel, Name: "backup"}, ""); err != nil {
		t.Fatal(err)
	}
	if err := run(); err == nil || !strings.Contains(err.Error(), "has no action") {
		t.Errorf("a removed action: %v", err)
	}
}
