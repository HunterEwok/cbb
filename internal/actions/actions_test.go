// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package actions

import (
	"os"
	"path/filepath"
	"testing"
)

// A refusal's reason is its error, word for word, as the sender gets it.
func TestRefusal(t *testing.T) {
	var err error = &Refusal{Reason: "the action lock is off on this device"}
	if err.Error() != "the action lock is off on this device" {
		t.Errorf("Refusal.Error() = %q", err.Error())
	}
}

// The user's own settings are in the cbb folder of the system's place for
// them.
func TestOwnDir(t *testing.T) {
	base, err := os.UserConfigDir()
	if err != nil {
		t.Skipf("no config folder here: %v", err)
	}
	if d, err := OwnDir(); err != nil || d != filepath.Join(base, "cbb") {
		t.Errorf("OwnDir() = %q, %v", d, err)
	}
}
