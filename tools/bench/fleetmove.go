// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"regexp"
	"strings"
	"time"
)

// What cbb recovery shows and asks; keep these in step with member/src/cli.rs
// and member/src/service/group.rs.
var (
	copyRE    = regexp.MustCompile(`The copy of the group: (.+)\r?\n`)
	staysRE   = regexp.MustCompile(`(?m)^Stays in the group: (.*)\r?\n`)
	leavesRE  = regexp.MustCompile(`(?m)^Leaves the group: (.*)\r?\n`)
	beforeRE  = regexp.MustCompile(`Did this recovery key already move the group, to a device that is lost now\?.*\[y/N\] `)
	takeRE    = regexp.MustCompile(`Make this computer the group's main device, with these devices\? \[y/N\] `)
	goWithRE  = regexp.MustCompile(`Move the group here without a kept recovery key\? \[y/N\] `)
	mainNowRE = regexp.MustCompile(`This computer is the group's main device now\. Keep the new recovery key\.`)
	devicesRE = regexp.MustCompile(`(?m)^Devices in the group: (.*)\r?\n`)
)

const (
	otherKey  = "this recovery key does not open this group"
	mainOnce  = "this is the group's main device already"
	mainMark  = " (the main device)"
	oldKeyRan = "was used"
	// Which it says of the used recovery key: whether another device has the
	// group's new copy by then.
	destroyIt  = "The recovery key you used acts for the group until you destroy it."
	keepItToo  = "Keep the recovery key you used as well"
	noCopyYet  = "has the new copy of the group yet"
	lookAtThem = "Look at them once more"
)

// startMove runs cbb recovery on d as a person does, up to its question whether
// to take the group over, and returns who the list says stays and leaves.
func startMove(ctx context.Context, d *Device, sheet string, leave ...string) (t *talk, stays, leaves string, err error) {
	cmd := "cbb recovery"
	for _, name := range leave {
		cmd += " -leave " + shellQuote(name)
	}
	if t, err = startTalk(ctx, d, cmd); err != nil {
		return nil, "", "", err
	}
	defer func(t *talk) {
		if err != nil {
			t.stop()
		}
	}(t)
	if _, err = t.see(inFileRE, joinTime); err != nil {
		return nil, "", "", err
	}
	if err = errors.Join(t.say("y"), t.say(sheet)); err != nil {
		return nil, "", "", err
	}
	if _, err = t.see(beforeRE, joinTime); err != nil {
		return nil, "", "", err
	}
	if err = t.say("n"); err != nil {
		return nil, "", "", err
	}
	if _, err = t.see(takeRE, joinTime); err != nil {
		return nil, "", "", err
	}
	// With -leave the list is shown anew, so the last one counts.
	last := func(re *regexp.Regexp) string {
		if all := re.FindAllStringSubmatch(t.shown(), -1); len(all) > 0 {
			return strings.TrimSpace(all[len(all)-1][1])
		}
		return ""
	}
	if last(copyRE) == "" {
		return nil, "", "", t.failed(errors.New("it does not say from when the copy of the group is"))
	}
	return t, last(staysRE), last(leavesRE), nil
}

// afterMove checks what cbb recovery says at its end: what to do with the used
// recovery key, and which devices the group has now, to look at once more.
func afterMove(shown, usedKey string, stay ...*Device) error {
	for _, want := range []string{usedKey, lookAtThem} {
		if !strings.Contains(shown, want) {
			return fmt.Errorf("after the move it does not say %q", want)
		}
	}
	m := devicesRE.FindStringSubmatch(shown)
	if m == nil {
		return errors.New("after the move it does not list the devices")
	}
	names := make([]string, len(stay))
	for i, d := range stay {
		names[i] = d.Name
	}
	return lists(strings.TrimSpace(m[1]), names...)
}

