// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !darwin && !windows

package control

import (
	"runtime"
	"testing"

	"github.com/HunterEwok/cbb/internal/openwrt"
	"github.com/HunterEwok/cbb/internal/rootless"
)

// The service's socket is in the runtime directory systemd makes for it
// on Linux, and in /var/run where there is no /run (FreeBSD, OpenWrt).
func TestDefaultSocket(t *testing.T) {
	if rootless.Is() {
		t.Skip("a rootless install keeps its socket in the user's runtime directory")
	}
	want := "/var/run/cbb/control.sock"
	if runtime.GOOS == "linux" && !openwrt.Is() {
		want = "/run/cbb/control.sock"
	}
	if got := defaultSocket(); got != want {
		t.Errorf("defaultSocket() = %q, want %q", got, want)
	}
}
