// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"os"
	"strings"
	"sync"
	"time"
)

// offline (G25): only the main device tells of a removal. A removed device that
// was off reaches nobody without it, neither one that knows nor one that was off
// as well, and erases the group once it meets the main device.
func offline(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G25-offline/"
	g := fleetGroup(ctx, r, f, "fleet/G25-offline", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	root, m, gone, late := g.members[0], g.members[1], g.members[2], g.members[3]
	if r.Do(p+"off", func() error { return errors.Join(f.stop(ctx, late), f.stop(ctx, gone)) }) != nil {
		return
	}
	if r.Do(p+"remove", func() error {
		if _, err := Run(ctx, root, "cbb remove "+gone.Name, ""); err != nil {
			return err
		}
		return listsAs(ctx, []*Device{root, m}, gone.Name, "", true, timeout)
	}) != nil {
		return
	}
	r.Case(p+"removed-reaches-nobody", func() error {
		// Without the main device nobody tells it, and it goes on as a member.
		if err := errors.Join(f.stop(ctx, root), f.start(ctx, gone), f.start(ctx, late)); err != nil {
			return err
		}
		if err := eventually(ctx, timeout, func() error { return succeeds(ctx, gone, "cbb status", "", "(Linux, member), group") }); err != nil {
			return err
		}
		from, to := "cbb-bench "+g.run+" from a removed device", "cbb-bench "+g.run+" past a removed device"
		if err := Copy(ctx, gone, from); err != nil {
			return err
		}
		if err := errors.Join(staysAway(ctx, m, from), hasNot(ctx, late, from)); err != nil {
			return err
		}
		for _, d := range []*Device{m, late} {
			if err := Copy(ctx, d, to+" by "+d.Name); err != nil {
				return err
			}
			if err := staysAway(ctx, gone, to+" by "+d.Name); err != nil {
				return err
			}
		}
		return nil
	})
	r.Case(p+"main-device-tells", func() error {
		if err := errors.Join(f.stop(ctx, gone), f.start(ctx, root)); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{late}, gone.Name, "", true, time.Minute); err != nil {
			return err
		}
		return errors.Join(syncs(ctx, g, late, m, "from the device that was off", timeout), syncs(ctx, g, m, late, "to the device that was off", timeout))
	})
	r.Case(p+"removed-hears-of-it", func() error {
		if err := f.start(ctx, gone); err != nil {
			return err
		}
		return overFor(ctx, gone, wasRemoved, time.Minute)
	})
}

// together runs the commands at once, one on each device, and returns what
// failed.
func together(ctx context.Context, cmds map[*Device]string) error {
	var wg sync.WaitGroup
	errs := make(chan error, len(cmds))
	for d, cmd := range cmds {
		wg.Add(1)
		go func() {
			defer wg.Done()
			_, err := Run(ctx, d, cmd, "")
			errs <- err
		}()
	}
	wg.Wait()
	close(errs)
	var all error
	for err := range errs {
		all = errors.Join(all, err)
	}
	return all
}

// atOnce (G33): two people act at the same moment. Two devices that tell a third
// one the opposite leave one state, the same in every list; two changes on the
// main device both happen; a device that joins while another one is removed is
// in, and the other out.
func atOnce(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G33-at-once/"
	g := fleetGroup(ctx, r, f, "fleet/G33-at-once", 6)
	if g == nil || len(g.members) < 6 {
		return
	}
	root, a, b, x, y, z := g.members[0], g.members[1], g.members[2], g.members[3], g.members[4], g.members[5]
	r.Case(p+"opposite-commands", func() error {
		for range 5 {
			if err := together(ctx, map[*Device]string{a: "cbb mute -on " + x.Name, b: "cbb unmute -on " + x.Name}); err != nil {
				return err
			}
			out, err := Run(ctx, x, "cbb status", "")
			if err != nil {
				return err
			}
			if err := mutedRow(ctx, []*Device{root, a, b, y, z}, x.Name, strings.Contains(out, "This device is muted"), timeout); err != nil {
				return err
			}
		}
		return succeeds(ctx, a, "cbb unmute -on "+x.Name, "", "is no longer muted")
	})
	r.Case(p+"two-changes", func() error {
		// Both on the main device, which signs one after the other.
		if err := makeAdmin(ctx, root, y, g.members, timeout); err != nil {
			return err
		}
		if _, err := Run(ctx, root, "cbb admin "+a.Name+" & p=$!; cbb admin -revoke "+y.Name+"; e=$?; wait $p && exit $e", ""); err != nil {
			return err
		}
		if err := listsAs(ctx, g.members, a.Name, "admin", false, timeout); err != nil {
			return err
		}
		return eventually(ctx, timeout, func() error {
			for _, d := range g.members {
				row, err := statusRow(ctx, d, y.Name)
				if err != nil {
					return err
				}
				if strings.Contains(row, " admin ") {
					return fmt.Errorf("%s still lists %s as an admin", d.Name, y.Name)
				}
			}
			return nil
		})
	})
	r.Case(p+"joins-while-removing", func() error {
		d, err := f.Add(ctx)
		if err != nil {
			return err
		}
		pr, err := startPairing(ctx, root, d, byDigits)
		if err != nil {
			return err
		}
		defer pr.stop()
		// The removal is told to the others while the new one gets the group.
		if err := pr.main.say("y"); err != nil {
			return err
		}
		if err := succeeds(ctx, root, "cbb remove "+z.Name, "", "Removed "); err != nil {
			return err
		}
		if _, err := pr.main.see(inGroupRE, joinTime, pr.new); err != nil {
			return err
		}
		if err := errors.Join(pr.main.end(joinTime), pr.new.end(joinTime)); err != nil {
			return err
		}
		live := []*Device{root, a, b, x, y, d}
		if err := listsAs(ctx, live, d.Name, "", false, timeout); err != nil {
			return err
		}
		if err := listsAs(ctx, live, z.Name, "", true, timeout); err != nil {
			return err
		}
		if err := overFor(ctx, z, wasRemoved, timeout); err != nil {
			return err
		}
		return syncs(ctx, g, d, b, "from the device that joined meanwhile", timeout)
	})
}

