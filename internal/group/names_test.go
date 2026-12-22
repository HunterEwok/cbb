// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package group

import (
	"strings"
	"testing"
)

// TestNames checks a quick action's name and a new device ID.
func TestNames(t *testing.T) {
	for name, ok := range map[string]bool{
		"lock": true, "a": true, "turn-off-2": true, strings.Repeat("a", MaxActionName): true,
		"": false, "2fa": false, "-x": false, "Lock": false, "a_b": false, "a b": false, strings.Repeat("a", MaxActionName+1): false,
	} {
		if ValidActionName(name) != ok {
			t.Errorf("ValidActionName(%q) = %v", name, !ok)
		}
	}
	a, b := NewDeviceID(), NewDeviceID()
	if a == b || len(a) != 32 || strings.Trim(string(a), "0123456789abcdef") != "" {
		t.Errorf("device IDs %q, %q", a, b)
	}
}
