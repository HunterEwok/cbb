// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"math/rand/v2"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"time"
)

// cutShows is how long after the network of a device was cut every other one is sure
// to have noticed: a connection that broke off without a word looks alive until nothing
// came over it for 7 seconds (docs/bus.md, "A silent connection").
const cutShows = 8 * time.Second

// walkSteps is how many steps the random walk takes.
const walkSteps = 200

// deviceIDRE matches a device ID, the last column of cbb status.
var deviceIDRE = regexp.MustCompile(`^[0-9a-f]{8,}$`)

// walker is a member of the walk's group as the walk expects every member
// to list it.
type walker struct {
	d        *Device
	id, name string
	mark     string // the ADMIN column: "root", "admin" or ""
	text     string // the last text copied since it joined or began anew
}

// randomWalk (G40): steps chosen at random among join, leave, remove, make admin,
// take the rights back, restart, sleep, network cut and copy; after each step every
// member lists the same devices with the admin marks the steps gave them, is
// connected to each other one, and holds the last text copied since it joined or began
// anew. The seed is printed, and CBB_BENCH_SEED repeats a walk.
func randomWalk(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G40-random-walk/"
	g := fleetGroup(ctx, r, f, "fleet/G40-random-walk", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	var spares []*Device
	if r.Do(p+"spares", func() error {
		var err error
		spares, err = f.AddN(ctx, 2)
		return err
	}) != nil {
		return
	}
	seed := uint64(time.Now().UnixNano())
	if s, err := strconv.ParseUint(os.Getenv("CBB_BENCH_SEED"), 10, 64); err == nil {
		seed = s
	}
	_, _ = fmt.Fprintf(r.out, "G40: seed %d\n", seed)
	rng := rand.New(rand.NewPCG(seed, seed))

	var live []*walker
	if r.Do(p+"members", func() error {
		for i, d := range g.members {
			id, err := deviceOf(ctx, d)
			if err != nil {
				return err
			}
			w := &walker{d: d, id: id, name: d.Name}
			if i == 0 {
				w.mark = "root"
			}
			live = append(live, w)
		}
		return nil
	}) != nil {
		return
	}
	with := func(mark string) []*walker {
		return slices.DeleteFunc(slices.Clone(live), func(w *walker) bool { return w.mark != mark })
	}
	pick := func(ws []*walker) *walker { return ws[rng.IntN(len(ws))] }
	root := func() *walker { return with("root")[0] }
	copyFrom := func(step int, w *walker) error {
		// A device that joins later keeps its own clipboard: the group's
		// text is too old for it (Y20).
		text := fmt.Sprintf("cbb-bench G40 step %d from %s", step, w.name)
		for _, x := range live {
			x.text = text
		}
		return Copy(ctx, w.d, text)
	}
	// copyPast copies on from while w hears nothing. A copy goes once, so w may
	// have it or not.
	copyPast := func(step int, w, from *walker) error {
		text := fmt.Sprintf("cbb-bench G40 step %d from %s", step, from.name)
		for _, x := range live {
			x.text = text
		}
		w.text = ""
		return Copy(ctx, from.d, text)
	}
	drop := func(w *walker) {
		live = slices.DeleteFunc(slices.Clone(live), func(x *walker) bool { return x == w })
		spares = append(spares, w.d)
	}
	isolate := func(d *Device) error {
		_, err := Run(ctx, d, "iptables -I INPUT -i eth0 -j DROP && iptables -I OUTPUT -o eth0 -j DROP", "")
		return err
	}
	// settle waits until every member lists the devices as the walk expects and
	// holds the last text copied since it joined.
	settle := func() error {
		want := map[string]string{}
		for _, w := range live {
			want[w.id] = w.name + " | " + w.mark
		}
		for _, w := range live {
			if err := eventually(ctx, 3*timeout, func() error {
				got, online, err := devicesView(ctx, w.d)
				if err != nil {
					return err
				}
				if !maps.Equal(got, want) {
					return fmt.Errorf("%s (%s) lists %v, not %v", w.name, w.d.Name, got, want)
				}
				// Connected to every other member, as the next step may need.
				for _, x := range live {
					if x != w && !online[x.id] {
						return fmt.Errorf("%s (%s) is not connected to %s", w.name, w.d.Name, x.name)
					}
				}
				return nil
			}); err != nil {
				return err
			}
			if w.text != "" {
				if err := arrives(ctx, w.d, w.text, timeout); err != nil {
					return err
				}
			}
		}
		return nil
	}

	type action struct {
		name   string
		weight int
		can    func() bool
		do     func(step int) (string, error)
	}
	others := func() []*walker { return append(with(""), with("admin")...) }
	acts := []action{
		{"copy", 6, func() bool { return true }, func(step int) (string, error) {
			w := pick(live)
			return w.name, copyFrom(step, w)
		}},
		{"join", 3, func() bool { return len(spares) > 0 }, func(int) (string, error) {
			d, by := spares[0], root()
			if _, err := pairOne(ctx, by.d, d); err != nil {
				return "", err
			}
			spares = spares[1:]
			if err := setMode(ctx, d, "shared"); err != nil {
				return "", err
			}
			id, err := deviceOf(ctx, d)
			if err != nil {
				return "", err
			}
			live = append(live, &walker{d: d, id: id, name: d.Name})
			return d.Name + " by " + by.name, nil
		}},
		{"remove", 3, func() bool { return len(live) > 3 }, func(int) (string, error) {
			w := pick(others())
			if _, err := Run(ctx, root().d, "cbb remove "+w.id, ""); err != nil {
				return "", err
			}
			drop(w)
			return w.name, overFor(ctx, w.d, wasRemoved, 3*timeout)
		}},
		{"leave", 2, func() bool { return len(live) > 3 }, func(int) (string, error) {
			// The main device lists it until it is removed there.
			w := pick(others())
			if err := succeeds(ctx, w.d, "cbb leave -yes", "", "Left the group"); err != nil {
				return "", err
			}
			if _, err := Run(ctx, root().d, "cbb remove "+w.id, ""); err != nil {
				return "", err
			}
			drop(w)
			return w.name, errors.Join(inNoGroup(ctx, w.d), keepsNothing(ctx, w.d))
		}},
		{"admin", 2, func() bool { return len(with("")) > 0 }, func(int) (string, error) {
			w := pick(with(""))
			if err := succeeds(ctx, root().d, "cbb admin "+w.id, "", "is an admin now"); err != nil {
				return "", err
			}
			w.mark = "admin"
			return w.name, nil
		}},
		{"revoke", 2, func() bool { return len(with("admin")) > 0 }, func(int) (string, error) {
			w := pick(with("admin"))
			if err := succeeds(ctx, root().d, "cbb admin -revoke "+w.id, "", "is no admin any more"); err != nil {
				return "", err
			}
			w.mark = ""
			return w.name, nil
		}},
		{"restart", 3, func() bool { return true }, func(int) (string, error) {
			// It begins with nothing of the group's: a copy goes once, and nobody
			// sends it again to a device that began anew.
			w := pick(live)
			w.text = ""
			return w.name, signalService(ctx, w.d, "KILL")
		}},
		{"sleep", 2, func() bool { return len(live) > 1 }, func(step int) (string, error) {
			w := pick(live)
			if _, err := docker(ctx, "pause", w.d.Container); err != nil {
				return "", err
			}
			from := pick(slices.DeleteFunc(slices.Clone(live), func(x *walker) bool { return x == w }))
			err := copyPast(step, w, from)
			time.Sleep(time.Duration(rng.IntN(20)) * time.Second)
			if _, uerr := docker(ctx, "unpause", w.d.Container); uerr != nil {
				return "", uerr
			}
			return w.name + ", copied on " + from.name, err
		}},
		{"cut", 2, func() bool { return len(live) > 1 }, func(step int) (string, error) {
			w := pick(live)
			if err := isolate(w.d); err != nil {
				return "", err
			}
			dark := time.Now()
			from := pick(slices.DeleteFunc(slices.Clone(live), func(x *walker) bool { return x == w }))
			err := copyPast(step, w, from)
			time.Sleep(time.Duration(rng.IntN(40)) * time.Second)
			err = errors.Join(err, heal(ctx, w.d))
			// Before that a device may still show as online whose connection is dead, and
			// a copy goes once. In a sleep the system goes on answering, so there the
			// connections stay alive.
			time.Sleep(time.Until(dark.Add(cutShows)))
			return w.name + ", copied on " + from.name, err
		}},
	}
	total := 0
	for _, a := range acts {
		total += a.weight
	}
	counts := map[string]int{}
	r.Case(p+"walk", func() error {
		for step := range walkSteps {
			var a action
			for {
				n := rng.IntN(total)
				for _, x := range acts {
					if n -= x.weight; n < 0 {
						a = x
						break
					}
				}
				if a.can() {
					break
				}
			}
			what, err := a.do(step)
			_, _ = fmt.Fprintf(r.out, "G40: step %d: %s %s\n", step, a.name, what)
			if err != nil {
				return fmt.Errorf("step %d, %s %s: %w", step, a.name, what, err)
			}
			if err := settle(); err != nil {
				// What each member said, for the cause.
				for _, w := range live {
					st, _ := Run(context.WithoutCancel(ctx), w.d, "cbb status", "")
					logs, _ := docker(context.WithoutCancel(ctx), "logs", "--tail", "40", w.d.Container)
					_, _ = fmt.Fprintf(r.out, "G40: %s (%s, %s):\n%s\n%s\n", w.name, w.d.Name, w.id, st, logs)
				}
				return fmt.Errorf("after step %d, %s %s (seed %d): %w", step, a.name, what, seed, err)
			}
			counts[a.name]++
		}
		_, _ = fmt.Fprintf(r.out, "G40: %d steps: %v\n", walkSteps, counts)
		return nil
	})
}

// devicesView is the devices list cbb status shows on d: for each device
// ID its name and its ADMIN column, "name | mark", with " *" kept on the
// name of a device not in the devices list yet; and the devices it is
// connected to.
func devicesView(ctx context.Context, d *Device) (map[string]string, map[string]bool, error) {
	out, err := Run(ctx, d, "cbb status", "")
	if err != nil {
		return nil, nil, err
	}
	lines := strings.Split(out, "\n")
	head := slices.IndexFunc(lines, func(l string) bool { return strings.HasPrefix(l, "NAME ") && strings.Contains(l, " ADMIN ") })
	if head < 0 {
		return nil, nil, fmt.Errorf("%s shows no devices list", d.Name)
	}
	h := lines[head]
	// col is a row's cell under the column name, up to the column after it.
	col := func(l, name string) string {
		from := strings.Index(h, name)
		to := from + len(name)
		to += len(h[to:]) - len(strings.TrimLeft(h[to:], " "))
		return strings.TrimSpace(l[from:min(to, len(l))])
	}
	for _, name := range []string{"ADMIN", "SEEN", "ID"} {
		if !strings.Contains(h, name) {
			return nil, nil, fmt.Errorf("the devices list of %s has no column %s: %q", d.Name, name, h)
		}
	}
	view, online := map[string]string{}, map[string]bool{}
	for _, l := range lines[head+1:] {
		fs := strings.Fields(l)
		if len(fs) == 0 || !deviceIDRE.MatchString(fs[len(fs)-1]) || len(l) < len(h) {
			break
		}
		id := fs[len(fs)-1]
		view[id] = strings.Replace(col(l, "NAME"), " (this device)", "", 1) + " | " + col(l, "ADMIN")
		online[id] = col(l, "SEEN") == "online"
	}
	return view, online, nil
}
