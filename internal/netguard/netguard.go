// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package netguard tells the addresses of the local network from the others,
// and keeps the helper's connections to a TV on it.
package netguard

import (
	"errors"
	"fmt"
	"net/netip"
	"sync/atomic"
	"syscall"
)

var (
	cgnat atomic.Bool
)

// cgnatPrefix is the shared address space of carrier-grade NAT, which
// Tailscale and similar networks use too.
var cgnatPrefix = netip.MustParsePrefix("100.64.0.0/10")

// SetCGNAT counts 100.64.0.0/10 as the local network too (on), as the
// setting CBB_HOME_CGNAT=1 asks; it is outside by default.
func SetCGNAT(on bool) { cgnat.Store(on) }

// InCGNAT reports whether a is in 100.64.0.0/10 and the setting counts it
// as the local network.
func InCGNAT(a netip.Addr) bool { return cgnat.Load() && cgnatPrefix.Contains(a.Unmap()) }

// Home reports whether a belongs to the local network: loopback, private
// IPv4, link-local, multicast and broadcast, unique-local IPv6, and with
// SetCGNAT 100.64.0.0/10.
func Home(a netip.Addr) bool {
	a = a.Unmap()
	return a.IsLoopback() || a.IsPrivate() || a.IsLinkLocalUnicast() || a.IsLinkLocalMulticast() ||
		a.IsMulticast() || a == netip.AddrFrom4([4]byte{255, 255, 255, 255}) || InCGNAT(a)
}

// ErrNotHome is a connection to an address over the internet for a
// device that is reached only on the local network, as a TV.
var ErrNotHome = errors.New("the address is not on the local network, where the device is reached only")

// ControlHome is a net.Dialer's Control that refuses any address outside
// the local network, whatever a name resolved to.
func ControlHome(network, address string, _ syscall.RawConn) error {
	ap, err := netip.ParseAddrPort(address)
	if err != nil || !Home(ap.Addr()) {
		return fmt.Errorf("%s: %w", address, ErrNotHome)
	}
	return nil
}
