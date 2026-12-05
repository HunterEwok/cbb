// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build unix

package mediafile

import (
	"path/filepath"
	"strings"
	"syscall"
	"testing"
)

// TestCollectRefusesSpecialFile: a path that is neither a file nor a
// folder, such as a named pipe, is refused when the user copies it.
func TestCollectRefusesSpecialFile(t *testing.T) {
	fifo := filepath.Join(t.TempDir(), "pipe")
	if err := syscall.Mkfifo(fifo, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, _, err := Collect([]string{fifo}); err == nil || !strings.Contains(err.Error(), "not a file or a folder") {
		t.Errorf("a named pipe: %v", err)
	}
}
