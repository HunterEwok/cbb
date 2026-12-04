// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"path/filepath"
	"strings"
	"testing"
)

func TestReleaseLeavesStoresOut(t *testing.T) {
	f := setupRuStore(t)
	root := repoPages(t)
	write(t, filepath.Join(root, skipFile), "# a comment\nrustore  waiting for RuStore's answer\n")
	aab := write(t, filepath.Join(t.TempDir(), "cbb.aab"), "bundle")
	if err := rustoreCommand([]string{"-root", root, aab}); err != nil {
		t.Fatal(err)
	}
	if len(f.log) != 0 {
		t.Fatalf("a store the release leaves out was called: %v", f.log)
	}
	// -skip leaves one out without the file.
	if out, err := leftOut(repoPages(t), "appstore", "play,appstore"); !out || err != nil {
		t.Fatalf("-skip: %v %v", out, err)
	}
	if out, err := leftOut(repoPages(t), "play", ""); out || err != nil {
		t.Fatalf("nothing left out: %v %v", out, err)
	}
	write(t, filepath.Join(root, skipFile), "sailfish no API\n")
	if _, err := readSkips(root); err == nil || !strings.Contains(err.Error(), `"sailfish" is no store`) {
		t.Fatalf("an unknown store: %v", err)
	}
}
