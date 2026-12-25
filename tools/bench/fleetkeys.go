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

// What cbb new and cbb recovery say of keys in a file: how to agree, and what it
// means (member/src/cli.rs).
const (
	agrees = "-keys-in-file agrees to that"
	guard  = "The group's keys are in a file here: guard this computer"
)

// fileKeys (K11): keys in files, where a computer has no hardware for them: the
// person of a new group agrees to that first, asked or by -keys-in-file; cbb new
// then warns, and every list marks each device's key. Such a device may be an
// admin, whose mark gives it no right.
func fileKeys(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/K11-file-keys/"
	var ds []*Device
	if r.Do(p+"start", func() error {
		var err error
		ds, err = f.AddN(ctx, 2)
		return err
	}) != nil {
		return
	}
	root, m := ds[0], ds[1]
	r.Case(p+"nobody-agreed", func() error {
		// With nobody asked it says how to agree, and ends with a code of its own.
		if err := errorShown(ctx, root, errorCase{cmd: "cbb new -yes", want: []string{agrees}}); err != nil {
			return err
		}
		out, err := Run(ctx, root, "cbb new -yes >/dev/null 2>&1; echo $?", "")
		if err == nil && strings.TrimSpace(out) != needsFile {
			err = fmt.Errorf("cbb new -yes without consent to keys in a file ended with %s, not %s", strings.TrimSpace(out), needsFile)
		}
		return errors.Join(err, inNoGroup(ctx, root), keepsNothing(ctx, root))
	})
	r.Case(p+"person-says-no", func() error {
		t, err := startTalk(ctx, root, "cbb new")
		if err != nil {
			return err
		}
		defer t.stop()
		if _, err := t.see(inFileRE, joinTime); err != nil {
			return err
		}
		if err := t.say("n"); err != nil {
			return err
		}
		if err := t.refuses("No group was made.", joinTime); err != nil {
			return err
		}
		if sheetOf(t.shown()) != "" {
			return t.failed(errors.New("it showed a recovery key of a group that nobody agreed to"))
		}
		return errors.Join(inNoGroup(ctx, root), keepsNothing(ctx, root))
	})
	if r.Do(p+"new-warns", func() error {
		return succeeds(ctx, root, "cbb new -yes -keys-in-file", "", guard)
	}) != nil {
		return
	}
	if r.Do(p+"join", func() error {
		_, err := pairOne(ctx, root, m)
		return err
	}) != nil {
		return
	}
	r.Case(p+"status-marks", func() error {
		return errors.Join(listsAs(ctx, ds, root.Name, "in a file", false, timeout), listsAs(ctx, ds, m.Name, "in a file", false, timeout))
	})
	r.Case(p+"an-admin-too", func() error { return makeAdmin(ctx, root, m, ds, timeout) })
	fails(ctx, r, p+"no-other-flag", root, errorCase{cmd: "cbb admin -allow-file-key " + m.Name, want: []string{"usage: cbb admin"}})
}