// moved takes the number that the group shows after a move from its new main
// device, the first of live, and waits until the others show the same.
func (g *benchGroup) moved(ctx context.Context, live []*Device, timeout time.Duration) error {
	tag, err := groupOf(ctx, live[0])
	if err != nil {
		return err
	}
	g.tag = tag
	for _, d := range live[1:] {
		if err := eventually(ctx, timeout, func() error { return isInGroup(ctx, d, tag) }); err != nil {
			return err
		}
	}
	return nil
}

// lists checks that a line of names from startMove has these and no others.
func lists(line string, want ...string) error {
	got := map[string]bool{}
	for _, n := range strings.Split(line, ", ") {
		if n != "" {
			got[n] = true
		}
	}
	for _, n := range want {
		if !got[n] {
			return fmt.Errorf("the list %q does not name %s", line, n)
		}
		delete(got, n)
	}
	if len(got) > 0 {
		return fmt.Errorf("the list %q names others than %q", line, want)
	}
	return nil
}

// recovery (G26): the main device is lost, and a member takes the group over with
// its recovery key, leaving the lost one out. Until the person kept the new
// recovery key nothing changes, whatever breaks off. Then every device follows,
// one that was off too; the used key opens nothing, and the old main device,
// back, hears that it was removed.
func recovery(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G26-recovery/"
	g := fleetGroup(ctx, r, f, "fleet/G26-recovery", 5)
	if g == nil || len(g.members) < 5 {
		return
	}
	root, admin, taker, m, late := g.members[0], g.members[1], g.members[2], g.members[3], g.members[4]
	fails(ctx, r, p+"main-device-refused", root, errorCase{cmd: "cbb recovery -yes -keys-in-file", stdin: g.sheet + "\n", want: []string{mainOnce}})
	if r.Do(p+"lost", func() error {
		if err := makeAdmin(ctx, root, admin, g.members, timeout); err != nil {
			return err
		}
		return errors.Join(f.stop(ctx, root), f.stop(ctx, late))
	}) != nil {
		return
	}
	// asIs checks that taker is a member as before, of the group with the lost main
	// device.
	asIs := func() error {
		if err := eventually(ctx, 20*time.Second, func() error { return isInGroup(ctx, taker, g.tag) }); err != nil {
			return err
		}
		return errors.Join(listsAs(ctx, []*Device{taker, m}, root.Name, "root", false, timeout),
			syncs(ctx, g, taker, m, "from a device that did not take the group over", timeout))
	}
	// stillMember checks the same of a taker that started again. The bus begins no
	// session without a main device, so the taker exchanges nothing until there is
	// one; for the others, whose sessions go on, the main device is still the lost one.
	stillMember := func() error {
		if err := eventually(ctx, 20*time.Second, func() error { return succeeds(ctx, taker, "cbb status", "", "(Linux, member), group") }); err != nil {
			return err
		}
		return errors.Join(listsAs(ctx, []*Device{admin, m}, root.Name, "root", false, timeout),
			syncs(ctx, g, admin, m, "in sessions that go on without the main device", timeout))
	}
	r.Case(p+"no-consent", func() error {
		if err := errorShown(ctx, taker, errorCase{cmd: "cbb recovery -yes", stdin: g.sheet + "\n", want: []string{agrees}}); err != nil {
			return err
		}
		out, err := Run(ctx, taker, "cbb recovery -yes >/dev/null 2>&1; echo $?", g.sheet+"\n")
		if err == nil && strings.TrimSpace(out) != needsFile {
			err = fmt.Errorf("cbb recovery -yes without consent to keys in a file ended with %s, not %s", strings.TrimSpace(out), needsFile)
		}
		return errors.Join(err, asIs())
	})
	const moves = "cbb recovery -yes -keys-in-file"
	fails(ctx, r, p+"no-key-typed", taker, errorCase{cmd: moves, stdin: "\n", want: []string{"no recovery key was typed"}})
	r.Case(p+"mistyped-key", func() error {
		// Two characters of the first line change places: the line's own check
		// tells, before anybody looks for a copy. The first group has the version.
		b := []byte(g.sheet)
		i := 5
		for i+1 < len(b) && (b[i] == b[i+1] || b[i] == ' ' || b[i+1] == ' ') {
			i++
		}
		b[i], b[i+1] = b[i+1], b[i]
		return errorShown(ctx, taker, errorCase{cmd: moves, stdin: string(b) + "\n", want: []string{"a line has a mistake"}})
	})
	r.Case(p+"key-of-another-group", func() error {
		d, err := f.Add(ctx)
		if err != nil {
			return err
		}
		out, err := Run(ctx, d, "cbb new -yes -keys-in-file", "")
		if err != nil {
			return err
		}
		return errorShown(ctx, taker, errorCase{cmd: moves, stdin: sheetOf(out) + "\n", want: []string{otherKey}})
	})
	fails(ctx, r, p+"leaves-nobody-unknown", taker, errorCase{cmd: moves + " -leave nobody", stdin: g.sheet + "\n", want: []string{`no device "nobody" in this copy of the group`}})
	r.Case(p+"list-then-no", func() error {
		t, stays, leaves, err := startMove(ctx, taker, g.sheet, root.Name)
		if err != nil {
			return err
		}
		defer t.stop()
		if err := errors.Join(lists(stays, admin.Name, taker.Name, m.Name, late.Name), lists(leaves, root.Name+mainMark)); err != nil {
			return t.failed(err)
		}
		if err := t.say("n"); err != nil {
			return err
		}
		if err := t.refuses("Nothing changed", joinTime); err != nil {
			return err
		}
		return asIs()
	})
	// Each way that it breaks off once the new recovery key shows.
	for _, c := range []struct {
		name  string
		ends  func(*talk) error
		after func() error
	}{
		{"new-key-not-kept", func(t *talk) error {
			if err := t.say("n"); err != nil {
				return err
			}
			if _, err := t.see(goWithRE, joinTime); err != nil {
				return err
			}
			if err := t.say("n"); err != nil {
				return err
			}
			return t.refuses("Nothing changed", joinTime)
		}, asIs},
		{"command-gone", func(t *talk) error { t.stop(); return nil }, asIs},
		{"service-killed", func(*talk) error { return signalService(ctx, taker, "KILL") }, stillMember},
	} {
		r.Case(p+c.name, func() error {
			t, _, _, err := startMove(ctx, taker, g.sheet, root.Name)
			if err != nil {
				return err
			}
			defer t.stop()
			if err := t.say("y"); err != nil {
				return err
			}
			if _, err := t.see(keptRE, joinTime); err != nil {
				return err
			}
			if now := sheetOf(t.shown()); now == "" || now == g.sheet {
				return t.failed(errors.New("it asks about a new recovery key that it did not show"))
			}
			if err := c.ends(t); err != nil {
				return err
			}
			return c.after()
		})
	}
	used := g.sheet
	if r.Do(p+"moves", func() error {
		t, _, _, err := startMove(ctx, taker, g.sheet, root.Name)
		if err != nil {
			return err
		}
		defer t.stop()
		if err := t.say("y"); err != nil {
			return err
		}
		if _, err := t.see(keptRE, joinTime); err != nil {
			return err
		}
		g.sheet = sheetOf(t.shown())
		if err := t.say("y"); err != nil {
			return err
		}
		if _, err := t.see(mainNowRE, joinTime); err != nil {
			return err
		}
		if err := t.end(joinTime); err != nil {
			return err
		}
		if !strings.Contains(t.shown(), guard) {
			return t.failed(errors.New("it does not warn that the group's keys are in a file"))
		}
		if err := afterMove(t.shown(), destroyIt, taker, admin, m, late); err != nil {
			return t.failed(err)
		}
		live := []*Device{taker, admin, m}
		return errors.Join(g.moved(ctx, live, timeout), listsAs(ctx, live, taker.Name, "root", false, timeout), listsAs(ctx, live, root.Name, "", true, timeout))
	}) != nil {
		return
	}
	r.Case(p+"admins-stay", func() error {
		return listsAs(ctx, []*Device{taker, admin, m}, admin.Name, "admin", false, timeout)
	})
	r.Case(p+"syncs", func() error {
		return errors.Join(syncs(ctx, g, taker, m, "from the new main device", timeout), syncs(ctx, g, admin, taker, "to the new main device", timeout))
	})
	r.Case(p+"used-key-is-dead", func() error {
		return errorShown(ctx, m, errorCase{cmd: moves, stdin: used + "\n", want: []string{otherKey, oldKeyRan}})
	})
	r.Case(p+"sheet-destroyed", func() error {
		// The used key acts for the group as its owner key, so cbb status asks for
		// its end until the person says that the sheet is gone.
		const asks = "A recovery key that moved the group here acts for it until you destroy it"
		if err := succeeds(ctx, taker, "cbb status", "", asks); err != nil {
			return err
		}
		if out, err := Run(ctx, taker, "cbb recovery -destroy", "n\n"); err == nil {
			return fmt.Errorf("a no to the question whether the sheet is destroyed ended well: %q", out)
		}
		if err := succeeds(ctx, taker, "cbb status", "", asks); err != nil {
			return err
		}
		if _, err := Run(ctx, taker, "cbb recovery -destroy", "y\n"); err != nil {
			return err
		}
		out, err := Run(ctx, taker, "cbb status", "")
		if err == nil && strings.Contains(out, asks) {
			err = fmt.Errorf("%s still asks to destroy the sheet: %q", taker.Name, out)
		}
		return err
	})
	r.Case(p+"off-meanwhile", func() error {
		if err := f.start(ctx, late); err != nil {
			return err
		}
		if err := errors.Join(listsAs(ctx, []*Device{late}, taker.Name, "root", false, time.Minute), listsAs(ctx, []*Device{late}, root.Name, "", true, timeout)); err != nil {
			return err
		}
		return errors.Join(syncs(ctx, g, late, m, "from the device that was off", timeout), syncs(ctx, g, m, late, "to the device that was off", timeout))
	})
	r.Case(p+"old-main-device", func() error {
		// Left out while it was off, it hears of that once it meets the new main
		// device.
		if err := f.start(ctx, root); err != nil {
			return err
		}
		if err := overFor(ctx, root, wasRemoved, time.Minute); err != nil {
			return err
		}
		live := []*Device{taker, admin, m, late}
		return errors.Join(listsAs(ctx, live, root.Name, "", true, timeout), syncs(ctx, g, taker, m, "after the old main device came back", timeout))
	})
	r.Case(p+"changes-the-group", func() error {
		// The new main device lets in, makes admins and removes; it still does
		// after a kill.
		if err := signalService(ctx, taker, "KILL"); err != nil {
			return err
		}
		if err := eventually(ctx, 20*time.Second, func() error { return isInGroup(ctx, taker, g.tag) }); err != nil {
			return err
		}
		d, err := f.Add(ctx)
		if err != nil {
			return err
		}
		if _, err := pairOne(ctx, taker, d); err != nil {
			return err
		}
		live := []*Device{taker, admin, m, late, d}
		if err := listsAs(ctx, live, d.Name, "", false, timeout); err != nil {
			return err
		}
		if err := makeAdmin(ctx, taker, m, live, timeout); err != nil {
			return err
		}
		if err := succeeds(ctx, taker, "cbb remove "+d.Name, "", "Removed "); err != nil {
			return err
		}
		return overFor(ctx, d, wasRemoved, timeout)
	})
}

