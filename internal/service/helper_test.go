// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"os"
	"path/filepath"
	"testing"
	"time"
)

// TestAloneHelper: the service starts cbb-helper as its child, which says
// hello over its inherited pipes, and the helper ends with the service
// (docs/design.md, "The service and its helper").
func TestAloneHelper(t *testing.T) {
	helper := buildHelper(t)
	s := startService(t, "pi", "CBB_HELPER="+helper)
	waitUpTo(t, 20*time.Second, "the service says that cbb-helper runs", func() bool { return s.logged("cbb-helper runs: cbb ") })
	if !running(helper) {
		t.Fatal("cbb-helper does not run beside the service")
	}
	s.stop()
	waitFor(t, "cbb-helper ended with the service", func() bool { return !running(helper) })
}

// running says whether a process runs the program at path.
func running(path string) bool {
	procs, _ := filepath.Glob("/proc/[0-9]*/exe")
	for _, p := range procs {
		if exe, err := os.Readlink(p); err == nil && exe == path {
			return true
		}
	}
	return false
}
