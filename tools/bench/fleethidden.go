// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"strings"
	"time"
)

// isHidden tells whether d's clipboard for the group holds a hidden text: cbb
// paste -terminal refuses one without -hidden.
func isHidden(ctx context.Context, d *Device, text string) (bool, error) {
	out, err := runOut(ctx, d, "cbb paste -terminal", time.Minute)
	switch {
	case err != nil && strings.Contains(out, holdsHidden):
		return true, nil
	case err != nil:
		return false, fmt.Errorf("%w: %s", err, strings.TrimSpace(out))
	case strings.TrimSpace(out) == text:
		return false, nil
	}
	return false, fmt.Errorf("%s pastes %q, not %q", d.Name, out, text)
}

// hiddenKept is how many hidden texts a device remembers, its own and those of
// others.
const hiddenKept = 64

// hiddenMemory (Y34, the fleet's part): a text sent hidden stays hidden, on the
// sender and the receiver, when either of them sends it again without the mark;
// a device remembers 64 of them, so after 64 more the first is a plain text
// again while the next, and the last, are still hidden.
func hiddenMemory(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Y34-hidden-memory/"
	g := fleetGroup(ctx, r, f, "fleet/Y34-hidden-memory", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	first := "cbb-bench " + g.run + " hidden 0"
	// copyAs sends text from d with the flags, and waits until cbb paste on
	// each of on says whether it is hidden.
	copyAs := func(d *Device, text, flags string, hidden bool, on ...*Device) error {
		if _, err := Run(ctx, d, "cbb copy "+flags, text); err != nil {
			return err
		}
		for _, to := range on {
			if err := eventually(ctx, timeout, func() error {
				got, err := isHidden(ctx, to, text)
				if err == nil && got != hidden {
					err = fmt.Errorf("on %s, %q is hidden: %v, want %v", to.Name, text, got, hidden)
				}
				return err
			}); err != nil {
				return err
			}
		}
		return nil
	}
	plain := func(n int) error {
		if err := copyAs(a, fmt.Sprintf("cbb-bench %s plain %d", g.run, n), "", false, a, b); err != nil {
			return fmt.Errorf("a plain text after it: %w", err)
		}
		return nil
	}
	r.Case(p+"stays-hidden", func() error {
		if err := syncs(ctx, g, a, b, "before the hidden texts", timeout); err != nil {
			return err
		}
		if err := copyAs(a, first, "-hidden", true, a, b); err != nil {
			return fmt.Errorf("sent hidden: %w", err)
		}
		for i, d := range []*Device{a, b} {
			if err := plain(i); err != nil {
				return err
			}
			if err := copyAs(d, first, "", true, a, b); err != nil {
				return fmt.Errorf("sent again by %s without the mark: %w", d.Name, err)
			}
		}
		return nil
	})
	r.Case(p+"opened-with-the-flag", func() error {
		return succeeds(ctx, b, "cbb paste -terminal -hidden", "", first)
	})
	r.Case(p+"holds-64", func() error {
		// 64 more, all different, in one go on a.
		loop := fmt.Sprintf("for i in $(seq 1 %d); do printf 'cbb-bench %s hidden %%s' $i | cbb copy -hidden || exit 1; done", hiddenKept, g.run)
		if _, err := RunFor(ctx, a, loop, "", 5*time.Minute); err != nil {
			return err
		}
		if err := copyAs(a, first, "", false, a); err != nil {
			return fmt.Errorf("the oldest of %d hidden texts: %w", hiddenKept+1, err)
		}
		// The oldest kept, and so every later one, is still hidden.
		for _, i := range []int{1, hiddenKept} {
			if err := copyAs(a, fmt.Sprintf("cbb-bench %s hidden %d", g.run, i), "", true, a); err != nil {
				return err
			}
		}
		return nil
	})
}
