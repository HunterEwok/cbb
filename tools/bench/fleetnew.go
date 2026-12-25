// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"regexp"
	"time"
)

// What cbb new asks and says, and cbb recovery about keys in a file; keep these in step with member/src/cli.rs.
var (
	inFileRE  = regexp.MustCompile(`Go on, with the group's keys in a file here\? \[y/N\] `)
	keptRE    = regexp.MustCompile(`Did you keep the recovery key\? \[y/N\] `)
	withoutRE = regexp.MustCompile(`Make the group without a kept recovery key\? \[y/N\] `)
	createdRE = regexp.MustCompile(`Created the group ([0-9a-f]{4}(?: [0-9a-f]{4}){3});`)
	noneRE    = regexp.MustCompile(`No group was made\.`)
)

// needsFile is the exit code of cbb new and cbb recovery with nobody to ask and no consent to keys
// in a file (member/src/confirm.rs).
const needsFile = "79"

// inNoGroup waits until d's service answers and is in no group.
func inNoGroup(ctx context.Context, d *Device) error {
	return eventually(ctx, 20*time.Second, func() error {
		tag, err := groupOf(ctx, d)
		if err == nil && tag != "" {
			err = fmt.Errorf("%s is in group %s", d.Name, tag)
		}
		return err
	})
}

// makeGroup (G1): cbb new makes a group only once the person kept its
// recovery key, or wants the group without it. Whatever breaks off before that
// leaves no group, and the next cbb new makes one.
func makeGroup(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/G1-new/"
	var d *Device
	if r.Do(p+"start", func() error {
		var err error
		d, err = f.Add(ctx)
		return err
	}) != nil {
		return
	}
	// asks runs cbb new up to its question about the recovery key; the person
	// agrees to keys in a file before that.
	asks := func() (*talk, error) {
		t, err := startTalk(ctx, d, "cbb new")
		if err != nil {
			return nil, err
		}
		if _, err = t.see(inFileRE, joinTime); err == nil {
			err = t.say("y")
		}
		if err == nil {
			_, err = t.see(keptRE, joinTime)
		}
		if err != nil {
			t.stop()
			return nil, err
		}
		if sheetOf(t.shown()) == "" {
			t.stop()
			return nil, t.failed(errors.New("it asks about a recovery key that it did not show"))
		}
		return t, nil
	}
	// answers goes through cbb new with these answers up to what it says then.
	answers := func(says *regexp.Regexp, lines ...string) (*talk, error) {
		t, err := asks()
		if err != nil {
			return nil, err
		}
		defer t.stop()
		for i, l := range lines {
			if i == 1 {
				if _, err := t.see(withoutRE, joinTime); err != nil {
					return nil, err
				}
			}
			if err := t.say(l); err != nil {
				return nil, err
			}
		}
		if _, err := t.see(says, joinTime); err != nil {
			return nil, err
		}
		return t, t.wait(joinTime)
	}
	r.Case(p+"no-key-no-group", func() error {
		t, err := answers(noneRE, "n", "n")
		if err != nil {
			return err
		}
		if t.err == nil {
			return t.failed(errors.New("it made no group and did not fail"))
		}
		return inNoGroup(ctx, d)
	})
	r.Case(p+"nobody-answers", func() error {
		out, err := Run(ctx, d, "cbb new -keys-in-file </dev/null", "")
		var re *RunError
		if !errors.As(err, &re) || !noneRE.MatchString(re.Output) {
			return fmt.Errorf("with nobody to answer cbb new did not say that no group was made: %q", lastLines(out, 2))
		}
		return inNoGroup(ctx, d)
	})
	// Each way that it breaks off at the question: a closed terminal, and a
	// service that dies.
	for _, c := range []struct {
		name string
		ends func(*talk) error
	}{
		{"command-gone", func(t *talk) error { t.stop(); return nil }},
		{"service-killed", func(t *talk) error { return signalService(ctx, d, "KILL") }},
	} {
		r.Case(p+c.name, func() error {
			t, err := asks()
			if err != nil {
				return err
			}
			defer t.stop()
			if err := c.ends(t); err != nil {
				return err
			}
			return inNoGroup(ctx, d)
		})
	}
	// The next one makes a group, whatever went before.
	for _, c := range []struct {
		name  string
		lines []string
	}{{"key-kept", []string{"y"}}, {"without-key", []string{"n", "y"}}} {
		r.Case(p+c.name, func() error {
			t, err := answers(createdRE, c.lines...)
			if err != nil {
				return err
			}
			if err := t.end(joinTime); err != nil {
				return err
			}
			said := createdRE.FindStringSubmatch(t.shown())
			if err := isInGroup(ctx, d, said[1]); err != nil {
				return err
			}
			if err := errorShown(ctx, d, errorCase{cmd: "cbb new -yes -keys-in-file", want: []string{"in a group already"}}); err != nil {
				return err
			}
			// Killed now, it still has the group.
			if err := signalService(ctx, d, "KILL"); err != nil {
				return err
			}
			if err := eventually(ctx, 20*time.Second, func() error { return isInGroup(ctx, d, said[1]) }); err != nil {
				return err
			}
			if _, err := Run(ctx, d, "cbb leave -yes", ""); err != nil {
				return err
			}
			return inNoGroup(ctx, d)
		})
	}
}