// sleptThrough (G26): a member and the old main device are off while the group moves
// and its new main device then removes another one. Back, the member follows, and
// the old main device, which was left out, hears that it was removed.
func sleptThrough(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G26-slept/"
	g := fleetGroup(ctx, r, f, "fleet/G26-slept", 5)
	if g == nil || len(g.members) < 5 {
		return
	}
	root, taker, m, gone, late := g.members[0], g.members[1], g.members[2], g.members[3], g.members[4]
	if r.Do(p+"moves", func() error {
		if err := errors.Join(f.stop(ctx, root), f.stop(ctx, late)); err != nil {
			return err
		}
		if err := recoverAs(ctx, g, taker, root.Name); err != nil {
			return err
		}
		return errors.Join(g.moved(ctx, []*Device{taker, m, gone}, timeout), listsAs(ctx, []*Device{taker, m, gone}, taker.Name, "root", false, timeout))
	}) != nil {
		return
	}
	if r.Do(p+"removes", func() error {
		if err := succeeds(ctx, taker, "cbb remove "+gone.Name, "", "Removed "); err != nil {
			return err
		}
		return errors.Join(overFor(ctx, gone, wasRemoved, timeout), listsAs(ctx, []*Device{taker, m}, gone.Name, "", true, timeout))
	}) != nil {
		return
	}
	r.Case(p+"member-follows", func() error {
		if err := f.start(ctx, late); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{late}, taker.Name, "root", false, time.Minute); err != nil {
			return err
		}
		return errors.Join(listsAs(ctx, []*Device{late}, gone.Name, "", true, timeout),
			syncs(ctx, g, late, m, "from the device that slept", timeout), syncs(ctx, g, m, late, "to the device that slept", timeout))
	})
	r.Case(p+"old-main-device-hears", func() error {
		if err := f.start(ctx, root); err != nil {
			return err
		}
		return overFor(ctx, root, wasRemoved, time.Minute)
	})
}

