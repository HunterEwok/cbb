// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"
)

// brokenJoining (G16): the service of one end killed at moments through a
// joining, from the question of the main device to after both are done, and
// the network cut between the two. Afterwards the new device is in the group
// whole, listed and syncing, or in none, with nothing of one on its disk: never
// half. A main device that signed the change and could not hand it over lists
// the new one (docs/bus-joining.md, "When something fails"); the person removes
// that one, and the device joins again.
func brokenJoining(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G16-broken-joining/"
	g := fleetGroup(ctx, r, f, "fleet/G16-broken-joining", 1)
	if g == nil {
		return
	}
	main := g.main
	var joiner *Device
	// How long a joining takes from the yes on, so that the kills spread over it.
	var took time.Duration
	if r.Do(p+"timed", func() error {
		var err error
		if joiner, err = f.Add(ctx); err != nil {
			return err
		}
		pr, err := startPairing(ctx, main, joiner, byDigits)
		if err != nil {
			return err
		}
		defer pr.stop()
		start := time.Now()
		if err := pr.admit(); err != nil {
			return err
		}
		took = time.Since(start)
		_, err = comesOut(ctx, g, joiner, timeout)
		return err
	}) != nil {
		return
	}
	r.Note(p+"timed", fmt.Sprintf("%d ms from the yes to the end", took.Milliseconds()))

	var in, out int
	// breaks has the end that who names die: at the question for at < 0, else
	// at that many tenths of a joining after the yes.
	breaks := func(who *Device, at int) error {
		pr, err := startPairing(ctx, main, joiner, byDigits)
		if err != nil {
			return err
		}
		defer pr.stop()
		if at >= 0 {
			if err := pr.main.say("y"); err != nil {
				return err
			}
			time.Sleep(took * time.Duration(at) / 10)
		}
		if err := signalService(ctx, who, "KILL"); err != nil {
			return err
		}
		if at < 0 && who == joiner {
			// The person says yes to a device that is gone.
			if err := pr.main.say("y"); err != nil {
				return err
			}
		}
		// A new device that lives on may get in still.
		_ = pr.new.wait(timeout)
		pr.stop()
		joined, err := comesOut(ctx, g, joiner, timeout)
		if joined {
			in++
		} else {
			out++
		}
		return err
	}
	for _, c := range []struct {
		name string
		who  *Device
		at   []int
	}{
		{"new-device", joiner, []int{-1, 0, 1, 2, 3, 4, 5, 6, 8, 10, 13}},
		{"main-device", main, []int{-1, 0, 2, 5, 10}},
	} {
		for _, at := range c.at {
			moment := "at-the-question"
			if at >= 0 {
				moment = fmt.Sprintf("at-%d0pc", at)
			}
			r.Case(p+c.name+"-killed-"+moment, func() error { return breaks(c.who, at) })
		}
	}
	r.Case(p+"both-outcomes", func() error {
		// The moments span the joining: some come before the new device has the
		// group on its disk, some after.
		if in == 0 || out == 0 {
			return fmt.Errorf("%d attempts ended with the device in the group and %d without: the moments miss a side", in, out)
		}
		return nil
	})
	r.Case(p+"network-cut", func() error {
		// Cut after the question, back after the yes, with the connection of
		// before gone: the two look for each other again.
		pr, err := startPairing(ctx, main, joiner, byDigits)
		if err != nil {
			return err
		}
		defer pr.stop()
		if _, err := pr.new.see(confirmRE, joinTime, pr.main); err != nil {
			return err
		}
		if err := cut(ctx, main, joiner); err != nil {
			return err
		}
		defer func() { _ = heal(ctx, main, joiner) }()
		if err := errors.Join(hangUp(ctx, main, joiner), hangUp(ctx, joiner, main)); err != nil {
			return err
		}
		if err := pr.main.say("y"); err != nil {
			return err
		}
		// The change is signed once the main device lists the new one.
		if err := eventually(ctx, timeout, func() error {
			ids, err := others(ctx, main)
			if err == nil && len(ids) == 0 {
				err = fmt.Errorf("%s does not list the new device", main.Name)
			}
			return err
		}); err != nil {
			return err
		}
		if pr.new.ended() {
			return pr.new.failed(fmt.Errorf("it ended with the network cut"))
		}
		if err := heal(ctx, main, joiner); err != nil {
			return err
		}
		if err := pr.new.end(time.Minute); err != nil {
			return err
		}
		if err := pr.main.end(time.Minute); err != nil {
			return err
		}
		joined, err := comesOut(ctx, g, joiner, timeout)
		if err == nil && !joined {
			err = fmt.Errorf("%s is in no group after both said that it is in", joiner.Name)
		}
		return err
	})
}

