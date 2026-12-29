// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"math/rand/v2"
	"slices"
	"strings"
	"sync"
	"time"
)

// memberConns are d's member connections with peer: those it dialled
// and those it took.
func memberConns(ctx context.Context, d, peer *Device) (dialled, taken int, err error) {
	ip, err := fleetIP(ctx, peer)
	if err != nil {
		return 0, 0, err
	}
	out, err := Run(ctx, d, "ss -tnH state established dst "+ip, "")
	if err != nil {
		return 0, 0, err
	}
	for _, l := range strings.Split(out, "\n") {
		fs := strings.Fields(l)
		if len(fs) < 4 {
			continue
		}
		switch {
		case strings.HasSuffix(fs[3], ":8764"):
			dialled++
		case strings.HasSuffix(fs[2], ":8764"):
			taken++
		}
	}
	return dialled, taken, nil
}

// oneLink waits until x and y have one connection. With by it is one that by
// made.
func oneLink(ctx context.Context, x, y, by *Device, within time.Duration) error {
	return eventually(ctx, within, func() error {
		dialled, taken, err := memberConns(ctx, x, y)
		if err != nil {
			return err
		}
		if dialled+taken != 1 {
			return fmt.Errorf("%s has %d connections with %s, not one", x.Name, dialled+taken, y.Name)
		}
		if by == x && dialled != 1 || by == y && taken != 1 {
			return fmt.Errorf("the connection of %s and %s is not one that %s made", x.Name, y.Name, by.Name)
		}
		return nil
	})
}

