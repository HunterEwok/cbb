// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// leaveOn runs cbb leave on s, whose service then runs on in no group.
func leaveOn(t *testing.T, s *testService) {
	t.Helper()
	if out, code := s.run(t, "", "leave", "-yes"); code != 0 {
		t.Fatalf("cbb leave on %s exited with %d: %s", s.name, code, out)
	}
	if w := s.why(t); w.Code != "not_in_group" {
		t.Errorf("after leave: %+v", w)
	}
	s.env = nil // it stays out of the test group
}

// TestLeave: a device leaves its group. The others hear of it and list it
// no more, its records and what belongs to the group go, its other settings
// stay, and the host does not leave.
func TestLeave(t *testing.T) {
	host, one := startTwo(t)
	host.refused(t, control.Header{Op: control.OpLeave}, "", "")

	one.must(t, control.Header{Op: control.OpReceive, Name: "on"}, "")
	one.must(t, control.Header{Op: control.OpActionSet, Actions: []control.Action{{Name: "lock", On: true}}}, "")
	one.must(t, control.Header{Op: control.OpConfig, Name: "max-copy", Value: "2MiB"}, "")
	env := one.env
	leaveOn(t, one)

	waitFor(t, "the host says that the device left", func() bool {
		for _, n := range host.status(t).Notices {
			if n.Kind == "device_left" {
				return true
			}
		}
		return false
	})
	if len(host.status(t).Peers) != 0 {
		t.Errorf("the host is connected to the device that left")
	}
	one = restartService(t, one)
	if w := one.why(t); w.Code != "not_in_group" {
		t.Fatalf("after leave and a restart: %+v", w)
	}
	one.refused(t, control.Header{Op: control.OpLeave}, "", "in no group")

	// In a group anew, nobody may do more here than its user allows now.
	one.env = env
	one = restartService(t, one)
	st := one.status(t)
	if st.Paste == nil || st.Paste.On || one.action(t, "lock").On {
		t.Errorf("remote paste or an action stayed on: %+v, %+v", st.Paste, st.Actions)
	}
	if st.Media == nil || st.Media.MaxCopy != 2<<20 {
		t.Errorf("the largest copy after leave: %+v", st.Media)
	}
}

// TestLeaveDamaged: a device whose records do not open leaves all the same.
func TestLeaveDamaged(t *testing.T) {
	pi := startInGroup(t, "pi")
	pi.stop()
	if err := os.WriteFile(filepath.Join(pi.dir, "bus", "index"), []byte("damaged"), 0o600); err != nil {
		t.Fatal(err)
	}
	pi = restartService(t, pi)
	if w := pi.why(t); w.Code != "damaged" {
		t.Fatalf("with damaged records: %+v", w)
	}
	leaveOn(t, pi)
	pi = restartService(t, pi)
	if w := pi.why(t); w.Code != "not_in_group" {
		t.Fatalf("after leave and a restart: %+v", w)
	}
}
