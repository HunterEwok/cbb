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

// clockFile is where a computer of the clock cases reads how far its clock is
// off: "+3h" or "-8m" from the real time, "@1970-01-01 00:01:00" for a clock that
// started there, "+0" for the right one.
const clockFile = "/etc/cbb-bench-clock"

// clockEnv gives every program of a container the wall clock of clockFile, read
// each time, as one computer has one clock; how long something takes stays true.
// It works for programs that ask the C library for the time, such as the cbb that
// a plain cargo build makes.
var clockEnv = []string{"LD_PRELOAD=/usr/local/lib/faketime.so", "FAKETIME_TIMESTAMP_FILE=" + clockFile,
	"FAKETIME_NO_CACHE=1", "FAKETIME_DONT_FAKE_MONOTONIC=1"}

// TimeSuite runs the cases with a clock that is wrong, on the fleet.
func TimeSuite(ctx context.Context, r *Report, cbb, reportDir string, timeout time.Duration) {
	cleanFleet(ctx)
	var f *Fleet
	if r.Do("time/setup", func() error {
		var err error
		f, err = NewFleet(ctx, cbb)
		return err
	}) != nil {
		if f != nil {
			f.Close(ctx)
		}
		return
	}
	defer f.Close(ctx)
	f.journal(ctx, r, reportDir)

	for _, s := range []struct {
		name string
		run  func()
	}{
		{"K6-clock", func() { clocks(ctx, r, f, timeout) }},
		{"Y13-ages", func() { agesOnly(ctx, r, f, timeout) }},
		{"G48-out-of-touch", func() { outOfTouch(ctx, r, f, timeout) }},
	} {
		if ctx.Err() == nil && scenario(s.name) {
			f.scenario("time/" + s.name)
			r.Whole("time/"+s.name, s.run)
		}
	}
	unknownScenarios(r)
}

// setClock moves d's clock, as a person or NTP does while its service runs.
func setClock(ctx context.Context, d *Device, clock string) error {
	_, err := Run(ctx, d, "echo '"+clock+"' >"+clockFile, "")
	return err
}

// startClock ends d's service, which says goodbye, so that nobody looks for it
// at the place of before, and starts it with the clock.
func startClock(ctx context.Context, d *Device, clock string) error {
	before, err := servicePID(ctx, d)
	if err != nil {
		return err
	}
	if err := errors.Join(setClock(ctx, d, clock), signalService(ctx, d, "TERM")); err != nil {
		return err
	}
	return eventually(ctx, 20*time.Second, func() error {
		now, err := servicePID(ctx, d)
		if err == nil && now == before {
			err = fmt.Errorf("%s's service did not start again", d.Name)
		}
		if err != nil {
			return err
		}
		_, err = Run(ctx, d, "cbb status", "")
		return err
	})
}

// bothWays syncs a text from a to b and one back.
func bothWays(ctx context.Context, g *benchGroup, a, b *Device, what string, timeout time.Duration) error {
	if err := syncs(ctx, g, a, b, what+", there", timeout); err != nil {
		return err
	}
	return syncs(ctx, g, b, a, what+", back", timeout)
}

