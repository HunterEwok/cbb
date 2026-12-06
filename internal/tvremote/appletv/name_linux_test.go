// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package appletv

import (
	"context"
	"net"
	"net/netip"
	"syscall"
	"testing"
	"time"

	"golang.org/x/net/dns/dnsmessage"
)

// tvAt plays an Apple TV's mDNS responder at 127.0.0.1:5353: it answers
// each question for the Companion service by unicast to its sender, as
// RFC 6762, section 6.7, has a responder answer a query from another port.
// SO_REUSEADDR lets it share the port with a responder of the system; its
// more specific address takes the unicast queries.
func tvAt(t *testing.T, ptr string) {
	t.Helper()
	lc := net.ListenConfig{Control: func(_, _ string, c syscall.RawConn) error {
		var serr error
		if err := c.Control(func(fd uintptr) {
			serr = syscall.SetsockoptInt(int(fd), syscall.SOL_SOCKET, syscall.SO_REUSEADDR, 1)
		}); err != nil {
			return err
		}
		return serr
	}}
	pc, err := lc.ListenPacket(t.Context(), "udp4", "127.0.0.1:5353")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = pc.Close() })
	reply := answer(t, ptr, false)
	go func() {
		buf := make([]byte, 9000)
		for {
			n, from, err := pc.ReadFrom(buf)
			if err != nil {
				return
			}
			var m dnsmessage.Message
			if m.Unpack(buf[:n]) != nil || m.Response || len(m.Questions) != 1 || m.Questions[0].Name.String() != service {
				continue
			}
			_, _ = pc.WriteTo(reply, from)
		}
	}()
}

// TestNameOnTheHomeNetwork: the TV's name is the instance name it
// announces, from the TV's own address only.
func TestNameOnTheHomeNetwork(t *testing.T) {
	tvAt(t, `Living\032Room._companion-link._tcp.local.`)
	if got := Name(t.Context(), "127.0.0.1:49153"); got != "Living Room" {
		t.Errorf("Name = %q, want %q", got, "Living Room")
	}
	if got := Name(t.Context(), "localhost"); got != "Living Room" {
		t.Errorf("Name by its host name = %q", got)
	}
	// A TV at another home address that does not answer: "" once the
	// context ends, whoever else answers.
	ctx, cancel := context.WithTimeout(t.Context(), 200*time.Millisecond)
	defer cancel()
	if got := Name(ctx, "127.0.0.2"); got != "" {
		t.Errorf("a TV that does not answer: %q", got)
	}
}

func TestHostAddr(t *testing.T) {
	for in, want := range map[string]netip.Addr{
		"192.168.1.5":          netip.MustParseAddr("192.168.1.5"),
		"192.168.1.5:49153":    netip.MustParseAddr("192.168.1.5"),
		"[::ffff:10.0.0.1]:80": netip.MustParseAddr("10.0.0.1"),
		"[fe80::1]":            netip.MustParseAddr("fe80::1"),
		"no-such-tv.invalid":   {},
	} {
		if got := hostAddr(t.Context(), in); got != want {
			t.Errorf("hostAddr(%q) = %v, want %v", in, got, want)
		}
	}
}