// movesAgain (G26): the new main device is lost as well, before the one that now
// takes the group over heard of the first move. With the recovery keys of both
// moves it goes on in the same group: the devices that went along with the first
// move follow, the lost main devices too once they are found.
func movesAgain(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G26-again/"
	g := fleetGroup(ctx, r, f, "fleet/G26-again", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	first, second, m, late := g.members[0], g.members[1], g.members[2], g.members[3]
	keys := []string{g.sheet}
	if r.Do(p+"first-move", func() error {
		if err := errors.Join(f.stop(ctx, late), f.stop(ctx, first)); err != nil {
			return err
		}
		if err := recoverAs(ctx, g, second, first.Name); err != nil {
			return err
		}
		keys = append(keys, g.sheet)
		if err := errors.Join(g.moved(ctx, []*Device{second, m}, timeout), listsAs(ctx, []*Device{m}, second.Name, "root", false, timeout)); err != nil {
			return err
		}
		// The other device has the new copy, so what it says next is certain.
		if err := eventually(ctx, timeout, func() error {
			out, err := Run(ctx, second, "cbb status", "")
			if err == nil && strings.Contains(out, noCopyYet) {
				err = fmt.Errorf("%s says that no other device has the group's new copy", second.Name)
			}
			return err
		}); err != nil {
			return err
		}
		return errors.Join(f.stop(ctx, second), f.start(ctx, late))
	}) != nil {
		return
	}
	r.Case(p+"newer-copy-is-near", func() error {
		return errorShown(ctx, late, errorCase{cmd: "cbb recovery -yes -keys-in-file", stdin: keys[0] + "\n", want: []string{oldKeyRan}})
	})
	if r.Do(p+"second-move", func() error {
		// With the newer copy out of reach the old one has to do.
		if err := f.stop(ctx, m); err != nil {
			return err
		}
		if err := recoverWith(ctx, g, late, keys); err != nil {
			return err
		}
		return listsAs(ctx, []*Device{late}, late.Name, "root", false, timeout)
	}) != nil {
		return
	}
	r.Case(p+"member-follows", func() error {
		if err := f.start(ctx, m); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{m}, late.Name, "root", false, time.Minute); err != nil {
			return err
		}
		return errors.Join(g.moved(ctx, []*Device{late, m}, timeout), syncs(ctx, g, m, late, "to the second new main device", timeout))
	})
	r.Case(p+"lost-main-device-found", func() error {
		if err := f.start(ctx, second); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{second}, late.Name, "root", false, time.Minute); err != nil {
			return err
		}
		if err := errorShown(ctx, second, errorCase{cmd: "cbb remove " + m.Name, want: []string{mainOnly}}); err != nil {
			return err
		}
		for _, d := range []*Device{late, m, second} {
			for _, to := range []*Device{late, m, second} {
				if to == d {
					continue
				}
				if err := syncs(ctx, g, d, to, "after the second move from "+d.Name+" to "+to.Name, timeout); err != nil {
					return err
				}
			}
		}
		return nil
	})
	r.Case(p+"first-main-device-found", func() error {
		// The first move left it out, but the list of the old copy has it again.
		if err := f.start(ctx, first); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{first}, late.Name, "root", false, time.Minute); err != nil {
			return err
		}
		return errors.Join(syncs(ctx, g, first, m, "from the first main device", timeout), syncs(ctx, g, m, first, "to the first main device", timeout))
	})
}

