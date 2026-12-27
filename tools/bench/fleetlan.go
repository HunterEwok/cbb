// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"encoding/base64"
	"fmt"
	"strings"
	"time"
)

// dialBack (D11): a device whose firewall drops connections to its port still
// syncs, because it connects to the others.
func dialBack(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D11-dial-back/"
	g := fleetGroup(ctx, r, f, "fleet/D11-dial-back", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	walled := g.members[2]
	defer func() { _ = heal(ctx, walled) }()
	if r.Do(p+"firewall", func() error {
		// New connections to the member port are dropped; the service is
		// started again so that no connection from before is left.
		if _, err := Run(ctx, walled, "iptables -A INPUT -p tcp --dport 8764 --syn -j DROP", ""); err != nil {
			return err
		}
		_, err := Run(ctx, walled, fleetKill, "")
		return err
	}) != nil {
		return
	}
	for i, from := range []*Device{walled, g.main, walled, g.members[1]} {
		to := g.main
		if from != walled {
			to = walled
		}
		r.Case(fmt.Sprintf("%ssyncs-%d-%s-to-%s", p, i, from.Name, to.Name), func() error {
			return eventually(ctx, time.Minute, func() error {
				return syncs(ctx, g, from, to, fmt.Sprintf("dial-back %d", i), timeout)
			})
		})
	}
}

// stranger (S21): a device on the network that is in no group learns from the
// announcements a random name, the address, the port and the marks, and from the
// port, where it connects as a device would, a certificate that names nothing;
// after 10 seconds without a proof it is out. No packet of theirs has the name or
// the ID of a device or the name of the system.
func stranger(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/S21-stranger/"
	g := fleetGroup(ctx, r, f, "fleet/S21-stranger", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	var browser *Device
	// secrets is what a stranger must not see.
	secrets := []string{g.tag, "linux", "Linux"}
	if r.Do(p+"browser", func() error {
		for _, d := range g.members {
			id, err := deviceOf(ctx, d)
			if err != nil {
				return err
			}
			secrets = append(secrets, d.Name, id, id[:8])
		}
		var err error
		browser, err = startBrowser(ctx, f, f.net)
		return err
	}) != nil {
		return
	}
	tells := func(d *Device, what, text string) error {
		for _, s := range secrets {
			if strings.Contains(text, s) {
				return fmt.Errorf("%s of %s shows a stranger %q: %q", what, d.Name, s, text)
			}
		}
		return nil
	}
	r.Case(p+"mdns", func() error {
		for _, d := range g.members {
			at, err := placeOf(ctx, browser, d, 30*time.Second)
			if err != nil {
				return err
			}
			if _, err := at.marks(); err != nil {
				return fmt.Errorf("%s: %w", d.Name, err)
			}
			// Started anew it says all that it has to say on the network.
			if err := goodbye(ctx, browser, d); err != nil {
				return err
			}
		}
		packets, err := Run(ctx, browser, "base64 -w0 /tmp/mdns/packets", "")
		if err != nil {
			return err
		}
		raw, err := base64.StdEncoding.DecodeString(strings.TrimSpace(packets))
		if err != nil {
			return err
		}
		if !strings.Contains(string(raw), "_cbb") {
			return fmt.Errorf("the browser kept no packet of the devices (%d bytes)", len(raw))
		}
		return tells(g.main, "a packet", string(raw))
	})
	r.Case(p+"port", func() error {
		for _, d := range g.members {
			ip, err := fleetIP(ctx, d)
			if err != nil {
				return err
			}
			out, err := Run(ctx, browser, "cbbbench-forge tls-peek:"+ip+":8764", "")
			if err != nil {
				return err
			}
			if !strings.Contains(out, "speaks cbb/5") {
				return fmt.Errorf("%s does not answer a stranger's TLS, so this proves nothing: %q", d.Name, out)
			}
			if err := tells(d, "the port", out); err != nil {
				return err
			}
			var after int
			_, rest, _ := strings.Cut(out, "closed after ")
			if _, err := fmt.Sscanf(rest, "%ds", &after); err != nil || after > 12 || !strings.Contains(out, "said 0 bytes") {
				return fmt.Errorf("%s says something to a stranger, or keeps it for longer than 10 seconds: %q", d.Name, out)
			}
			_, _ = fmt.Fprintf(r.out, "%s's port shows a stranger: %s\n", d.Name, strings.ReplaceAll(strings.TrimSpace(out), "\n", "; "))
		}
		return nil
	})
	r.Case(p+"still-syncs", func() error {
		return syncs(ctx, g, g.members[1], g.members[2], "after a stranger looked", timeout)
	})
}
