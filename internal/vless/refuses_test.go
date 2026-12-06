// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package vless

import (
	"net/netip"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/tunnel"
)

// TestListenRefuses checks that the forwarder's side starts only on an
// XHTTP path of its own, with no group's part, and on an address it can
// read; nothing is started otherwise.
func TestListenRefuses(t *testing.T) {
	to := netip.MustParseAddrPort("127.0.0.1:9")
	for name, c := range map[string]struct {
		cfg  ServerConfig
		want string
	}{
		"no path":            {ServerConfig{Listen: "127.0.0.1:0", Path: "x", To: to}, "is not a path"},
		"a group's part":     {ServerConfig{Listen: "127.0.0.1:0", Path: "/abcdefgh/0123456789abcdef", To: to}, "has a group's part"},
		"no port":            {ServerConfig{Listen: "127.0.0.1", Path: "/abcdefgh", To: to}, "vless: "},
		"a port too large":   {ServerConfig{Listen: "127.0.0.1:70000", Path: "/abcdefgh", To: to}, "vless: "},
		"a host by name":     {ServerConfig{Listen: "localhost:3276", Path: "/abcdefgh", To: to}, "vless: "},
		"not this machine's": {ServerConfig{Listen: "203.0.113.1:0", Path: "/abcdefgh", To: to}, "vless: "},
	} {
		s, err := Listen(c.cfg)
		if err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s: %v, want %q", name, err, c.want)
		}
		if s != nil {
			t.Errorf("%s: a server started", name)
		}
	}
}

// TestListenAddrAnyHost checks that an address without a host listens on
// every IPv4 address, as net.Listen does.
func TestListenAddrAnyHost(t *testing.T) {
	if a, err := listenAddr(":3276"); err != nil || a != netip.MustParseAddrPort("0.0.0.0:3276") {
		t.Errorf("listenAddr: %v, %v", a, err)
	}
}

// TestDialRefusesABadLink checks that a client's ways start only for a
// link that can work.
func TestDialRefusesABadLink(t *testing.T) {
	bad := tunnel.VLESS{Transport: "reality"}
	if c, err := Dial(bad); err == nil || c != nil {
		t.Errorf("Dial: %v", err)
	}
	if m, err := DialMirror(bad); err == nil || m != nil {
		t.Errorf("DialMirror: %v", err)
	}
}