// movesBack (G26): the group moves while its main device is off and stays in the
// list. Back, it is a member that changes nothing, and with the new recovery key
// the group moves to it again; no used key opens the group after that.
func movesBack(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G26-back/"
	g := fleetGroup(ctx, r, f, "fleet/G26-back", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	first, second, m := g.members[0], g.members[1], g.members[2]
	used := []string{g.sheet}
	if r.Do(p+"moves", func() error {
		if err := f.stop(ctx, first); err != nil {
			return err
		}
		t, stays, _, err := startMove(ctx, second, g.sheet)
		if err != nil {
			return err
		}
		t.stop()
		if err := lists(stays, first.Name+mainMark, second.Name, m.Name); err != nil {
			return t.failed(err)
		}
		if err := recoverAs(ctx, g, second); err != nil {
			return err
		}
		return listsAs(ctx, []*Device{second, m}, second.Name, "root", false, timeout)
	}) != nil {
		return
	}
	if r.Do(p+"old-one-is-a-member", func() error {
		if err := f.start(ctx, first); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{first}, second.Name, "root", false, time.Minute); err != nil {
			return err
		}
		if err := errorShown(ctx, first, errorCase{cmd: "cbb remove " + m.Name, want: []string{mainOnly}}); err != nil {
			return err
		}
		return errors.Join(syncs(ctx, g, first, m, "from the main device of before", timeout), syncs(ctx, g, m, first, "to the main device of before", timeout))
	}) != nil {
		return
	}
	if r.Do(p+"moves-back", func() error {
		// Both are on: the one that was the main device hears of it and stays.
		used = append(used, g.sheet)
		if err := recoverAs(ctx, g, first); err != nil {
			return err
		}
		if err := listsAs(ctx, g.members, first.Name, "root", false, timeout); err != nil {
			return err
		}
		if err := errorShown(ctx, second, errorCase{cmd: "cbb ttl 10m", want: []string{mainOnly}}); err != nil {
			return err
		}
		return syncs(ctx, g, second, m, "after the group moved back", timeout)
	}) != nil {
		return
	}
	r.Case(p+"used-keys-are-dead", func() error {
		for _, sheet := range used {
			if err := errorShown(ctx, m, errorCase{cmd: "cbb recovery -yes -keys-in-file", stdin: sheet + "\n", want: []string{otherKey, oldKeyRan}}); err != nil {
				return err
			}
		}
		return listsAs(ctx, g.members, first.Name, "root", false, timeout)
	})
}

