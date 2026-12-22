// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"runtime"
	"slices"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/actions"
	"github.com/HunterEwok/cbb/internal/control"
)

// action is the quick action name as the status shows it.
func (s *testService) action(t *testing.T, name string) *control.Action {
	t.Helper()
	all := s.status(t).Actions
	i := slices.IndexFunc(all, func(a control.Action) bool { return a.Name == name })
	if i < 0 {
		return nil
	}
	return &all[i]
}

// TestQuickActions: a computer in a group offers the presets, and its user
// turns each off and on, for whom and with which keys; a restart keeps it.
func TestQuickActions(t *testing.T) {
	deck := startInGroup(t, "deck")
	set := func(a control.Action) {
		t.Helper()
		deck.must(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{a}}, "")
	}
	set(control.Action{Name: actions.Lock, On: true})
	if a := deck.action(t, actions.Lock); a == nil || !a.On {
		t.Fatalf("lock after it was turned on: %+v", a)
	}
	set(control.Action{Name: actions.Lock})
	set(control.Action{Name: actions.Reboot, On: true, AnyKey: true, By: []string{actions.ByPhone}})
	deck.refused(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{{Name: "format-disk", On: true}}}, "", "has no action")

	deck = restartService(t, deck)
	if a := deck.action(t, actions.Lock); a == nil || a.On {
		t.Errorf("lock after it was turned off: %+v", a)
	}
	if a := deck.action(t, actions.Reboot); a == nil || !a.On || !a.AnyKey || !slices.Equal(a.By, []string{actions.ByPhone}) {
		t.Errorf("reboot after it was set: %+v", a)
	}
}

// TestOwnActions: the user's own action is a program with its arguments,
// which the status lists, disabling keeps and removing takes away; a preset
// is not replaced and not removed.
func TestOwnActions(t *testing.T) {
	deck := startInGroup(t, "deck")
	set := func(a control.Action) error {
		_, err := deck.do(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{a}}, "")
		return err
	}
	for _, c := range []struct {
		a    control.Action
		want string
	}{
		{control.Action{Name: actions.Lock, On: true, Command: []string{"/bin/true"}}, "is a preset"},
		{control.Action{Name: "backup", On: true, Command: []string{"backup.sh"}}, "full path"},
		{control.Action{Name: "Backup", On: true, Command: []string{"/bin/true"}}, "not an action's name"},
		{control.Action{Name: "backup", On: true}, "has no action"},
	} {
		if err := set(c.a); err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%+v: %v, want %q", c.a, err, c.want)
		}
	}
	prog := "/usr/local/bin/backup"
	if runtime.GOOS == "windows" {
		prog = `C:\Tools\backup.exe`
	}
	if err := set(control.Action{Name: "backup", On: true, Command: []string{prog, "--quick"}}); err != nil {
		t.Fatal(err)
	}
	if own := deck.action(t, "backup"); own == nil || !own.On || strings.Join(own.Command, " ") != prog+" --quick" {
		t.Fatalf("the status lists %+v", own)
	}

	// The agent that runs them in the session is taken as one.
	w := deck.dial(t)
	defer func() { _ = w.Close() }()
	if _, err := w.Do(&control.Message{Header: control.Header{Op: control.OpWatch, Act: true}}); err != nil {
		t.Fatal(err)
	}

	if err := set(control.Action{Name: "backup"}); err != nil {
		t.Fatal(err)
	}
	if a, err := actions.Load(deck.dir); err != nil || a.Get("backup").On || len(a.Get("backup").Command) != 2 {
		t.Errorf("after disable: %+v, %v", a, err)
	}
	deck.refused(t, control.Header{Op: control.OpActionDel, Name: actions.Lock}, "", "is a preset")
	deck.must(t, control.Header{Op: control.OpActionDel, Name: "backup"}, "")
	if a := deck.action(t, "backup"); a != nil {
		t.Errorf("after remove: %+v", a)
	}
}
