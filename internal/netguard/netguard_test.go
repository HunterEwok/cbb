// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package netguard

import (
	"context"
	"errors"
	"net"
	"testing"
)

func TestControlHome(t *testing.T) {
	for addr, home := range map[string]bool{
		"127.0.0.1:8764":         true,
		"[::1]:8764":             true,
		"192.168.0.10:8764":      true,
		"10.1.2.3:8764":          true,
		"172.16.5.4:8764":        true,
		"169.254.1.1:8764":       true,
		"[fe80::1%eth0]:8764":    true,
		"[fd00::1]:8764":         true,
		"224.0.0.251:5353":       true,
		"[ff02::fb]:5353":        true,
		"[::ffff:10.0.0.1]:8764": true,
		"203.0.113.9:8764":       false,
		"100.64.0.1:8764":        false,
		"[2001:db8::1]:8764":     false,
		"[::ffff:8.8.8.8]:8764":  false,
		"example.com:8764":       false,
	} {
		if err := ControlHome("tcp", addr, nil); (err == nil) != home || (err != nil && !errors.Is(err, ErrNotHome)) {
			t.Errorf("ControlHome(%s) = %v, want allowed %v", addr, err, home)
		}
	}
}

// A dialer with ControlHome refuses before any packet leaves.
func TestDialer(t *testing.T) {
	d := net.Dialer{Control: ControlHome}
	if _, err := d.DialContext(context.Background(), "tcp", "203.0.113.9:8764"); !errors.Is(err, ErrNotHome) {
		t.Fatalf("dial: %v", err)
	}
}

func TestCGNAT(t *testing.T) {
	t.Cleanup(func() { SetCGNAT(false) })
	SetCGNAT(true)
	for addr, home := range map[string]bool{"100.64.0.1:8764": true, "100.127.255.254:8764": true, "100.128.0.1:8764": false, "[::ffff:100.100.1.1]:1": true} {
		if (ControlHome("tcp", addr, nil) == nil) != home {
			t.Errorf("with CGNAT: %s home %v", addr, !home)
		}
	}
}
