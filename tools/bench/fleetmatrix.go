// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"
)

// joinMatrix (G41, Y6 in part): by each way of a joining a device joins, syncs
// both ways, is removed by the main device, and is then in no group; a device
// on another subnet, which joins by the line of the main device's QR code,
// syncs with the main device there. The phones, small devices and the other systems are
// the real devices'.
func joinMatrix(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G41-matrix/"
	g := fleetGroup(ctx, r, f, "fleet/G41-matrix", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	root, witness := g.members[0], g.members[1]
	for _, w := range ways {
		name := p + string(w) + "/"
		var d *Device
		if r.Do(name+"join", func() error {
			var err error
			if d, err = f.Add(ctx); err != nil {
				return err
			}
			if _, err := pairBy(ctx, root, d, w); err != nil {
				return err
			}
			return shareClipboard(ctx, d)
		}) != nil {
			continue
		}
		r.Case(name+"syncs", func() error {
			if err := eventually(ctx, time.Minute, func() error { return syncs(ctx, g, d, witness, "from "+d.Name, timeout) }); err != nil {
				return err
			}
			return syncs(ctx, g, witness, d, "to "+d.Name, timeout)
		})
		r.Case(name+"removed", func() error {
			if _, err := Run(ctx, root, "cbb remove "+d.Name, ""); err != nil {
				return err
			}
			if err := listsAs(ctx, []*Device{root, witness}, d.Name, "", true, timeout); err != nil {
				return err
			}
			return inNoGroup(ctx, d)
		})
		r.Case(name+"refused", func() error {
			// Alone it copies nothing, and the group's copies pass it by.
			fails := errorShown(ctx, d, errorCase{cmd: "cbb copy", stdin: "from a removed device", want: []string{"in no group", "not in a group"}})
			return errors.Join(fails, syncs(ctx, g, root, witness, "after "+d.Name+" was removed", timeout), hasNot(ctx, d, "after "+d.Name+" was removed"))
		})
	}
	// Y6: a device on another network, on which the main device is too, joins and
	// syncs there. No device passes a copy on, so the two that do not reach each
	// other get none of each other's.
	r.Case("fleet/Y6-subnets", func() error {
		other, err := f.Network(ctx)
		if err != nil {
			return err
		}
		d, err := f.AddOn(ctx, other)
		if err != nil {
			return err
		}
		if _, err := docker(ctx, "network", "connect", other, root.Container); err != nil {
			return err
		}
		// The person says that the group is on this network too.
		if _, err := Run(ctx, root, "cbb network", ""); err != nil {
			return err
		}
		if _, err := pairBy(ctx, root, d, byMainLink); err != nil {
			return err
		}
		if err := shareClipboard(ctx, d); err != nil {
			return err
		}
		if err := eventually(ctx, time.Minute, func() error { return syncs(ctx, g, d, root, "across subnets", timeout) }); err != nil {
			return err
		}
		return syncs(ctx, g, root, d, "back across subnets", timeout)
	})
}

// hasNot checks that cbb paste on d prints nothing with text in it.
func hasNot(ctx context.Context, d *Device, text string) error {
	out, _ := Run(ctx, d, "cbb paste 2>&1; true", "")
	if strings.Contains(out, text) {
		return fmt.Errorf("%s has %q", d.Name, text)
	}
	return nil
}