// clocks (K6): two computers find each other while their clocks differ by less
// than 10 minutes. Further apart they do not meet, and both say that a clock is
// wrong, unless one of them was told where the other is; with the clock set right
// they meet again by themselves. A clock that jumps parts nobody who is connected.
func clocks(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "time/K6-clock/"
	const says = "The date or time is wrong on this device or on another one"
	g := fleetGroup(ctx, r, f, "time/K6-clock", 2, clockEnv...)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	told := func(want bool) error {
		return eventually(ctx, time.Minute, func() error {
			for _, d := range g.members {
				out, err := Run(ctx, d, "cbb status", "")
				if err == nil && strings.Contains(out, says) != want {
					err = fmt.Errorf("%s says that a clock is wrong: %v, want %v: %q", d.Name, !want, want, out)
				}
				if err != nil {
					return err
				}
			}
			return nil
		})
	}
	if r.Do(p+"moves", func() error {
		// The cases after prove nothing with a program whose clock stays.
		if err := setClock(ctx, b, "+3h"); err != nil {
			return err
		}
		out, err := Run(ctx, b, "date -u +%s; LD_PRELOAD= date -u +%s; ldd \"$(command -v cbb)\"", "")
		if err != nil {
			return fmt.Errorf("the clock cases need a cbb that takes the time from the C library, as cargo build --release --bin cbb makes one: %w", err)
		}
		var moved, real int64
		if _, err := fmt.Sscan(out, &moved, &real); err != nil || moved-real < 3*3600-5 || moved-real > 3*3600+5 {
			return fmt.Errorf("the clock of %s did not move by 3 hours: %q", b.Name, out)
		}
		return nil
	}) != nil {
		return
	}
	r.Case(p+"jumps", func() error { return bothWays(ctx, g, a, b, "while the clock jumped by 3 hours", timeout) })
	for _, off := range []string{"+8m", "-8m"} {
		r.Case(p+"off-by"+off, func() error {
			if err := startClock(ctx, b, off); err != nil {
				return err
			}
			return bothWays(ctx, g, a, b, "with a clock "+off+" off", 2*timeout)
		})
	}
	for _, off := range []string{"+3h", "-3h"} {
		r.Case(p+"apart-by"+off, func() error {
			if err := startClock(ctx, b, off); err != nil {
				return err
			}
			if err := told(true); err != nil {
				return err
			}
			if err := refusedSync(ctx, g, a, b, "with a clock "+off+" off", 5*time.Second); err != nil {
				return err
			}
			// Set right while the service runs, as NTP does it.
			if err := setClock(ctx, b, "+0"); err != nil {
				return err
			}
			if err := bothWays(ctx, g, a, b, "after a clock was set right", time.Minute); err != nil {
				return err
			}
			return told(false)
		})
	}
	r.Case(p+"in-1970", func() error {
		// A board without a clock of its own, before NTP answers.
		if err := startClock(ctx, b, "@1970-01-01 00:01:00"); err != nil {
			return err
		}
		if err := refusedSync(ctx, g, a, b, "with a clock in 1970", 5*time.Second); err != nil {
			return err
		}
		if err := setClock(ctx, b, "+0"); err != nil {
			return err
		}
		return bothWays(ctx, g, a, b, "after a clock in 1970 was set right", time.Minute)
	})
	r.Case(p+"told-where", func() error {
		// A place that a person named needs no mark, and the proof no time.
		ip, err := fleetIP(ctx, a)
		if err != nil {
			return err
		}
		c, err := f.container(ctx, f.net, nil, clockEnv, smallLoop)
		if err != nil {
			return err
		}
		if err := smallStarted(ctx, c); err != nil {
			return err
		}
		if _, err := pairOne(ctx, a, c); err != nil {
			return err
		}
		if err := smallRestart(ctx, c, "-no-mdns -peer "+ip+":8764"); err != nil {
			return err
		}
		if err := startClock(ctx, c, "+3h"); err != nil {
			return err
		}
		return bothWays(ctx, g, a, c, "to a place that was named", 2*timeout)
	})
}

// agesOnly (Y13, Y14, T8): copies and commands go by ages, never by a clock of
// one device against another's. So a copy made later wins also over one from a
// clock that is ahead, and after a kill also when the clock went back; and a
// command is carried out whichever of the two clocks is ahead.
func agesOnly(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	g := fleetGroup(ctx, r, f, "time/Y13-ages", 3, clockEnv...)
	if g == nil || len(g.members) < 3 {
		return
	}
	a, b, c := g.members[0], g.members[1], g.members[2]
	// everywhere copies a text on from and waits for it on the others.
	n := 0
	everywhere := func(from *Device, what string) error {
		n++
		text := fmt.Sprintf("cbb-bench %s %d %s", g.run, n, what)
		if err := Copy(ctx, from, text); err != nil {
			return err
		}
		for _, d := range g.members {
			if d != from {
				if err := arrives(ctx, d, text, timeout); err != nil {
					return err
				}
			}
		}
		return nil
	}
	for _, off := range []string{"+9m", "-9m"} {
		r.Case("time/Y13-ages/off-by"+off, func() error {
			if err := startClock(ctx, c, off); err != nil {
				return err
			}
			if err := everywhere(c, "from a clock "+off+" off"); err != nil {
				return err
			}
			return everywhere(b, "later, from the right clock")
		})
		r.Case("time/T8-command"+off, func() error {
			// Both ways: the clock ahead is once the sender's and once the other's.
			for _, w := range [][2]*Device{{a, c}, {c, a}} {
				if err := succeeds(ctx, w[0], "cbb mute -on "+w[1].Name, "", ""); err != nil {
					return err
				}
				if err := succeeds(ctx, w[0], "cbb unmute -on "+w[1].Name, "", ""); err != nil {
					return err
				}
			}
			return nil
		})
	}
	r.Case("time/Y14-killed", func() error {
		if err := startClock(ctx, c, "+0"); err != nil {
			return err
		}
		if err := everywhere(c, "before the kill"); err != nil {
			return err
		}
		if err := startClock(ctx, c, "-9m"); err != nil {
			return err
		}
		return errors.Join(everywhere(c, "after the kill, with the clock back"), everywhere(a, "last"))
	})
}

