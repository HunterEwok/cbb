// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"net"
	"slices"
	"strings"
	"time"
)

// smallOptions (H5): the small device's options: cbb service -port moves the
// member port, -no-listen opens none, -no-mdns publishes nothing on UDP 5353
// and -peer dials a computer at its address, so that the small device syncs
// with mDNS off; -name is what the main device asks about.
func smallOptions(ctx context.Context, r *Report, f *Fleet, g *benchGroup, main, small *Device, timeout time.Duration) {
	const p = "fleet/H5-small-options/"
	// with restarts the small device's service with opts and waits until
	// it answers.
	with := func(opts string) error { return smallRestart(ctx, small, opts) }
	defer func() { _ = with("") }()
	r.Case(p+"port", func() error {
		if err := with("-name small-hello -port 8800"); err != nil {
			return err
		}
		// The service answers cbb status before it binds the member port.
		if err := eventually(ctx, 20*time.Second, func() error {
			open, err := ports(ctx, small, "t")
			if err == nil && !slices.Equal(open, []string{"8800"}) {
				err = fmt.Errorf("with -port 8800 the small device has the ports %v open", open)
			}
			return err
		}); err != nil {
			return err
		}
		return syncs(ctx, g, main, small, "with -port 8800", timeout)
	})
	r.Case(p+"no-listen", func() error {
		if err := with("-no-listen"); err != nil {
			return err
		}
		// It still connects to the computers.
		if err := syncs(ctx, g, main, small, "with -no-listen", timeout); err != nil {
			return err
		}
		open, err := ports(ctx, small, "t")
		if err == nil && len(open) > 0 {
			err = fmt.Errorf("with -no-listen the small device has the ports %v open", open)
		}
		return err
	})
	r.Case(p+"no-mdns-peer", func() error {
		ip, err := fleetIP(ctx, main)
		if err != nil {
			return err
		}
		if err := with("-no-mdns -peer " + net.JoinHostPort(ip, "8764")); err != nil {
			return err
		}
		if err := syncs(ctx, g, main, small, "with -no-mdns and -peer", timeout); err != nil {
			return err
		}
		open, err := ports(ctx, small, "u")
		if err == nil && len(open) > 0 {
			err = fmt.Errorf("with -no-mdns the small device has the UDP ports %v open", open)
		}
		return err
	})
	r.Case(p+"join-no-mdns", func() error {
		// Without mDNS nobody finds it by its digits; the line of its QR code
		// has its address. The main device asks by the name of -name.
		fresh, err := f.AddSmall(ctx)
		if err != nil {
			return err
		}
		if err := smallRestart(ctx, fresh, "-name h5-fresh -no-mdns"); err != nil {
			return err
		}
		pr, err := startPairing(ctx, main, fresh, byNewLink)
		if err != nil {
			return err
		}
		defer pr.stop()
		if pr.name != "h5-fresh" {
			return pr.main.failed(fmt.Errorf("it asks about %q, not %q", pr.name, "h5-fresh"))
		}
		if err := pr.admit(); err != nil {
			return err
		}
		return listsAs(ctx, []*Device{main}, "h5-fresh", "", false, timeout)
	})
}

// smallRestart restarts the small device's service in a fleet container with
// the options opts of cbb service and waits until it answers.
func smallRestart(ctx context.Context, small *Device, opts string) error {
	if _, err := Run(ctx, small, "echo '"+opts+"' >/tmp/cbb-run-opts && pkill -f '^cbb service' ; true", ""); err != nil {
		return err
	}
	return eventually(ctx, 20*time.Second, func() error {
		out, err := Run(ctx, small, "pgrep -af '^cbb service'; cbb status", "")
		if err == nil && !strings.Contains(out, strings.TrimSpace("cbb service "+opts)) {
			err = fmt.Errorf("the small device runs %q, not with %s", firstLine(out), opts)
		}
		return err
	})
}
