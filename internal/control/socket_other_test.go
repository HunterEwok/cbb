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
// on Linux, and in /var/run where there is no /run (FreeBSD, OpenWrt); a
// rootless install keeps it in the user's runtime directory.
func TestDefaultSocket(t *testing.T) {
	want := "/var/run/cbb/control.sock"
	switch {
	case rootless.Is():
		want = rootless.Socket()
	case runtime.GOOS == "linux" && !openwrt.Is():
		want = "/run/cbb/control.sock"
	}
	if got := defaultSocket(); got != want {
		t.Errorf("defaultSocket() = %q, want %q", got, want)
	}
}
