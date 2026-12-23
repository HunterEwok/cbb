// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestUpgrade: a computer that was in a group of 0.6 starts in none, with
// that group's records and keys erased and the settings of its own kept,
// and says so once.
func TestUpgrade(t *testing.T) {
	s := startService(t, "pi")
	s.stop()
	group := []string{"group.cbor", "keys.json", "local.json", "server-secret"}
	for _, name := range append([]string{"actions.json"}, group...) {
		if err := os.WriteFile(filepath.Join(s.dir, name), []byte("{}"), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	s = restartService(t, s)
	if st := s.status(t); st.Group != "" {
		t.Errorf("the device is still in the group %s", st.Group)
	}
	if !s.logged("was in a group of 0.6") {
		t.Error("the service did not say it erased the old group")
	}
	for _, name := range group {
		if _, err := os.Stat(filepath.Join(s.dir, name)); !os.IsNotExist(err) {
			t.Errorf("%s of the old group is still there: %v", name, err)
		}
	}
	if _, err := os.Stat(filepath.Join(s.dir, "actions.json")); err != nil {
		t.Errorf("the device's settings went: %v", err)
	}

	s = restartService(t, s)
	s.must(t, control.Header{Op: control.OpStatus}, "")
	if s.logged("was in a group of 0.6") {
		t.Error("the next start speaks of the old group again")
	}
}
