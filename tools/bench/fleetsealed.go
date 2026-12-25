// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"strings"
	"time"
)

// memHas reports whether the memory of d's service holds text, through
// forge memscan (forge/memscan.go); forgeOn must have put forge on d.
func memHas(ctx context.Context, d *Device, text string) (bool, error) {
	out, err := docker(ctx, "exec", "--privileged", d.Container, "/usr/local/bin/cbbbench-forge", "memscan", text)
	switch {
	case err != nil:
		return false, fmt.Errorf("memscan on %s: %w: %s", d.Name, err, strings.TrimSpace(out))
	case strings.Contains(out, "memscan: none"):
		return false, nil
	case strings.Contains(out, "memscan: found"):
		return true, nil
	}
	return false, fmt.Errorf("memscan on %s printed %q", d.Name, strings.TrimSpace(out))
}

// readsNone checks that neither the memory of d's service nor its state
// directory holds text.
func readsNone(ctx context.Context, d *Device, text, what string) error {
	has, err := memHas(ctx, d, text)
	if err != nil {
		return err
	}
	if has {
		return fmt.Errorf("the memory of %s holds %s in the clear", d.Name, what)
	}
	if out, err := Run(ctx, d, "grep -rlF -- "+shellQuote(text)+" /var/lib/cbb; true", ""); err != nil {
		return err
	} else if out = strings.TrimSpace(out); out != "" {
		return fmt.Errorf("%s keeps %s in the clear in %s", d.Name, what, out)
	}
	return nil
}

// readsIt checks that the memory of d's service holds text: the check
// that memscan sees what a reader holds, before trusting its "none".
func readsIt(ctx context.Context, d *Device, text string) error {
	return eventually(ctx, 30*time.Second, func() error {
		has, err := memHas(ctx, d, text)
		if err == nil && !has {
			err = fmt.Errorf("memscan does not find on %s the text it pastes", d.Name)
		}
		return err
	})
}

// joinedLater (Y36): a device that joins reads copies from the next one on:
// the copy made before it joined is sealed to the devices then in the group,
// so it never has its text, while the next copy reaches it.
func joinedLater(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Y36-joined-later/"
	g := fleetGroup(ctx, r, f, "fleet/Y36-joined-later", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	before := "cbb-bench " + g.run + " before it joined"
	if r.Do(p+"before", func() error { return syncs(ctx, g, a, b, "before it joined", timeout) }) != nil {
		return
	}
	var d *Device
	if r.Do(p+"join", func() error {
		var err error
		if d, err = f.Add(ctx); err != nil {
			return err
		}
		if _, err := pairOne(ctx, a, d); err != nil {
			return err
		}
		g.members = append(g.members, d)
		if err := shareClipboard(ctx, d); err != nil {
			return err
		}
		if _, err := forgeOn(ctx, d); err != nil {
			return err
		}
		return listsAs(ctx, []*Device{d}, a.Name, "online", false, timeout)
	}) != nil {
		return
	}
	r.Case("fleet/Y36-joined-later", func() error {
		// Whatever the devices tell each other at first has passed by now.
		time.Sleep(15 * time.Second)
		got, err := Paste(ctx, d)
		if err != nil {
			return err
		}
		if strings.TrimRight(got, "\r\n") == before {
			return fmt.Errorf("%s has the copy made before it joined", d.Name)
		}
		if err := readsNone(ctx, d, before, "the copy made before it joined"); err != nil {
			return err
		}
		next := "cbb-bench " + g.run + " after it joined"
		if err := Copy(ctx, a, next); err != nil {
			return err
		}
		if err := arrives(ctx, d, next, timeout); err != nil {
			return err
		}
		return readsIt(ctx, d, next)
	})
}
