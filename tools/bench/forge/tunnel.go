// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"encoding/hex"
	"errors"
	"fmt"
	"net/netip"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"

	"github.com/amnezia-vpn/amneziawg-go/v3/conn"
	"github.com/amnezia-vpn/amneziawg-go/v3/device"

	"github.com/HunterEwok/cbb/internal/third_party/netstack"
	"github.com/HunterEwok/cbb/internal/tunnel"
)

// The tunnel's cases (W19, W20, S3, S4, S5) play a client of the hub with a
// WireGuard of their own that, unlike the service's, routes the whole
// tunnel prefix to the hub, so that the hub's side alone decides what
// answers:
//
//	forge -state DIR -endpoint HOST:PORT ports        each TCP port of the hub that answers
//	forge -state DIR -endpoint HOST:PORT reach:ID,... whether other members answer through the hub
//	forge -state DIR -endpoint HOST:PORT stranger     a key the group does not know
//	forge -state DIR -hub-state DIR2 member         whether the hub of DIR2's offer answers
//	forge -state DIR -endpoint HOST:PORT outside:A:P,... whether any address beyond the hub answers
//
// Each prints one line per case: "ports: open 8764", "reach ID: no answer"
// or "reach ID: answered", "stranger: no answer" or "stranger: answered", "member: answered" or
// "member: no answer", "outside A:P tcp: no answer" or "outside A:P udp:
// answered". outside routes everything, IPv4 and IPv6, to the hub, as a
// hostile client would, and tries TCP and UDP to each address: the
// internet, the hub's own network, its loopback (W44). With -hub-state, the member's own keys go to the
// hub of another device's offer, with that device's preshared key, as a
// member of another group that learned it would (W33, S8). The member's
// device ID is -device, or the bench-device-id file the bench leaves in
// DIR, since the state keeps it sealed.

// tunnelCase tells whether c is one of the tunnel's cases.
func tunnelCase(c string) bool {
	name, _, _ := strings.Cut(c, ":")
	return name == "ports" || name == "reach" || name == "stranger" || name == "member" || name == "outside"
}

// runTunnel runs the tunnel's cases as the client whose service state is in
// state, to its first hub, at endpoint or the hub's first address.
func runTunnel(state, selfID, hubState, endpoint string, cases []string) error {
	st, err := tunnel.LoadState(state)
	if err != nil {
		return err
	}
	offers := st
	if hubState != "" {
		if offers, err = tunnel.LoadState(hubState); err != nil {
			return err
		}
	}
	if len(offers.Hubs) == 0 {
		return errors.New("the state has no hub's offer")
	}
	h := offers.Hubs[0]
	ep := netip.AddrPort{}
	if endpoint != "" {
		if ep, err = netip.ParseAddrPort(endpoint); err != nil {
			return err
		}
	} else if len(h.Endpoints) > 0 {
		ep = h.Endpoints[0]
	} else {
		return errors.New("the hub's offer has no address; give -endpoint")
	}
	hubAddr, err := tunnel.Addr(h.Device)
	if err != nil {
		return err
	}
	if selfID == "" {
		b, err := os.ReadFile(filepath.Join(state, "bench-device-id"))
		if err != nil {
			return fmt.Errorf("give -device: %w", err)
		}
		selfID = strings.TrimSpace(string(b))
	}
	self, err := tunnel.Addr(selfID)
	if err != nil {
		return err
	}
	for _, c := range cases {
		name, arg, _ := strings.Cut(c, ":")
		switch name {
		case "ports":
			tn, stop, err := startProbe(st.Key, h.PresharedKey, self, h, ep)
			if err != nil {
				return err
			}
			if _, err := dialTunnel(tn, netip.AddrPortFrom(hubAddr, tunnel.Port), 20*time.Second); err != nil {
				stop()
				return fmt.Errorf("the hub's member port does not answer through the tunnel: %w", err)
			}
			var open []string
			for p := 1; p <= 65535; p++ {
				// Below 10000 every port, above it a sample: the hub's
				// stack has one listener, and a closed port answers at once.
				if p > 10000 && p%97 != 0 {
					continue
				}
				if c, err := dialTunnel(tn, netip.AddrPortFrom(hubAddr, uint16(p)), 3*time.Second); err == nil {
					_ = c.Close()
					open = append(open, strconv.Itoa(p))
				}
			}
			stop()
			fmt.Printf("ports: open %s\n", strings.Join(open, " "))
		case "member":
			tn, stop, err := startProbe(st.Key, h.PresharedKey, self, h, ep)
			if err != nil {
				return err
			}
			if c, err := dialTunnel(tn, netip.AddrPortFrom(hubAddr, tunnel.Port), 20*time.Second); err == nil {
				_ = c.Close()
				fmt.Println("member: answered")
			} else {
				fmt.Println("member: no answer")
			}
			stop()
		case "reach":
			tn, stop, err := startProbe(st.Key, h.PresharedKey, self, h, ep)
			if err != nil {
				return err
			}
			for _, id := range strings.Split(arg, ",") {
				a, err := tunnel.Addr(id)
				if err != nil {
					stop()
					return err
				}
				if c, err := dialTunnel(tn, netip.AddrPortFrom(a, tunnel.Port), 10*time.Second); err == nil {
					_ = c.Close()
					fmt.Printf("reach %s: answered\n", id)
				} else {
					fmt.Printf("reach %s: no answer\n", id)
				}
			}
			stop()
		case "outside":
			tn, stop, err := startProbeWith(st.Key, h.PresharedKey, []netip.Addr{self, netip.MustParseAddr("10.0.0.2")}, h, ep, "0.0.0.0/0", "::/0")
			if err != nil {
				return err
			}
			if _, err := dialTunnel(tn, netip.AddrPortFrom(hubAddr, tunnel.Port), 20*time.Second); err != nil {
				stop()
				return fmt.Errorf("the hub's member port does not answer through the tunnel: %w", err)
			}
			for _, a := range strings.Split(arg, ",") {
				to, err := netip.ParseAddrPort(a)
				if err != nil {
					stop()
					return err
				}
				answer := func(ok bool) string {
					if ok {
						return "answered"
					}
					return "no answer"
				}
				c, err := dialTunnel(tn, to, 5*time.Second)
				if err == nil {
					_ = c.Close()
				}
				fmt.Printf("outside %s tcp: %s\n", to, answer(err == nil))
				fmt.Printf("outside %s udp: %s\n", to, answer(udpAnswers(tn, self, to)))
			}
			stop()
		case "stranger":
			key, err := tunnel.NewPrivateKey()
			if err != nil {
				return err
			}
			psk, err := tunnel.NewPresharedKey()
			if err != nil {
				return err
			}
			tn, stop, err := startProbe(key, psk, tunnel.GuestAddr(key.Public()), h, ep)
			if err != nil {
				return err
			}
			if c, err := dialTunnel(tn, netip.AddrPortFrom(hubAddr, tunnel.Port), 20*time.Second); err == nil {
				_ = c.Close()
				fmt.Println("stranger: answered")
			} else {
				fmt.Println("stranger: no answer")
			}
			stop()
		default:
			return fmt.Errorf("no case %q", c)
		}
	}
	return nil
}

