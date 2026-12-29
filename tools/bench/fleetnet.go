// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"math/rand/v2"
	"os"
	"strings"
	"time"
)

// syncs copies a text on from and waits for it on to. A copy goes out once, to the
// devices that are online, so first from lists to as one.
func syncs(ctx context.Context, g *benchGroup, from, to *Device, what string, timeout time.Duration) error {
	if err := listsAs(ctx, []*Device{from}, to.Name, " online ", false, timeout); err != nil {
		return err
	}
	text := "cbb-bench " + g.run + " " + what
	if err := Copy(ctx, from, text); err != nil {
		return err
	}
	return arrives(ctx, to, text, timeout)
}

// joinPaths (G4, D7, D8): where a joining works: a network of carrier-grade
// NAT only with CBB_HOME_CGNAT=1; a public network never; only IPv6. The ways
// of a joining are joinWays'.
func joinPaths(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G4-paths/"
	// refusedOn makes a group on a new network of the subnet and checks
	// that a second member cannot join it.
	refusedOn := func(name string, subnet func() string) {
		r.Case(p+name, func() error {
			n, err := f.NetworkIn(ctx, subnet)
			if err != nil {
				return err
			}
			main, err := f.AddOn(ctx, n)
			if err != nil {
				return err
			}
			d, err := f.AddOn(ctx, n)
			if err != nil {
				return err
			}
			if _, err := Run(ctx, main, "cbb new -yes -keys-in-file", ""); err != nil {
				return err
			}
			// Neither end shows a code there.
			for _, on := range []*Device{main, d} {
				if err := errorShown(ctx, on, errorCase{cmd: "cbb pair", want: []string{"on no local network"}}); err != nil {
					return err
				}
			}
			return notLetIn(ctx, main, d)
		})
	}
	// D7: public addresses (a documentation range stands for one).
	refusedOn("D7-public", func() string { return fmt.Sprintf("203.0.113.%d/28", 16*rand.IntN(16)) })
	// G4: carrier-grade NAT is not home unless the setting says so.
	refusedOn("cgnat-off", cgnat)
	r.Case(p+"unknown-network", func() error { return pairElsewhere(ctx, f) })
	r.Case(p+"cgnat-on", func() error {
		n, err := f.NetworkIn(ctx, cgnat)
		if err != nil {
			return err
		}
		cg := fleetGroupOn(ctx, r, f, n, "fleet/G4-cgnat", 2, "CBB_HOME_CGNAT=1")
		if cg == nil || len(cg.members) < 2 {
			return errors.New("no group on 100.64.0.0/10 with CBB_HOME_CGNAT=1")
		}
		return syncs(ctx, cg, cg.members[1], cg.members[0], "over carrier-grade NAT", timeout)
	})
	// D8: only IPv6 between the members.
	if _, err := os.Stat("/proc/sys/net/ipv6"); err != nil {
		r.Skip("fleet/D8-ipv6-only", "the controller's kernel has no IPv6")
		return
	}
	r.Case("fleet/D8-ipv6-only", func() error {
		n, err := f.NetworkIn(ctx, func() string { return fmt.Sprintf("fd00:cbb:%x::/64", rand.IntN(1<<16)) }, "--ipv6", "--ipv4=false")
		if err != nil {
			return err
		}
		v6 := fleetGroupOn(ctx, r, f, n, "fleet/D8-ipv6", 3)
		if v6 == nil || len(v6.members) < 3 {
			return errors.New("no group on a network with only IPv6")
		}
		if err := syncs(ctx, v6, v6.members[1], v6.members[2], "over IPv6 only", timeout); err != nil {
			return err
		}
		out, err := Run(ctx, v6.members[1], "ip -4 addr show scope global", "")
		if err == nil && strings.Contains(out, "inet ") {
			err = fmt.Errorf("the member has an IPv4 address: %s", out)
		}
		return err
	})
}

// pairElsewhere: on a network that is not one of the group's the main device
// opens no port, so a code from there leads nowhere. cbb pair says so and how
// the person makes the network one of the group's; it does not do that itself.
func pairElsewhere(ctx context.Context, f *Fleet) error {
	main, err := f.Add(ctx)
	if err != nil {
		return err
	}
	if _, err := Run(ctx, main, "cbb new -yes -keys-in-file", ""); err != nil {
		return err
	}
	other, err := f.Network(ctx)
	if err != nil {
		return err
	}
	if _, err := docker(ctx, "network", "connect", other, main.Container); err != nil {
		return err
	}
	ip, err := fleetIPOn(ctx, main, other)
	if err != nil {
		return err
	}
	const words = "on a network that is none of the group's"
	// On both networks: a code works on the one that the group knows, and the
	// person hears of the other, once the service has seen it.
	beside := eventually(ctx, 20*time.Second, func() error {
		t, _, err := showPair(ctx, main, byMainLink)
		if err != nil {
			return err
		}
		defer t.stop()
		if out := t.shown(); !strings.Contains(out, words) || !strings.Contains(out, "cbb network") {
			return t.failed(fmt.Errorf("it does not say that the network of %s is not one of the group's", ip))
		}
		return nil
	})
	// Only on the one that it does not know: there is no code to show.
	if _, err := docker(ctx, "network", "disconnect", main.Network, main.Container); err != nil {
		return err
	}
	main.Network = other
	alone := eventually(ctx, 20*time.Second, func() error {
		out, err := Run(ctx, main, "cbb status", "")
		if err == nil && !strings.Contains(out, "cannot find this one on this network") {
			err = fmt.Errorf("cbb status does not say that the others cannot find it: %q", out)
		}
		return err
	})
	if alone == nil {
		alone = errorShown(ctx, main, errorCase{cmd: "cbb pair", want: []string{words}})
	}
	open, err := ports(ctx, main, "t")
	if err == nil && len(open) > 0 {
		err = fmt.Errorf("after cbb pair the main device has the ports %v open on a network that nobody trusted", open)
	}
	return errors.Join(beside, alone, err)
}

// cgnat is a subnet of carrier-grade NAT.
func cgnat() string { return fmt.Sprintf("100.%d.%d.0/24", 64+rand.IntN(64), rand.IntN(256)) }

// moveTo moves d from its network to net for good, as a computer taken
// from home to another place.
func moveTo(ctx context.Context, d *Device, net string) error {
	if _, err := docker(ctx, "network", "connect", net, d.Container); err != nil {
		return err
	}
	if _, err := docker(ctx, "network", "disconnect", d.Network, d.Container); err != nil {
		return err
	}
	d.Network = net
	return nil
}

// refusedSync checks that a copy on from does not reach to within wait.
func refusedSync(ctx context.Context, g *benchGroup, from, to *Device, what string, wait time.Duration) error {
	text := "cbb-bench " + g.run + " " + what
	if err := Copy(ctx, from, text); err != nil {
		return err
	}
	time.Sleep(wait)
	got, err := Paste(ctx, to)
	if err != nil {
		return err
	}
	if got == text {
		return fmt.Errorf("%s reached %s", what, to.Name)
	}
	return nil
}