// oneConnection (D2): two devices keep one connection, whichever of them made
// it, and sync over it both ways also when only one of them can connect to the
// other.
func oneConnection(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D2-one-connection/"
	g := fleetGroup(ctx, r, f, "fleet/D2-one-connection", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	r.Case(p+"one-stays", func() error { return oneLink(ctx, a, b, nil, timeout) })
	// How long two connections stood in each of the rounds, also when that is
	// longer than it may be: one that stays for good is another fault.
	var stood []time.Duration
	if r.Do(p+"both-connect", func() error {
		// Started at the same moment, both find and connect to each other, so
		// for a moment there are two. Five times, as one of them may still be the
		// first.
		for range 5 {
			var wg sync.WaitGroup
			errs := make([]error, 2)
			for i, d := range []*Device{a, b} {
				wg.Go(func() { _, errs[i] = Run(ctx, d, fleetKill, "") })
			}
			wg.Wait()
			if err := errors.Join(errs...); err != nil {
				return err
			}
			for _, d := range []*Device{a, b} {
				if err := eventually(ctx, timeout, func() error { return isInGroup(ctx, d, g.tag) }); err != nil {
					return err
				}
			}
			if err := syncs(ctx, g, a, b, "after both started at once", timeout); err != nil {
				return err
			}
			if eventually(ctx, 5*time.Second, func() error {
				dialled, taken, err := memberConns(ctx, a, b)
				if err == nil && dialled+taken < 2 {
					err = errors.New("one connection")
				}
				return err
			}) != nil {
				continue
			}
			start := time.Now()
			if err := oneLink(ctx, a, b, nil, time.Minute); err != nil {
				return fmt.Errorf("the second connection stays: %w", err)
			}
			stood = append(stood, time.Since(start))
		}
		if len(stood) == 0 {
			return errors.New("they never had two connections, so this proves nothing")
		}
		return nil
	}) == nil {
		r.Case(p+"second-goes-soon", func() error {
			// After 2 seconds (docs/bus.md).
			if late := slices.Max(stood); late > 5*time.Second {
				return fmt.Errorf("two connections stood for %s, not 2 s: %v", late.Round(time.Second), stood)
			}
			return nil
		})
	}
	for _, c := range [][2]*Device{{a, b}, {b, a}} {
		blocked, other := c[0], c[1]
		r.Case(p+other.Name+"-connects", func() error {
			ip, err := fleetIP(ctx, other)
			if err != nil {
				return err
			}
			if _, err := Run(ctx, blocked, "iptables -I OUTPUT -p tcp --syn -d "+ip+" --dport 8764 -j DROP && "+fleetKill, ""); err != nil {
				return err
			}
			defer func() { _ = heal(ctx, blocked) }()
			if err := oneLink(ctx, blocked, other, other, 2*timeout); err != nil {
				return err
			}
			if err := syncs(ctx, g, blocked, other, other.Name+" connected, one way", timeout); err != nil {
				return err
			}
			return syncs(ctx, g, other, blocked, other.Name+" connected, the other way", timeout)
		})
	}
}

// ports are the numbers of the TCP or UDP ports (proto t or u) that d has open
// for others: not those of Docker's DNS in the container.
func ports(ctx context.Context, d *Device, proto string) ([]string, error) {
	out, err := Run(ctx, d, "ss -"+proto+"lnH", "")
	if err != nil {
		return nil, err
	}
	var ps []string
	for l := range strings.Lines(out) {
		fs := strings.Fields(l)
		if len(fs) < 4 || strings.HasPrefix(fs[3], "127.0.0.11:") {
			continue
		}
		ps = append(ps, fs[3][strings.LastIndex(fs[3], ":")+1:])
	}
	return ps, nil
}

// knownNetworks (D6): on a network that a computer does not know it opens no
// port and announces nothing, so that two such computers do not meet, and both
// say so; cbb network on one of them is enough for both to sync.
func knownNetworks(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D6-networks/"
	const says = "cannot find this one on this network"
	g := fleetGroup(ctx, r, f, "fleet/D6-networks", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	var browser *Device
	if r.Do(p+"another-network", func() error {
		n, err := f.Network(ctx)
		if err != nil {
			return err
		}
		if browser, err = startBrowser(ctx, f, n); err != nil {
			return err
		}
		return errors.Join(moveTo(ctx, a, n), moveTo(ctx, b, n))
	}) != nil {
		return
	}
	told := func(d *Device, want bool) error {
		return eventually(ctx, timeout, func() error {
			out, err := Run(ctx, d, "cbb status", "")
			if err == nil && strings.Contains(out, says) != want {
				err = fmt.Errorf("%s says that the others cannot find it: %v, want %v: %q", d.Name, !want, want, out)
			}
			return err
		})
	}
	r.Case(p+"says-so", func() error { return errors.Join(told(a, true), told(b, true)) })
	r.Case(p+"no-port-no-place", func() error {
		for _, d := range []*Device{a, b} {
			open, err := ports(ctx, d, "t")
			if err == nil && len(open) > 0 {
				err = fmt.Errorf("%s has the ports %v open on a network it does not know", d.Name, open)
			}
			if err != nil {
				return err
			}
		}
		if err := refusedSync(ctx, g, a, b, "on a network neither knows", 10*time.Second); err != nil {
			return err
		}
		ps, err := places(ctx, browser)
		if err == nil && len(ps) > 0 {
			err = fmt.Errorf("on a network that no computer knows the browser finds %v", ps)
		}
		return err
	})
	r.Case(p+"cbb-network", func() error {
		if err := succeeds(ctx, b, "cbb network", "", "publishes itself"); err != nil {
			return err
		}
		if _, err := placeOf(ctx, browser, b, timeout); err != nil {
			return err
		}
		if err := syncs(ctx, g, a, b, "over the network that one knows", 2*timeout); err != nil {
			return err
		}
		if err := syncs(ctx, g, b, a, "to the one that does not know it", timeout); err != nil {
			return err
		}
		return errors.Join(told(a, false), told(b, false))
	})
}

// online waits until each of the two devices lists the other one online, or
// until neither does.
func online(ctx context.Context, a, b *Device, want bool, within time.Duration) error {
	return eventually(ctx, within, func() error {
		for _, c := range [][2]*Device{{a, b}, {b, a}} {
			row, err := statusRow(ctx, c[0], c[1].Name)
			if err == nil && strings.Contains(row, " online ") != want {
				err = fmt.Errorf("%s lists %s online: %v, want %v: %q", c[0].Name, c[1].Name, !want, want, row)
			}
			if err != nil {
				return err
			}
		}
		return nil
	})
}

// allOnline waits until each of ds lists every other one online. A copy goes
// once, to the devices that are connected then.
func allOnline(ctx context.Context, ds []*Device, within time.Duration) error {
	ctx, cancel := context.WithTimeout(ctx, within)
	defer cancel()
	errs := make([]error, len(ds))
	var wg sync.WaitGroup
	for i, d := range ds {
		wg.Go(func() {
			errs[i] = eventually(ctx, within, func() error {
				out, err := Run(ctx, d, "cbb status", "")
				if err != nil {
					return err
				}
				if off := missing(out, d, ds); len(off) > 0 {
					return fmt.Errorf("%s does not list online: %s", d.Name, strings.Join(off, ", "))
				}
				return nil
			})
		})
	}
	wg.Wait()
	return errors.Join(errs...)
}

// missing are the names of ds beside d that status, of cbb status on d, does
// not list online.
func missing(status string, d *Device, ds []*Device) []string {
	on := map[string]bool{}
	for l := range strings.Lines(status) {
		if fs := strings.Fields(l); len(fs) > 0 && deviceIDRE.MatchString(fs[len(fs)-1]) {
			on[fs[0]] = strings.Contains(l, " online ")
		}
	}
	var off []string
	for _, o := range ds {
		if o != d && !on[o.Name] {
			off = append(off, o.Name)
		}
	}
	return off
}

// heartbeats (D12): two devices that lose each other for a moment right after
// the joining are online again without a word of the person; a connection that
// goes silent ends after 15 seconds; and a large message over a slow link gets
// its time.
func heartbeats(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D12-heartbeats/"
	g := fleetGroup(ctx, r, f, "fleet/D12-heartbeats", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	r.Case(p+"short-cut", func() error {
		if err := cut(ctx, a, b); err != nil {
			return err
		}
		if err := errors.Join(online(ctx, a, b, false, 30*time.Second), heal(ctx, a, b)); err != nil {
			return err
		}
		return online(ctx, a, b, true, 2*timeout)
	})
	r.Case(p+"silent-ends", func() error {
		if err := syncs(ctx, g, a, b, "before the silence", 2*timeout); err != nil {
			return err
		}
		if err := errors.Join(oneLink(ctx, a, b, nil, timeout), online(ctx, a, b, true, timeout)); err != nil {
			return err
		}
		if err := cut(ctx, a, b); err != nil {
			return err
		}
		defer func() { _ = heal(ctx, a, b) }()
		start := time.Now()
		if err := eventually(ctx, 30*time.Second, func() error {
			dialled, taken, err := memberConns(ctx, a, b)
			if err == nil && dialled+taken > 0 {
				err = fmt.Errorf("%s holds a connection to %s that has been silent for %v", a.Name, b.Name, time.Since(start).Round(time.Second))
			}
			return err
		}); err != nil {
			return err
		}
		// The last sign of life came up to 5 seconds before the cut.
		if took := time.Since(start); took < 9*time.Second || took > 18*time.Second {
			return fmt.Errorf("a silent connection ended after %v, not after 15 s of silence", took.Round(time.Second))
		}
		return online(ctx, a, b, false, timeout)
	})
	r.Case(p+"slow-large-message", func() error {
		if err := online(ctx, a, b, true, 2*timeout); err != nil {
			return err
		}
		// 20 KB a second.
		if _, err := Run(ctx, a, "tc qdisc add dev eth0 root tbf rate 160kbit burst 16kb latency 2s", ""); err != nil {
			return err
		}
		defer func() { _, _ = Run(context.WithoutCancel(ctx), a, "tc qdisc del dev eth0 root", "") }()
		// Text that does not compress, near the largest the group takes.
		rnd := rand.New(rand.NewPCG(1, 2))
		var sb strings.Builder
		sb.WriteString("cbb-bench " + g.run + " large ")
		for sb.Len() < 900<<10 {
			sb.WriteByte(byte('a' + rnd.IntN(26))) //nolint:gosec // G115: a letter from a to z
		}
		text := sb.String()
		if err := Copy(ctx, a, text); err != nil {
			return err
		}
		return arrives(ctx, b, text, 3*time.Minute)
	})
}

// noNetworkAtStart (I19): a member started with no network finds its group
// once the network comes.
func noNetworkAtStart(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/I19-no-network/"
	g := fleetGroup(ctx, r, f, "fleet/I19-no-network", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	r.Case(p+"start-without", func() error {
		if err := f.stop(ctx, b); err != nil {
			return err
		}
		if _, err := docker(ctx, "network", "disconnect", b.Network, b.Container); err != nil {
			return err
		}
		return f.start(ctx, b)
	})
	r.Case(p+"network-comes", func() error {
		if _, err := docker(ctx, "network", "connect", b.Network, b.Container); err != nil {
			return err
		}
		if err := syncs(ctx, g, a, b, "after the network came", 2*timeout); err != nil {
			return err
		}
		return syncs(ctx, g, b, a, "from the member that started alone", timeout)
	})
}

// diskFull (U8): with the state directory full, a change says why it
// failed; once there is room again, the member's state is whole.
func diskFull(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/U8-disk-full/"
	g := fleetGroup(ctx, r, f, "fleet/U8-disk-full", 1)
	if g == nil {
		return
	}
	var d *Device
	if r.Do(p+"join", func() error {
		var err error
		if d, err = f.AddWith(ctx, f.net, []string{"--tmpfs", "/var/lib/cbb:size=512k"}); err != nil {
			return err
		}
		if _, err := pairOne(ctx, g.main, d); err != nil {
			return err
		}
		g.members = append(g.members, d)
		_, err = Run(ctx, d, "dd if=/dev/zero of=/var/lib/cbb/fill bs=1k 2>/dev/null; true", "")
		return err
	}) != nil {
		return
	}
	fails(ctx, r, p+"error-shown", d, errorCase{cmd: "cbb sync on", want: []string{"storage is full", "free up some space"}, detail: true})
	r.Case(p+"group-goes-on", func() error {
		return syncs(ctx, g, g.main, d, "to a full disk", timeout)
	})
	r.Case(p+"room-again", func() error {
		if _, err := Run(ctx, d, "rm /var/lib/cbb/fill && "+fleetKill, ""); err != nil {
			return err
		}
		if err := eventually(ctx, timeout, func() error { return isInGroup(ctx, d, g.tag) }); err != nil {
			return err
		}
		if err := succeeds(ctx, d, "cbb sync on", "", "Sync is on"); err != nil {
			return err
		}
		return syncs(ctx, g, d, g.main, "after the disk had room", timeout)
	})
}

// damagedRecords (U7): a member whose records are cut short says so and names
// the file under Details, leaves the file as it is, and is in its group again
// once the file is back.
func damagedRecords(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	g := fleetGroup(ctx, r, f, "fleet/U7-damaged", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	d := g.members[1]
	for _, name := range []string{"key.json", "index", "record"} {
		r.Case("fleet/U7-damaged/"+name, func() error {
			// A record is named by the bus, NUMBER-NUMBER.record: any one.
			file, err := Run(ctx, d, "ls /var/lib/cbb/bus/*"+name+" | head -1", "")
			if err != nil {
				return err
			}
			file = strings.TrimSpace(file)
			sum := func() (string, error) { return Run(ctx, d, "sha256sum "+file, "") }
			if _, err := Run(ctx, d, "cp -p "+file+" /tmp/keep && truncate -s 40 "+file, ""); err != nil {
				return err
			}
			short, err := sum()
			if err != nil {
				return err
			}
			if _, err := Run(ctx, d, fleetKill, ""); err != nil {
				return err
			}
			var errs []error
			for _, c := range []errorCase{{cmd: "cbb status"}, {cmd: "cbb copy", stdin: "a text"}} {
				c.want, c.detail = damagedWords, true
				errs = append(errs, eventually(ctx, 20*time.Second, func() error { return errorShown(ctx, d, c) }))
			}
			if out, _ := runOut(ctx, d, "CBB_DEBUG=1 cbb status", time.Minute); !strings.Contains(out, file) {
				errs = append(errs, fmt.Errorf("the details do not name %s: %q", file, out))
			}
			now, err := sum()
			if err == nil && now != short {
				err = fmt.Errorf("the service wrote over %s, which it could not read", file)
			}
			errs = append(errs, err)
			if _, err := Run(ctx, d, "cp -p /tmp/keep "+file+" && "+fleetKill, ""); err != nil {
				return errors.Join(append(errs, err)...)
			}
			errs = append(errs, eventually(ctx, timeout, func() error { return isInGroup(ctx, d, g.tag) }),
				syncs(ctx, g, g.main, d, "after "+name+" was back", timeout))
			return errors.Join(errs...)
		})
	}
}

// secondInstance (U13): a second full member on the same machine, with
// its own state, socket and port, reached with CBB_SOCKET.
func secondInstance(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/U13-second-instance/"
	g := fleetGroup(ctx, r, f, "fleet/U13-second", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	host := g.members[1]
	two := *host
	two.Name += "-2"
	two.Env = []string{"CBB_SOCKET=/run/cbb2.sock"}
	if r.Do(p+"start", func() error {
		_, err := docker(ctx, "exec", "-d", "-e", "CBB_PORT=8770", host.Container, "sh", "-c",
			"mkdir -p /var/lib/cbb2 && exec cbb service -name "+two.Name+" -state /var/lib/cbb2 -socket /run/cbb2.sock >/tmp/cbb2.log 2>&1")
		if err != nil {
			return err
		}
		return eventually(ctx, 20*time.Second, func() error {
			return succeeds(ctx, &two, "cbb status", "", "Not in a group")
		})
	}) != nil {
		return
	}
	r.Case(p+"joins", func() error {
		if _, err := pairOne(ctx, g.main, &two); err != nil {
			return err
		}
		if err := setMode(ctx, &two, "shared"); err != nil {
			return err
		}
		if err := syncs(ctx, g, g.main, &two, "to the second instance", timeout); err != nil {
			return err
		}
		return syncs(ctx, g, &two, host, "from the second instance to the first", timeout)
	})
}
