// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !windows

package agent

import (
	"path/filepath"
	"testing"
)

func TestDownloads(t *testing.T) {
	home := t.TempDir()
	t.Setenv("HOME", home)
	if got, want := Downloads(), filepath.Join(home, "Downloads", "CBB"); got != want {
		t.Errorf("files go to %q, want %q", got, want)
	}
}
