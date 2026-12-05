// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package tunnel

import (
	"bytes"
	"net/netip"
	"strings"
	"testing"
)

// TestStateCheckRefuses breaks one rule of a valid state at a time: the
// forwarder's address, pin and VLESS user, the listen port, the hubs (not
// this device's own key, each once, a valid offer, at most 256), the
// clients (at most 256), and the endpoints a client keeps (at most 8).
func TestStateCheckRefuses(t *testing.T) {
	key := func(b byte) Key { return Key(bytes.Repeat([]byte{b}, 32)) }
	id := "6f1c2b9e-3d4a-4f5b-8c7d-0e1f2a3b4c5d"
	valid := func() *State {
		return &State{Key: key(1), PSK: key(2),
			Forwarder: &ForwarderLink{Endpoint: netip.MustParseAddrPort("198.51.100.9:8764"), Pin: "cGlu", VLESSID: id,
				VLESS: &VLESS{Transport: TransportXHTTP, Endpoint: netip.MustParseAddrPort("198.51.100.9:443"), ServerName: "cbb.example.org",
					Path: "/AbC-12_xyz0123456/a-group-of-its-own", ID: id}},
			Hubs: []HubLink{{Device: "0123456789abcdef0123456789abcdef", PublicKey: key(7), PresharedKey: key(8),
				Endpoints: []netip.AddrPort{netip.MustParseAddrPort("203.0.113.5:8764")}}},
		}
	}
	if err := valid().check(); err != nil {
		t.Fatalf("the valid state: %v", err)
	}
	pub := valid().Key.Public()
	for _, c := range []struct {
		name, want string
		f          func(*State)
	}{
		{"a forwarder with no pin", "a bad forwarder", func(s *State) { s.Forwarder.Pin = "" }},
		{"a forwarder with no port", "a bad forwarder", func(s *State) { s.Forwarder.Endpoint = netip.MustParseAddrPort("198.51.100.9:0") }},
		{"a VLESS user that is no UUID", "VLESS user ID", func(s *State) { s.Forwarder.VLESSID = "user" }},
		{"VLESS settings that do not check", "VLESS address", func(s *State) { s.Forwarder.VLESS.Endpoint = netip.AddrPort{} }},
		{"VLESS settings of another user", "not the group's", func(s *State) {
			s.Forwarder.VLESSID = "00000000-0000-4000-8000-000000000000"
		}},
		{"a relay with no port", "a bad relay", func(s *State) {
			s.Relay = &RelayLink{Endpoint: netip.MustParseAddrPort("198.51.100.9:0"), Pin: "cGlu"}
		}},
		{"a listen port past 65535", "listen port", func(s *State) { s.ListenPort = 65536 }},
		{"a negative listen port", "listen port", func(s *State) { s.ListenPort = -1 }},
		{"a hub with this device's key", "this device's key", func(s *State) { s.Hubs[0].PublicKey = pub }},
		{"a hub whose next key is this device's", "this device's key", func(s *State) { s.Hubs[0].Next = pub }},
		{"a hub twice", "there twice", func(s *State) { s.Hubs = append(s.Hubs, s.Hubs[0]) }},
		{"a hub with no key", "no key", func(s *State) { s.Hubs[0].PublicKey = Key{} }},
		{"a hub with a bad endpoint", "bad endpoint", func(s *State) { s.Hubs[0].Endpoints = []netip.AddrPort{{}} }},
		{"a hub with nine endpoints", "too many endpoints", func(s *State) {
			for range 8 {
				s.Hubs[0].Endpoints = append(s.Hubs[0].Endpoints, s.Hubs[0].Endpoints[0])
			}
		}},
		{"a hub with VLESS settings that do not check", "VLESS", func(s *State) { s.Hubs[0].VLESS = &VLESS{} }},
		{"257 hubs", "too many hubs", func(s *State) {
			for i := range 256 {
				h := s.Hubs[0]
				h.Device = strings.Repeat("0", 28) + hex4(i+1)
				s.Hubs = append(s.Hubs, h)
			}
		}},
		{"257 clients", "too many clients", func(s *State) {
			for i := range 257 {
				s.Members = append(s.Members, Member{Device: strings.Repeat("0", 28) + hex4(i), PublicKey: key(9), PresharedKey: key(10)})
			}
		}},
	} {
		s := valid()
		c.f(s)
		err := s.check()
		if err == nil || !strings.Contains(err.Error(), c.want) {
			t.Errorf("%s: %v, want an error naming %q", c.name, err, c.want)
		}
	}
}

func hex4(i int) string {
	const digits = "0123456789abcdef"
	return string([]byte{digits[i>>12&15], digits[i>>8&15], digits[i>>4&15], digits[i&15]})
}

// TestStartRefuses: a hub needs its key and an address in fd00:cbb::/32
// (docs/protocol.md, section 14), and a client also the hub's key, the
// preshared key, the hub's address and its endpoint; neither starts with
// AmneziaWG settings that do not check.
func TestStartRefuses(t *testing.T) {
	key := func(b byte) Key { return Key(bytes.Repeat([]byte{b}, 32)) }
	hubAddr, err := Addr("0123456789abcdef0123456789abcdef")
	if err != nil {
		t.Fatal(err)
	}
	clientAddr, err := Addr("00112233445566778899aabbccddeeff")
	if err != nil {
		t.Fatal(err)
	}
	bad := &Obfuscation{}
	for name, cfg := range map[string]HubConfig{
		"no key":              {Addr: hubAddr},
		"an address outside":  {PrivateKey: key(1), Addr: netip.MustParseAddr("fd00:cbc::1")},
		"bad obfuscation":     {PrivateKey: key(1), Addr: hubAddr, Obfuscation: bad},
		"a peer at its place": {PrivateKey: key(1), Addr: hubAddr, Peers: []Peer{{PublicKey: key(2), PresharedKey: key(3), Addr: hubAddr}}},
	} {
		if h, err := StartHub(cfg); err == nil {
			_ = h.Close()
			t.Errorf("a hub with %s started", name)
		}
	}
	ok := ClientConfig{PrivateKey: key(1), PresharedKey: key(2), Addr: clientAddr, HubPublicKey: key(3), HubAddr: hubAddr,
		Endpoint: netip.MustParseAddrPort("192.0.2.1:8764")}
	for name, f := range map[string]func(*ClientConfig){
		"no key":                func(c *ClientConfig) { c.PrivateKey = Key{} },
		"no hub key":            func(c *ClientConfig) { c.HubPublicKey = Key{} },
		"no preshared key":      func(c *ClientConfig) { c.PresharedKey = Key{} },
		"an address outside":    func(c *ClientConfig) { c.Addr = netip.MustParseAddr("192.0.2.2") },
		"a hub address outside": func(c *ClientConfig) { c.HubAddr = netip.MustParseAddr("fd00:cbc::1") },
		"no endpoint":           func(c *ClientConfig) { c.Endpoint = netip.AddrPort{} },
		"bad obfuscation":       func(c *ClientConfig) { c.Obfuscation = bad },
	} {
		cfg := ok
		f(&cfg)
		if c, err := StartClient(cfg); err == nil {
			_ = c.Close()
			t.Errorf("a client with %s started", name)
		}
	}
}