// startProbe brings up a WireGuard client with key that routes the whole
// tunnel prefix to the hub h at ep.
func startProbe(key, psk tunnel.Key, self netip.Addr, h tunnel.HubLink, ep netip.AddrPort) (*netstack.Net, func(), error) {
	return startProbeWith(key, psk, []netip.Addr{self}, h, ep)
}

// startProbeWith is startProbe with the addresses addrs and more routes to
// the hub beside the tunnel prefix.
func startProbeWith(key, psk tunnel.Key, addrs []netip.Addr, h tunnel.HubLink, ep netip.AddrPort, routes ...string) (*netstack.Net, func(), error) {
	tdev, tn, err := netstack.CreateNetTUN(addrs, nil, tunnel.MTU)
	if err != nil {
		return nil, nil, err
	}
	dev := device.NewDevice(tdev, conn.NewDefaultBind(), device.NewLogger(device.LogLevelSilent, ""))
	pub := h.PublicKey
	var b strings.Builder
	fmt.Fprintf(&b, "private_key=%s\n", hex.EncodeToString(key[:]))
	if o := h.Obfuscation; o != nil {
		fmt.Fprintf(&b, "jc=%d\njmin=%d\njmax=%d\ns1=%d\ns2=%d\ns3=%d\ns4=%d\n", o.JC, o.JMin, o.JMax, o.S1, o.S2, o.S3, o.S4)
		for i, r := range []tunnel.Range{o.H1, o.H2, o.H3, o.H4} {
			fmt.Fprintf(&b, "h%d=%d-%d\n", i+1, r.Min, r.Max)
		}
		fmt.Fprintf(&b, "header_protection_key=%s\n", hex.EncodeToString(o.HeaderKey[:]))
	}
	fmt.Fprintf(&b, "public_key=%s\npreshared_key=%s\nendpoint=%s\nallowed_ip=fd00:cbb::/32\nallowed_ip=fd00:cbc::/32\n",
		hex.EncodeToString(pub[:]), hex.EncodeToString(psk[:]), ep)
	for _, r := range routes {
		fmt.Fprintf(&b, "allowed_ip=%s\n", r)
	}
	if err := dev.IpcSet(b.String()); err != nil {
		dev.Close()
		return nil, nil, err
	}
	if err := dev.Up(); err != nil {
		dev.Close()
		return nil, nil, err
	}
	return tn, dev.Close, nil
}

func dialTunnel(tn *netstack.Net, to netip.AddrPort, timeout time.Duration) (interface{ Close() error }, error) {
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	return tn.DialContextTCPAddrPort(ctx, to)
}

// udpAnswers sends a few packets to to through the tunnel, from self or,
// for an IPv4 address, from 10.0.0.2, and reports whether anything came
// back.
func udpAnswers(tn *netstack.Net, self netip.Addr, to netip.AddrPort) bool {
	from := netip.AddrPortFrom(self, 0)
	if to.Addr().Is4() {
		from = netip.MustParseAddrPort("10.0.0.2:0")
	}
	u, err := tn.DialUDPAddrPort(from, to)
	if err != nil {
		return false
	}
	defer func() { _ = u.Close() }()
	b := make([]byte, 64)
	for range 3 {
		_, _ = u.Write([]byte("cbb-bench outside"))
		_ = u.SetReadDeadline(time.Now().Add(time.Second))
		if _, err := u.Read(b); err == nil {
			return true
		}
	}
	return false
}
