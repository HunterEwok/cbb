// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"strings"
	"time"
)

// contentKeep is how long the service keeps the content of a copy that is over
// (docs/bus.md, "Images and files").
const contentKeep = time.Minute

// contents lists the files on d's disk with the content of copies, a line each,
// "MODE NAME".
func contents(ctx context.Context, d *Device) ([]string, error) {
	out, err := Run(ctx, d, "find /var/lib/cbb -type f -name '*.content' -printf '%m %f\\n'", "")
	return strings.Split(strings.TrimSpace(out), "\n")[:strings.Count(out, "\n")], err
}

// cache (O9): a file on its way is on no disk readable, and what a device keeps
// of it is for its service alone; the sender keeps nothing of it a minute after
// it was delivered, nor after a restart.
func cache(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/O9-cache/"
	g := fleetGroup(ctx, r, f, "fleet/O9-cache", 2)
	if g == nil || len(g.members) != 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	mark := "cbb-bench " + g.run + " O9"
	sends := func(name string) error {
		file := "/tmp/o9/" + name
		if _, err := Run(ctx, a, "mkdir -p /tmp/o9 && yes '"+mark+"' | head -c 300000 >"+file, ""); err != nil {
			return err
		}
		_, err := send(ctx, a, b, file, time.Minute)
		return err
	}
	if r.Do(p+"sealed", func() error {
		if err := sends("one"); err != nil {
			return err
		}
		for _, d := range g.members {
			fs, err := contents(ctx, d)
			if err != nil {
				return err
			}
			for _, l := range fs {
				if !strings.HasPrefix(l, "600 ") {
					return fmt.Errorf("a file with content on %s is not for the service alone: %s", d.Name, l)
				}
			}
			out, err := Run(ctx, d, "grep -rl -- '"+mark+"' /var/lib/cbb /run/cbb || true", "")
			if err != nil {
				return err
			}
			if strings.TrimSpace(out) != "" {
				return fmt.Errorf("the file sent is readable on the disk of %s: %s", d.Name, out)
			}
		}
		return nil
	}) != nil {
		return
	}
	sendsNoMore := func(within time.Duration) error {
		return eventually(ctx, within, func() error {
			fs, err := contents(ctx, a)
			if err == nil && len(fs) > 0 {
				err = fmt.Errorf("%s still holds %d files with content", a.Name, len(fs))
			}
			return err
		})
	}
	r.Case(p+"delivered", func() error { return sendsNoMore(contentKeep + 30*time.Second) })
	r.Case(p+"restart", func() error {
		if err := sends("two"); err != nil {
			return err
		}
		if _, err := Run(ctx, a, fleetKill, ""); err != nil {
			return err
		}
		return eventually(ctx, 30*time.Second, func() error {
			if _, err := Run(ctx, a, "cbb status", ""); err != nil {
				return err
			}
			return sendsNoMore(0)
		})
	})
}
