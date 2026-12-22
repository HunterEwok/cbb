// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package service

import (
	"errors"
	"slices"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/blekeyboard"
	"github.com/HunterEwok/cbb/internal/blekeyboard/bluetest"
	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/group"
	"github.com/HunterEwok/cbb/internal/keyboard"
	"github.com/HunterEwok/cbb/internal/peripheral"
)

// TestKeyboard: cbb keyboard on a Linux computer, against a fake BlueZ: on,
// visible, typing, a target of remote pastes, and off.
func TestKeyboard(t *testing.T) {
	f := bluetest.Start(t)
	deck := startInGroup(t, "deck", "CBB_TEST_BLUEZ="+f.Addr)

	// A Linux computer with cbb-helper can be the keyboard, so its status
	// shows one, off.
	if k := deck.status(t).Keyboard; k == nil || k.On || k.Layout != "us" {
		t.Fatalf("before on: %+v", k)
	}
	if _, err := deck.do(t, control.Header{Op: control.OpKeyboard, Name: "on", Keyboard: &control.Keyboard{Layout: "de"}}, ""); err == nil {
		t.Error("a layout that does not exist was taken")
	}
	m := deck.must(t, control.Header{Op: control.OpKeyboard, Name: "on", Keyboard: &control.Keyboard{Layout: "us", Rate: 60, Pastes: true}}, "")
	if k := m.Status.Keyboard; k == nil || !k.On || k.Layout != "us" || k.Rate != 60 || !k.Pastes || k.Connected {
		t.Fatalf("after on: %+v", k)
	}
	deck.refused(t, control.Header{Op: control.OpKeyboard, Name: "type"}, "hi", "no device is connected")
	deck.must(t, control.Header{Op: control.OpKeyboard, Name: "pair"}, "")
	if k := deck.status(t).Keyboard; k.VisibleUntilMS == 0 {
		t.Errorf("not visible after pair: %+v", k)
	}

	reports, stop := f.Subscribe(t)
	deck.must(t, control.Header{Op: control.OpKeyboard, Name: "type"}, "ok\r\n")
	rs, _ := keyboard.US.Reports("ok\n")
	for i, want := range rs {
		select {
		case v := <-reports:
			if !slices.Equal(v, want[:]) {
				t.Fatalf("report %d: %x, want %x", i, v, want)
			}
		case <-time.After(5 * time.Second):
			t.Fatalf("report %d did not come", i)
		}
	}
	stop()

	deck.must(t, control.Header{Op: control.OpReceive, Name: "on"}, "")
	if p := deck.status(t).Paste; !slices.Contains(p.Targets, peripheral.TargetKeyboard) {
		t.Errorf("the paste targets: %v", p.Targets)
	}
	m = deck.must(t, control.Header{Op: control.OpKeyboard, Name: "off"}, "")
	if k := m.Status.Keyboard; k.On || k.Pastes {
		t.Errorf("after off: %+v", k)
	}
}

// TestKeyboardNoGroup: a computer in no group is a keyboard too, and its
// replies say how the keyboard stands, as cbb keyboard prints them.
func TestKeyboardNoGroup(t *testing.T) {
	f := bluetest.Start(t)
	deck := startService(t, "deck", "CBB_TEST_BLUEZ="+f.Addr)
	m := deck.must(t, control.Header{Op: control.OpKeyboard, Name: "on", Keyboard: &control.Keyboard{Layout: "us"}}, "")
	if k := m.Status.Keyboard; k == nil || !k.On || k.Layout != "us" {
		t.Fatalf("after on: %+v", k)
	}
}

// The quick action keyboard-layout moves the keyboard to the next layout,
// and refuses while the keyboard is off.
func TestNextKeyboardLayout(t *testing.T) {
	dir := t.TempDir()
	s := &peripheral.Host{Dir: dir, OS: group.OSLinux, Logf: t.Logf}
	var r *peripheral.Refusal
	if err := s.NextKeyboardLayout(); !errors.As(err, &r) {
		t.Fatalf("with the keyboard off: %v", err)
	}
	if err := blekeyboard.Save(dir, blekeyboard.Settings{On: true, Layout: keyboard.US}); err != nil {
		t.Fatal(err)
	}
	for _, want := range []keyboard.Layout{keyboard.RU, keyboard.US} {
		if err := s.NextKeyboardLayout(); err != nil {
			t.Fatal(err)
		}
		if set, _ := blekeyboard.Load(dir); set.Layout != want || !set.On {
			t.Errorf("after the action: %+v, want the layout %s", set, want)
		}
	}
}