// outOfTouch (G48): a device sleeps through a removal and then through a move of
// the group, and comes back by itself. One that sleeps through moves to two main
// devices shares no secret of the local network with the second (docs/bus.md, "The
// local secret"): after three days it tells the person what to do, and that brings
// it back.
func outOfTouch(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "time/G48-out-of-touch/"
	const unmet = "Days since this device last met the main device of its group: "
	g := fleetGroup(ctx, r, f, "time/G48-out-of-touch", 5, clockEnv...)
	if g == nil || len(g.members) < 5 {
		return
	}
	root, taker, m, gone, late := g.members[0], g.members[1], g.members[2], g.members[3], g.members[4]
	if r.Do(p+"removal-then-move", func() error {
		if err := f.stop(ctx, late); err != nil {
			return err
		}
		if err := succeeds(ctx, root, "cbb remove "+gone.Name, "", "Removed "); err != nil {
			return err
		}
		if err := errors.Join(overFor(ctx, gone, wasRemoved, timeout), listsAs(ctx, []*Device{taker, m}, gone.Name, "", true, timeout), f.stop(ctx, root)); err != nil {
			return err
		}
		if err := recoverAs(ctx, g, taker, root.Name); err != nil {
			return err
		}
		return g.moved(ctx, []*Device{taker, m}, timeout)
	}) != nil {
		return
	}
	if r.Do(p+"comes-back", func() error {
		if err := f.start(ctx, late); err != nil {
			return err
		}
		if err := errors.Join(listsAs(ctx, []*Device{late}, taker.Name, "root", false, time.Minute), listsAs(ctx, []*Device{late}, gone.Name, "", true, timeout),
			bothWays(ctx, g, late, m, "after a removal and a move", timeout)); err != nil {
			return err
		}
		out, err := Run(ctx, late, "cbb status", "")
		if err == nil && strings.Contains(out, unmet) {
			err = fmt.Errorf("%s says that it has not met the main device: %q", late.Name, out)
		}
		return err
	}) != nil {
		return
	}
	if r.Do(p+"two-moves", func() error {
		// Nobody lost the first new main device, so nobody gives its key again.
		if err := f.stop(ctx, late); err != nil {
			return err
		}
		if err := recoverAs(ctx, g, m); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{taker}, m.Name, "root", false, timeout); err != nil {
			return err
		}
		if err := recoverAs(ctx, g, taker); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{m}, taker.Name, "root", false, timeout); err != nil {
			return err
		}
		if err := f.start(ctx, late); err != nil {
			return err
		}
		if err := eventually(ctx, timeout, func() error { return succeeds(ctx, late, "cbb status", "", "(Linux, member), group") }); err != nil {
			return err
		}
		return refusedSync(ctx, g, taker, late, "after two moves", 2*quiet)
	}) != nil {
		return
	}
	r.Case(p+"says-so-after-three-days", func() error {
		for _, d := range []*Device{taker, m, late} {
			if err := setClock(ctx, d, "+4d"); err != nil {
				return err
			}
		}
		return eventually(ctx, time.Minute, func() error {
			for _, want := range []string{unmet + "4.", "leave the group on it and add it again"} {
				if err := succeeds(ctx, late, "cbb status", "", want); err != nil {
					return err
				}
			}
			return nil
		})
	})
	r.Case(p+"added-again", func() error {
		if err := succeeds(ctx, late, "cbb leave -yes", "", "Left the group"); err != nil {
			return err
		}
		if _, err := pairOne(ctx, taker, late); err != nil {
			return err
		}
		return bothWays(ctx, g, late, m, "after it was added again", timeout)
	})
}