// strangerTakesOver (G26): a device that never was in the group takes it over with
// the recovery key, as long as another device of the group is on, which has a
// copy of it. Alone it finds none.
func strangerTakesOver(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G26-stranger/"
	g := fleetGroup(ctx, r, f, "fleet/G26-stranger", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	root, m, late := g.members[0], g.members[1], g.members[2]
	var d *Device
	if r.Do(p+"all-off", func() error {
		var err error
		if d, err = f.Add(ctx); err != nil {
			return err
		}
		return errors.Join(f.stop(ctx, root), f.stop(ctx, m), f.stop(ctx, late))
	}) != nil {
		return
	}
	fails(ctx, r, p+"nobody-has-a-copy", d, errorCase{cmd: "cbb recovery -yes -keys-in-file", stdin: g.sheet + "\n", want: []string{"no copy of the group was found"}})
	if r.Do(p+"moves", func() error {
		if err := f.start(ctx, m); err != nil {
			return err
		}
		if err := recoverAs(ctx, g, d, root.Name); err != nil {
			return err
		}
		live := []*Device{d, m}
		return errors.Join(listsAs(ctx, live, d.Name, "root", false, timeout), listsAs(ctx, live, root.Name, "", true, timeout))
	}) != nil {
		return
	}
	r.Case(p+"all-follow", func() error {
		if err := f.start(ctx, late); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{late}, d.Name, "root", false, time.Minute); err != nil {
			return err
		}
		if err := setMode(ctx, d, "shared"); err != nil {
			return err
		}
		return errors.Join(syncs(ctx, g, d, late, "from the device that took the group over", timeout), syncs(ctx, g, m, d, "to the device that took the group over", timeout))
	})
}