// stolenState (S24): the state of a computer, an admin's with its keys in a file,
// copied to another machine acts as that computer: it copies and commands. It
// changes nothing in the group, and once the person removed the computer it does
// nothing more.
func stolenState(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/S24-stolen-state/"
	g := fleetGroup(ctx, r, f, "fleet/S24-stolen-state", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	root, admin, m1, m2 := g.members[0], g.members[1], g.members[2], g.members[3]
	if r.Do(p+"admin", func() error { return makeAdmin(ctx, root, admin, g.members, timeout) }) != nil {
		return
	}
	dir, err := os.MkdirTemp("", "cbbfleet-stolen")
	if err != nil {
		r.Case(p+"folder", func() error { return err })
		return
	}
	defer func() { _ = os.RemoveAll(dir) }()
	var thief *Device
	// put starts the thief's machine with the stolen state.
	put := func() error {
		if err := f.stop(ctx, thief); err != nil {
			return err
		}
		if _, err := docker(ctx, "cp", dir+"/.", thief.Container+":/var/lib/cbb/"); err != nil {
			return err
		}
		return f.start(ctx, thief)
	}
	if r.Do(p+"copied", func() error {
		var err error
		if thief, err = f.Add(ctx); err != nil {
			return err
		}
		// The admin's state, as a thief would copy it from the disk, on
		// a machine of its own; the owner's computer goes off.
		if _, err := docker(ctx, "cp", admin.Container+":/var/lib/cbb/.", dir); err != nil {
			return err
		}
		if err := f.stop(ctx, admin); err != nil {
			return err
		}
		return put()
	}) != nil {
		return
	}
	r.Case(p+"acts", func() error {
		return eventually(ctx, 2*timeout, func() error {
			if _, err := Run(ctx, thief, "cbb sync -on "+m1.Name+" off", ""); err != nil {
				return err
			}
			return succeeds(ctx, m1, "cbb sync", "", "Sync is off")
		})
	})
	for name, cmd := range map[string]string{
		"removes-nobody":  "cbb remove " + m2.Name,
		"makes-no-admin":  "cbb admin " + m2.Name,
		"sets-no-times":   "cbb ttl 10m",
		"closes-no-group": "cbb leave -close -yes",
	} {
		fails(ctx, r, p+name, thief, errorCase{cmd: cmd, want: []string{mainOnly}})
	}
	if r.Do(p+"removed", func() error {
		if err := succeeds(ctx, root, "cbb remove "+admin.Name, "", "Removed "); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{root, m1, m2}, admin.Name, "", true, timeout); err != nil {
			return err
		}
		return overFor(ctx, thief, wasRemoved, timeout)
	}) != nil {
		return
	}
	r.Case(p+"counts-for-nothing", func() error {
		// The same state again, put back by the thief: it is a removed device.
		if err := put(); err != nil {
			return err
		}
		text := "cbb-bench " + g.run + " after the theft"
		if _, err := Run(ctx, thief, "cbb sync -on "+m1.Name+" on", ""); err == nil {
			return errors.New("the stolen state still commands a device")
		}
		if err := Copy(ctx, root, text); err != nil {
			return err
		}
		if err := arrives(ctx, m2, text, timeout); err != nil {
			return err
		}
		if err := hasNot(ctx, thief, text); err != nil {
			return err
		}
		return succeeds(ctx, m1, "cbb sync", "", "Sync is off")
	})
	// The owner's own computer, back on, hears that it was removed, as the thief's
	// did, and erases the group.
	r.Case(p+"own-computer", func() error {
		if err := f.start(ctx, admin); err != nil {
			return err
		}
		if err := overFor(ctx, admin, wasRemoved, time.Minute); err != nil {
			return err
		}
		text := "cbb-bench " + g.run + " past the computer that was removed"
		if err := Copy(ctx, root, text); err != nil {
			return err
		}
		return errors.Join(arrives(ctx, m2, text, timeout), hasNot(ctx, admin, text))
	})
	r.Case(p+"key-copied", func() error {
		// The copied state turned it off.
		if err := succeeds(ctx, m1, "cbb sync on", "", "Sync is on"); err != nil {
			return err
		}
		return keyCopied(ctx, f, g, m2, m1, timeout)
	})
}