// comesOut checks how a joining ended: d is whole in g, or whole outside.
// Then it takes d out of the group again, as before the joining, and tells
// whether it was in.
func comesOut(ctx context.Context, g *benchGroup, d *Device, timeout time.Duration) (joined bool, err error) {
	var tag, want string
	for of, to := range map[*Device]*string{d: &tag, g.main: &want} {
		if err := eventually(ctx, 20*time.Second, func() error {
			var err error
			*to, err = groupOf(ctx, of)
			return err
		}); err != nil {
			return false, err
		}
	}
	listed, err := others(ctx, g.main)
	if err != nil {
		return tag != "", err
	}
	if err := wholeOr(ctx, g, d, tag, want, listed, timeout); err != nil {
		return tag != "", err
	}
	for _, id := range listed {
		if _, err := Run(ctx, g.main, "cbb remove "+id, ""); err != nil {
			return tag != "", err
		}
	}
	// One that was in the group learns it from the main device.
	return tag != "", inNoGroup(ctx, d)
}

func wholeOr(ctx context.Context, g *benchGroup, d *Device, tag, want string, listed []string, timeout time.Duration) error {
	if tag == "" {
		return eventually(ctx, time.Minute, func() error { return keepsNothing(ctx, d) })
	}
	if tag != want {
		return fmt.Errorf("%s is in group %s, not %s", d.Name, tag, want)
	}
	id, err := deviceOf(ctx, d)
	if err != nil {
		return err
	}
	if !slices.Contains(listed, id) {
		return fmt.Errorf("%s says that it is in the group, and %s does not list it", d.Name, g.main.Name)
	}
	if err := setMode(ctx, d, "shared"); err != nil {
		return err
	}
	if err := syncs(ctx, g, g.main, d, "to the device that joined", timeout); err != nil {
		return err
	}
	return syncs(ctx, g, d, g.main, "from the device that joined", timeout)
}

// keepsNothing checks that d, in no group, has nothing of one on its disk. Its
// key.json may stay, without a key: it says why the group before ended.
func keepsNothing(ctx context.Context, d *Device) error {
	out, err := Run(ctx, d, `cd /var/lib/cbb/bus 2>/dev/null && ls && { [ ! -e key.json ] || cat key.json; } || true`, "")
	if err != nil {
		return err
	}
	for _, f := range strings.Fields(out) {
		if f != "lock" && f != "key.json" && !strings.Contains(f, `"key":{"erased":`) {
			return fmt.Errorf("%s is in no group and keeps records of one: %q", d.Name, f)
		}
	}
	return nil
}

// hangUp ends d's connections with peer on d, as a network that went does
// after a while.
func hangUp(ctx context.Context, d, peer *Device) error {
	ip, err := fleetIP(ctx, peer)
	if err != nil {
		return err
	}
	// What it ends it lists too, and two devices may have had two connections.
	out, err := Run(ctx, d, "ss -tHK dst "+ip+" >/dev/null; ss -tnH state established dst "+ip, "")
	if err == nil && strings.TrimSpace(out) != "" {
		err = fmt.Errorf("%s keeps connections with %s: %s", d.Name, peer.Name, out)
	}
	return err
}
