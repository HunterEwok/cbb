// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"strings"
	"time"
)

// duplicates (Y15): a copy that reaches a member twice, straight from its sender
// and, because the answer took more than two seconds, out of its mailbox too, is
// written once. The forge watches the members' clipboards as a desktop connector
// does and counts the writes.
func duplicates(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Y15-duplicates/"
	g := fleetGroup(ctx, r, f, "fleet/Y15-duplicates", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	a, b, c, d := g.members[0], g.members[1], g.members[2], g.members[3]
	watchers := []*Device{b, c, d}
	names := map[*Device]string{}
	if r.Do(p+"connected", func() error {
		for _, m := range watchers {
			if err := syncs(ctx, g, a, m, "before", timeout); err != nil {
				return err
			}
			name, err := forgeOn(ctx, m)
			if err != nil {
				return err
			}
			names[m] = name
		}
		return nil
	}) != nil {
		return
	}
	// writes watches each of ws for secs seconds while act runs, and returns
	// how many times each wrote text.
	writes := func(ws []*Device, secs int, text string, act func() error) (map[*Device]int, error) {
		outs := make([]string, len(ws))
		errs := make(chan error, len(ws))
		for i, m := range ws {
			go func() {
				var err error
				outs[i], err = RunFor(ctx, m, fmt.Sprintf("%s watch:%d", names[m], secs), "", time.Duration(secs+20)*time.Second)
				errs <- err
			}()
		}
		time.Sleep(2 * time.Second)
		err := act()
		for range ws {
			if werr := <-errs; err == nil {
				err = werr
			}
		}
		n := map[*Device]int{}
		for i, m := range ws {
			n[m] = strings.Count(outs[i], "write "+text+"\n")
		}
		return n, err
	}
	r.Case("fleet/Y15-one-path-written-once", func() error {
		text := "cbb-bench-" + g.run + "-path"
		n, err := writes(watchers, 12, text, func() error { return Copy(ctx, a, text) })
		if err != nil {
			return err
		}
		for _, m := range watchers {
			if n[m] != 1 {
				return fmt.Errorf("%s wrote the text %d times, not once", m.Name, n[m])
			}
		}
		return nil
	})
	r.Case("fleet/Y15-two-paths-written-once", func() error {
		if _, err := serverOn(ctx, f, g); err != nil {
			return err
		}
		// b answers a after three seconds, and by then the copy is in its
		// mailbox as well.
		if _, err := Run(ctx, a, "tc qdisc replace dev eth0 root netem delay 3s", ""); err != nil {
			return err
		}
		defer func() { _, _ = Run(context.WithoutCancel(ctx), a, "tc qdisc del dev eth0 root || true", "") }()
		text := "cbb-bench-" + g.run + "-two-paths"
		n, err := writes([]*Device{b, c}, 20, text, func() error { return Copy(ctx, a, text) })
		if err != nil {
			return err
		}
		for m, times := range n {
			if times != 1 {
				return fmt.Errorf("%s wrote the text %d times, not once", m.Name, times)
			}
		}
		return nil
	})
}
