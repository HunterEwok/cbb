// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build unix

package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

// fakeCbb is a cbb on this computer whose copies all devices have at once; what
// runs before each, with its number in n, may hold the neighbour up or lose one.
func fakeCbb(t *testing.T, before string) *Device {
	d := here(t)
	dir := t.TempDir()
	script := "#!/bin/sh\ncd " + dir + "\n" +
		"if [ \"$1\" = paste ]; then cat clip; exit; fi\n" +
		"n=$(($(cat n 2>/dev/null || echo 0) + 1)); echo $n >n\ncat >new\n" + before + "\nmv new clip\n"
	if err := os.WriteFile(filepath.Join(dir, "cbb"), []byte(script), 0o700); err != nil {
		t.Fatal(err)
	}
	t.Setenv("PATH", dir+string(os.PathListSeparator)+os.Getenv("PATH"))
	return d
}

// A neighbour that the computer holds up for five seconds, longer than a device
// waits for an answer, makes the copies later, and none is lost. A lot whose
// last copy never comes ends the case.
func TestCopiesTo(t *testing.T) {
	t.Run("held up", func(t *testing.T) {
		d := fakeCbb(t, `[ $n != 8 ] || { (sleep 5; mv held clip) >/dev/null 2>&1 & mv new held; exit 0; }`)
		start := time.Now()
		if err := copiesTo(t.Context(), d, d, 2*atATime, time.Minute); err != nil {
			t.Error(err)
		}
		if took := time.Since(start); took < 5*time.Second {
			t.Errorf("nothing was held up: %s", took)
		}
	})
	t.Run("lost", func(t *testing.T) {
		d := fakeCbb(t, `[ $n != 16 ] || exit 0`)
		err := copiesTo(t.Context(), d, d, 3*atATime, 4*time.Second)
		if err == nil || !strings.Contains(err.Error(), "copy 16 of 24 of here did not reach here") {
			t.Errorf("a lost copy: %v", err)
		}
	})
	t.Run("not made", func(t *testing.T) {
		d := fakeCbb(t, `[ $n != 3 ] || exit 1`)
		if err := copiesTo(t.Context(), d, d, atATime, time.Minute); err == nil {
			t.Error("a copy that cbb refused counts")
		}
	})
}
