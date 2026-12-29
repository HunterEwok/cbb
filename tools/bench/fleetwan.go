// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"math/rand/v2"
	"strings"
	"time"
)

// wanSide (D10, D7) checks what keeps strangers from the member port of a
// device that is on two networks, both of which its group counts as its own
// (cbb network): the limit to its LAN interface (CBB_INTERFACES, as the
// OpenWrt package sets it to the router's LAN zones), and without that limit
// the rule that a public address is nobody's local network. No firewall
// helps in either.
func wanSide(ctx context.Context, r *Report, f *Fleet) {
	refusesSide(ctx, r, f, "fleet/D10-wan", nil, "CBB_INTERFACES=eth0")
	// A documentation range stands for public addresses.
	refusesSide(ctx, r, f, "fleet/D7-public-source", func() string { return fmt.Sprintf("203.0.113.%d/28", 16*rand.IntN(16)) })
}

// refusesSide makes a group of one device, whose service runs with env, on the
// fleet's network and on another one, of subnet when there is one, and checks
// that the device answers members from the first and nobody from the second.
func refusesSide(ctx context.Context, r *Report, f *Fleet, name string, subnet func() string, env ...string) {
	p := name + "/"
	g := fleetGroup(ctx, r, f, name, 1, env...)
	if g == nil || len(g.members) < 1 {
		return
	}
	rt := g.main
	var wan string
	var inside, outside *Device
	if r.Do(p+"setup", func() error {
		var err error
		if subnet != nil {
			wan, err = f.NetworkIn(ctx, subnet)
		} else {
			wan, err = f.Network(ctx)
		}
		if err != nil {
			return err
		}
		if _, err := docker(ctx, "network", "connect", wan, rt.Container); err != nil {
			return err
		}
		// The group counts the other network as one it met on, as when a
		// router's WAN is another local network, so that only what the case is
		// about stands between it and the member port.
		if _, err := Run(ctx, rt, "cbb network", ""); err != nil {
			return err
		}
		if inside, err = f.Add(ctx); err != nil {
			return err
		}
		outside, err = f.AddOn(ctx, wan)
		return err
	}) != nil {
		return
	}
	// handshake connects from d as a device of the group does and tells whether
	// the router answers with its TLS.
	handshake := func(d *Device, ip string) (bool, string, error) {
		forge, err := forgeOn(ctx, d)
		if err != nil {
			return false, "", err
		}
		out, err := Run(ctx, d, forge+" tls-peek:"+ip+":8764", "")
		return strings.Contains(out, "speaks cbb/5"), out, err
	}
	r.Case(p+"home-answers", func() error {
		ip, err := fleetIPOn(ctx, rt, f.net)
		if err != nil {
			return err
		}
		return eventually(ctx, 30*time.Second, func() error {
			ok, out, err := handshake(inside, ip)
			if err == nil && !ok {
				err = fmt.Errorf("the router does not answer from the local network: %q", lastLines(out, 4))
			}
			return err
		})
	})
	r.Case(p+"other-side-refused", func() error {
		ip, err := fleetIPOn(ctx, rt, wan)
		if err != nil {
			return err
		}
		// The port is reachable: the connection opens, and is closed.
		if _, err := Run(ctx, outside, "bash -c 'exec 3<>/dev/tcp/"+ip+"/8764'", ""); err != nil {
			return fmt.Errorf("the member port is not even reachable from the other network, so this proves nothing: %w", err)
		}
		ok, out, err := handshake(outside, ip)
		if err == nil && ok {
			err = fmt.Errorf("the router answered from the other network: %q", lastLines(out, 4))
		}
		return err
	})
}
