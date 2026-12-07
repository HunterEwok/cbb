// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"strings"
	"time"
)

// fileKeys (K11): a group whose root and admins keep their keys in files
// says so: cbb new warns on the root, cbb status marks each device's keys,
// and a computer with a file key is never made an admin, though it may be
// a hub (D-151). The offer to move to a proven root is the phone's (ui).
func fileKeys(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/K11-file-keys/"
	ds := make([]*Device, 2)
	if r.Do(p+"start", func() error {
		for i := range ds {
			var err error
			if ds[i], err = f.Add(ctx, adminInFile+"=no"); err != nil {
				return err
			}
		}
		return nil
	}) != nil {
		return
	}
	root, m := ds[0], ds[1]
	r.Case(p+"new-warns", func() error {
		return succeeds(ctx, root, "cbb new", "", "Its root key is a file here: guard this computer")
	})
	r.Case(p+"join", func() error {
		_, err := pairOne(ctx, root, m)
		return err
	})
	r.Case(p+"status-marks", func() error {
		return eventually(ctx, 20*time.Second, func() error {
			for _, d := range ds {
				row, err := statusRow(ctx, root, d.Name)
				if err != nil {
					return err
				}
				if !strings.Contains(row, "in a file") {
					return fmt.Errorf("cbb status does not mark %s's keys as in a file: %q", d.Name, row)
				}
			}
			return nil
		})
	})
	fails(ctx, r, p+"admin-refused", root, errorCase{cmd: "cbb admin " + m.Name, want: []string{"keeps its keys in a file", "hub"}})
	fails(ctx, r, p+"no-flag-allows-it", root, errorCase{cmd: "cbb admin -allow-file-key " + m.Name, want: []string{"usage: cbb admin"}})
}
