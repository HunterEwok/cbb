// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package actions

import (
	"errors"
	"strings"
	"testing"
)

// TestWindowsCancelWithNothingPending: with no reboot or shutdown pending,
// cancel-shutdown is refused (AbortSystemShutdown fails with
// ERROR_NO_SHUTDOWN), and an action the PC has not is refused; neither
// shuts anything down.
func TestWindowsCancelWithNothingPending(t *testing.T) {
	r := Session()
	var ref *Refusal
	err := r.Run(t.Context(), Cancel)
	if !errors.As(err, &ref) {
		t.Fatalf("cancel with nothing pending: %v, want a refusal", err)
	}
	// A runner whose user may not shut the PC down is refused before.
	if !strings.Contains(ref.Reason, "no reboot or shutdown is pending") && !strings.Contains(ref.Reason, "may not shut this PC down") {
		t.Errorf("cancel with nothing pending: %q", ref.Reason)
	}
	if err := r.Run(t.Context(), "dance"); !errors.As(err, &ref) || !strings.Contains(ref.Reason, `no action "dance"`) {
		t.Errorf("an unknown action: %v", err)
	}
}
