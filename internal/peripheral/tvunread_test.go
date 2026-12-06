// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package peripheral

import (
	"os"
	"path/filepath"
	"testing"
)

// TestUnreadableTVs checks that a TVs file that does not read sends no
// paste to any TV and lists none in the status: no TV is guessed.
func TestUnreadableTVs(t *testing.T) {
	h := &Host{Dir: t.TempDir(), Name: "Desk", Logf: t.Logf}
	if err := os.WriteFile(filepath.Join(h.Dir, "tvs.json"), []byte("{"), 0o600); err != nil {
		t.Fatal(err)
	}
	if got := h.TVStatus(); got != nil {
		t.Errorf("the status lists %+v", got)
	}
	if h.tvPastes() {
		t.Error("pastes go to a TV")
	}
	if res, ok := h.tvPaste("hello", true, false, func() bool { return true }); ok {
		t.Errorf("a paste went to a TV: %+v", res)
	}
}

// TestTVKindUnknown checks that a kind cbb has no name for is shown as
// written.
func TestTVKindUnknown(t *testing.T) {
	if got := tvKind("fridge"); got != "fridge" {
		t.Errorf("tvKind: %q", got)
	}
}
