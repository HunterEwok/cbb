// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestAloneServiceFlags: the service takes -state and -socket after the
// command, as launchd's plist, FreeBSD's rc script and OpenWrt's init script
// pass them, and -user only as root.
func TestAloneServiceFlags(t *testing.T) {
	bin := rustService(t)
	dir := t.TempDir()
	socket := filepath.Join(dir, "c.sock")
	s := &testService{name: "small"}
	cmd := exec.Command(bin, "service", "-state", filepath.Join(dir, "state"), "-socket", socket)
	cmd.Stdout, cmd.Stderr = testWriter{t, "small: ", s}, testWriter{t, "small: ", s}
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	done := make(chan error, 1)
	go func() { done <- cmd.Wait() }()
	defer func() {
		_ = cmd.Process.Signal(os.Interrupt)
		if err := <-done; err != nil {
			t.Logf("small: it ended: %v", err)
		}
	}()
	waitFor(t, "the control socket at -socket", func() bool {
		c, err := control.Dial(socket)
		if err != nil {
			return false
		}
		_ = c.Close()
		return true
	})
	if _, err := os.Stat(filepath.Join(dir, "state")); err != nil {
		t.Errorf("no state directory at -state: %v", err)
	}

	if os.Geteuid() != 0 {
		out, err := exec.Command(bin, "service", "-state", t.TempDir(), "-socket", filepath.Join(t.TempDir(), "c.sock"), "-user", "nobody").CombinedOutput()
		if err == nil || !strings.Contains(string(out), "-user needs root") {
			t.Errorf("-user without root: %v\n%s", err, out)
		}
	}
}