// behindCopy (G26): the main device removes a device while every other one is
// off, and is lost before any of them has the group's copy with that change. The
// group moves with the list of before: cbb shows it and asks the person to look at
// it, and the removed device, which is in it again, is removed once more. The used
// recovery key is kept until another device has the new copy.
func behindCopy(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G26-behind/"
	g := fleetGroup(ctx, r, f, "fleet/G26-behind", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	root, taker, m, gone := g.members[0], g.members[1], g.members[2], g.members[3]
	if r.Do(p+"lost-with-a-change", func() error {
		if err := errors.Join(f.stop(ctx, taker), f.stop(ctx, m), f.stop(ctx, gone)); err != nil {
			return err
		}
		// Nobody else has to be there for a change of the group.
		if err := succeeds(ctx, root, "cbb remove "+gone.Name, "", "Removed "); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{root}, gone.Name, "", true, timeout); err != nil {
			return err
		}
		return errors.Join(f.stop(ctx, root), f.start(ctx, taker))
	}) != nil {
		return
	}
	if r.Do(p+"moves", func() error {
		t, stays, _, err := startMove(ctx, taker, g.sheet, root.Name)
		if err != nil {
			return err
		}
		defer t.stop()
		if err := lists(stays, taker.Name, m.Name, gone.Name); err != nil {
			return t.failed(err)
		}
		if err := t.say("y"); err != nil {
			return err
		}
		if _, err := t.see(keptRE, joinTime); err != nil {
			return err
		}
		g.sheet = sheetOf(t.shown())
		if err := t.say("y"); err != nil {
			return err
		}
		if _, err := t.see(mainNowRE, joinTime); err != nil {
			return err
		}
		if err := t.end(joinTime); err != nil {
			return err
		}
		if err := afterMove(t.shown(), keepItToo, taker, m, gone); err != nil {
			return t.failed(err)
		}
		return succeeds(ctx, taker, "cbb status", "", noCopyYet)
	}) != nil {
		return
	}
	if r.Do(p+"all-follow", func() error {
		if err := errors.Join(f.start(ctx, m), f.start(ctx, gone)); err != nil {
			return err
		}
		live := []*Device{taker, m, gone}
		if err := errors.Join(listsAs(ctx, live, taker.Name, "root", false, time.Minute), listsAs(ctx, live, gone.Name, "", false, timeout)); err != nil {
			return err
		}
		return eventually(ctx, time.Minute, func() error {
			out, err := Run(ctx, taker, "cbb status", "")
			if err == nil && strings.Contains(out, noCopyYet) {
				err = fmt.Errorf("%s still says that no other device has the group's new copy", taker.Name)
			}
			return err
		})
	}) != nil {
		return
	}
	r.Case(p+"removed-again", func() error {
		if err := succeeds(ctx, taker, "cbb remove "+gone.Name, "", "Removed "); err != nil {
			return err
		}
		if err := errors.Join(overFor(ctx, gone, wasRemoved, timeout), listsAs(ctx, []*Device{taker, m}, gone.Name, "", true, timeout)); err != nil {
			return err
		}
		return syncs(ctx, g, taker, m, "after the removal was done again", timeout)
	})
}
