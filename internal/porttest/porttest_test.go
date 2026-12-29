// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build unix

package porttest

import (
	"fmt"
	"net"
	"testing"
)

// TestHold: a held port refuses connections and other holders, and takes one
// listener after another.
func TestHold(t *testing.T) {
	port, release, err := Hold(2)
	if err != nil {
		t.Fatal(err)
	}
	for _, p := range []int{port, port + 1} {
		at := fmt.Sprintf("127.0.0.1:%d", p)
		if again, err := hold(p, 1); err == nil {
			again()
			t.Errorf("%s was held twice", at)
		}
		for range 2 {
			if c, err := net.Dial("tcp", at); err == nil {
				_ = c.Close()
				t.Errorf("somebody is at %s", at)
			}
			l, err := net.Listen("tcp", at)
			if err != nil {
				t.Fatalf("no listener opens beside the holder: %v", err)
			}
			c, err := net.Dial("tcp", at)
			if err != nil {
				t.Fatal(err)
			}
			_, _ = c.Close(), l.Close()
		}
	}
	release()
	free, err := hold(port, 2)
	if err != nil {
		t.Fatalf("the ports are not free after the release: %v", err)
	}
	free()
}
