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

// cache (O9): the content of a copied file is on the sender's disk sealed, for
// the service alone, for as long as the copy lives; it goes a minute after
// another copy took its place, without a word of anybody, and a restart removes
// it.
func cache(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/O9-cache/"
	g := fleetGroup(ctx, r, f, "fleet/O9-cache", 2)
	if g == nil || len(g.members) != 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	mark := "cbb-bench " + g.run + " O9"
	holds := func(want bool, within time.Duration) error {
		return eventually(ctx, within, func() error {
			fs, err := contents(ctx, a)
			if err == nil && (len(fs) > 0) != want {
				err = fmt.Errorf("%s holds %d files with content, want some: %v", a.Name, len(fs), want)
			}
			return err
		})
	}
	copies := func(name string) error {
		file := "/tmp/o9/" + name
		if _, err := Run(ctx, a, "mkdir -p /tmp/o9 && yes '"+mark+"' | head -c 300000 >"+file, ""); err != nil {
			return err
		}
		if _, err := RunFor(ctx, a, "cbb copy "+file, "", time.Minute); err != nil {
			return err
		}
		return holds(true, timeout)
	}
	if r.Do(p+"sealed", func() error {
		if err := copies("one"); err != nil {
			return err
		}
		fs, err := contents(ctx, a)
		if err != nil {
			return err
		}
		for _, l := range fs {
			if !strings.HasPrefix(l, "600 ") {
				return fmt.Errorf("a file with the content of a copy is not for the service alone: %s", l)
			}
		}
		out, err := Run(ctx, a, "grep -rl -- '"+mark+"' /var/lib/cbb /run/cbb || true", "")
		if err == nil && strings.TrimSpace(out) != "" {
			err = fmt.Errorf("the copied file is readable on %s's disk: %s", a.Name, out)
		}
		return err
	}) != nil {
		return
	}
	r.Case(p+"replaced", func() error {
		if err := syncs(ctx, g, a, b, "replaces the file", timeout); err != nil {
			return err
		}
		// No copy follows: the content goes all the same.
		return holds(false, contentKeep+30*time.Second)
	})
	r.Case(p+"restart", func() error {
		if err := copies("two"); err != nil {
			return err
		}
		if _, err := Run(ctx, a, fleetKill, ""); err != nil {
			return err
		}
		return eventually(ctx, 30*time.Second, func() error {
			if _, err := Run(ctx, a, "cbb status", ""); err != nil {
				return err
			}
			return holds(false, 0)
		})
	})
}