// keyCopied (S24): a computer and a copy of its state are on at one time, and
// nobody removed it. The other devices see that two use one key, say so and
// deal with neither; the person leaves the group on the computer and removes it.
func keyCopied(ctx context.Context, f *Fleet, g *benchGroup, d, other *Device, timeout time.Duration) error {
	dir, err := os.MkdirTemp("", "cbbfleet-copied")
	if err != nil {
		return err
	}
	defer func() { _ = os.RemoveAll(dir) }()
	thief, err := f.Add(ctx)
	if err != nil {
		return err
	}
	if err := errors.Join(f.stop(ctx, d), f.stop(ctx, thief)); err != nil {
		return err
	}
	for _, from := range [][2]string{{d.Container + ":/var/lib/cbb/.", dir}, {dir + "/.", thief.Container + ":/var/lib/cbb/"}} {
		if _, err := docker(ctx, "cp", from[0], from[1]); err != nil {
			return err
		}
	}
	if err := f.start(ctx, d); err != nil {
		return err
	}
	if err := syncs(ctx, g, d, other, "before its key was copied", 2*timeout); err != nil {
		return err
	}
	// The computer sleeps when the copy comes: if the two met first, the copy
	// would stop before anybody else heard of it.
	if _, err := docker(ctx, "pause", d.Container); err != nil {
		return err
	}
	told := "The key of " + d.Name + " was copied"
	err = f.start(ctx, thief)
	for _, m := range []*Device{g.main, other} {
		if err == nil {
			err = succeedsSoon(ctx, m, "cbb status", told, time.Minute)
		}
	}
	if _, again := docker(context.WithoutCancel(ctx), "unpause", d.Container); again != nil || err != nil {
		return errors.Join(err, again)
	}
	text := "cbb-bench " + g.run + " past the computer whose key is copied"
	if err := Copy(ctx, g.main, text); err != nil {
		return err
	}
	if err := errors.Join(arrives(ctx, other, text, timeout), staysAway(ctx, d, text), hasNot(ctx, thief, text)); err != nil {
		return err
	}
	for _, m := range []*Device{d, thief} {
		if err := succeedsSoon(ctx, m, "cbb status", "Why it does not sync: ", time.Minute); err != nil {
			return err
		}
	}
	if err := succeeds(ctx, d, "cbb leave -yes", "", "Left the group"); err != nil {
		return err
	}
	if err := errors.Join(inNoGroup(ctx, d), keepsNothing(ctx, d)); err != nil {
		return err
	}
	if err := succeeds(ctx, g.main, "cbb remove "+d.Name, "", "Removed "); err != nil {
		return err
	}
	return eventually(ctx, timeout, func() error {
		out, err := Run(ctx, g.main, "cbb status", "")
		if err == nil && strings.Contains(out, told) {
			err = fmt.Errorf("%s still says that the key of a removed device was copied: %q", g.main.Name, out)
		}
		return err
	})
}

// modeKept (M4): sync off survives a restart of the service and of the
// machine, and every devices list shows it.
func modeKept(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/M4-mode-kept/"
	g := fleetGroup(ctx, r, f, "fleet/M4-mode-kept", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	d := g.members[2]
	if r.Do(p+"set", func() error { return setMode(ctx, d, "own") }) != nil {
		return
	}
	r.Case(p+"service-restart", func() error {
		if _, err := Run(ctx, d, fleetKill, ""); err != nil {
			return err
		}
		return eventually(ctx, 20*time.Second, func() error { return succeeds(ctx, d, "cbb sync", "", "Sync is off") })
	})
	r.Case(p+"reboot", func() error {
		if err := f.stop(ctx, d); err != nil {
			return err
		}
		if err := f.start(ctx, d); err != nil {
			return err
		}
		return succeeds(ctx, d, "cbb sync", "", "Sync is off")
	})
	r.Case(p+"lists", func() error { return listsAs(ctx, g.members, d.Name, " off ", false, timeout) })
}
