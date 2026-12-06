// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"context"
	"errors"
	"strings"
	"sync"
	"testing"
)

// clearFails is a fakeBoard that cannot give its secret up.
type clearFails struct{ *fakeBoard }

func (clearFails) ClearIfUnchanged() error { return errors.New("the clipboard is locked") }

// targetBoard is a board that pastes too, into the target it names.
type targetBoard struct {
	*fakeBoard
	name string
}

func (b targetBoard) Target() string { return b.name }
func (targetBoard) Inject(context.Context, string, string, bool, bool) error {
	return nil
}

// TestExpiryEdges checks that no expiry does nothing, that a secret with
// no timer of the tests' gives itself up on the real clock, and that a
// secret that cannot be given up is logged.
func TestExpiryEdges(t *testing.T) {
	var none *expiry
	none.set(true, 0)
	none.now()

	b := newBoard()
	if err := b.Write("s", true); err != nil {
		t.Fatal(err)
	}
	<-b.writes
	e := &expiry{b: b, logf: t.Logf}
	e.set(true, 0)
	if gave := <-b.cleared; !gave {
		t.Error("the expired secret stayed")
	}

	var mu sync.Mutex
	var lines []string
	logf := func(f string, a ...any) {
		mu.Lock()
		defer mu.Unlock()
		lines = append(lines, f)
	}
	(&expiry{b: clearFails{newBoard()}, logf: logf}).clear()
	if len(lines) != 1 || !strings.Contains(lines[0], "giving up an expired secret") {
		t.Errorf("logged %q", lines)
	}
}

// TestTargetOfTheBoard checks that a board which pastes is the target
// when no other is given and it names one, and never when it names
// none; a Refusal reads as its reason.
func TestTargetOfTheBoard(t *testing.T) {
	b := targetBoard{newBoard(), "desktop"}
	if got := (Config{Board: b}).target(); got == nil || got.Target() != "desktop" {
		t.Errorf("a board that pastes: %v", got)
	}
	if got := (Config{Board: targetBoard{newBoard(), ""}}).target(); got != nil {
		t.Errorf("a board that names no target: %v", got)
	}
	if got := (Config{Board: newBoard()}).target(); got != nil {
		t.Errorf("a board that does not paste: %v", got)
	}
	var err error = &Refusal{Reason: "the session is locked", Why: WhyLocked}
	if err.Error() != "the session is locked" {
		t.Errorf("Refusal: %q", err)
	}
}
