// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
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

func TestWorkflowAsksWhetherAStoreIsLeftOut(t *testing.T) {
	root := repoPages(t)
	write(t, filepath.Join(root, skipFile), "appgallery\n")
	output := write(t, filepath.Join(t.TempDir(), "output"), "")
	t.Setenv("GITHUB_OUTPUT", output)
	for _, store := range []string{"appgallery", "rustore"} {
		if err := skippedCommand([]string{"-root", root, store}); err != nil {
			t.Fatal(err)
		}
	}
	got, err := os.ReadFile(output)
	if err != nil {
		t.Fatal(err)
	}
	if string(got) != "skipped=true\nskipped=false\n" {
		t.Fatalf("output %q", got)
	}
	if err := skippedCommand([]string{"-root", root, "sailfish"}); err == nil {
		t.Fatal("an unknown store was taken")
	}
}
