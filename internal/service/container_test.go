// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestContainerHoldsNoKeys: a computer in a container makes no group, whose
// keys an image could carry away, unless its user allows it with
// CBB_KEYS_IN_FILE=yes.
func TestContainerHoldsNoKeys(t *testing.T) {
	nas := startService(t, "nas", "CBB_CONTAINER=docker")
	_, err := nas.do(t, control.Header{Op: control.OpNew}, "")
	if err == nil || !strings.Contains(err.Error(), "container") || !strings.Contains(err.Error(), "CBB_KEYS_IN_FILE=yes") {
		t.Fatalf("cbb new in a container: %v", err)
	}
	allowed := startService(t, "nas2", "CBB_CONTAINER=docker", "CBB_KEYS_IN_FILE=yes")
	if _, err := allowed.do(t, control.Header{Op: control.OpNew}, ""); err != nil && strings.Contains(err.Error(), "container") {
		t.Fatalf("cbb new in a container that may: %v", err)
	}
}

// TestRootlessHoldsNoKeys: a rootless install (D-79) makes no group, and
// nothing allows it.
func TestRootlessHoldsNoKeys(t *testing.T) {
	box := startService(t, "box", "CBB_ROOTLESS=1", "CBB_KEYS_IN_FILE=yes")
	box.refused(t, control.Header{Op: control.OpNew}, "", "without root")
}
