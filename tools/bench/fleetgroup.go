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

// What cbb says of the group and its main device; keep these in step with
// member/src/group_cli.rs, member/src/service/group.rs and
// member/src/status_text.rs.
const (
	mainOnly    = "only the group's main device does this"
	wasRemoved  = "This device was removed from the group."
	wasClosed   = "The group was closed."
	stillOthers = "close the group with cbb leave -close"
	notYet      = "CBB cannot do this yet"
)

var (
	leaveRE     = regexp.MustCompile(`Leave the group\? \[y/N\] `)
	closeRE     = regexp.MustCompile(`Close the group\? \[y/N\] `)
	leftRE      = regexp.MustCompile(`Left the group: cbb pair joins one\.`)
	closedNowRE = regexp.MustCompile(`The group is closed\. Keep this device on`)
)

// overFor waits until d is in no group, says why, and has erased the group.
func overFor(ctx context.Context, d *Device, why string, timeout time.Duration) error {
	if err := eventually(ctx, timeout, func() error {
		out, err := Run(ctx, d, "cbb status", "")
		if err != nil {
			return err
		}
		if !strings.Contains(out, "Not in a group") || !strings.Contains(out, why) {
			return fmt.Errorf("%s does not say that it is in no group and why (%s): %q", d.Name, why, out)
		}
		return nil
	}); err != nil {
		return err
	}
	return keepsNothing(ctx, d)
}

// makeAdmin makes d an admin and waits until every member lists it as one.
func makeAdmin(ctx context.Context, root, d *Device, members []*Device, timeout time.Duration) error {
	if err := succeeds(ctx, root, "cbb admin "+d.Name, "", "is an admin now"); err != nil {
		return err
	}
	return listsAs(ctx, members, d.Name, "admin", false, timeout)
}

// roles (G20, G21, G30, K9, M5): who may do what. The main device alone changes
// the group, an admin no more than any other device, and each is refused with
// the reason; any device tells another one to turn its sync off or on. Every
// member shows who is the main device and an admin, and where each keeps its key.
func roles(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G20-roles/"
	g := fleetGroup(ctx, r, f, "fleet/G20-roles", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	root, admin, m1, m2 := g.members[0], g.members[1], g.members[2], g.members[3]
	r.Case(p+"main-shown", func() error {
		return listsAs(ctx, g.members, root.Name, "root", false, timeout)
	})
	r.Case("fleet/K9-keys-shown", func() error {
		// The containers have no TPM: each said at the door that its key is
		// in a file, and every list shows it.
		for _, d := range g.members {
			if err := listsAs(ctx, g.members, d.Name, "in a file", false, timeout); err != nil {
				return err
			}
		}
		return nil
	})
	r.Case(p+"admin", func() error { return makeAdmin(ctx, root, admin, g.members, timeout) })
	for _, by := range []struct {
		name string
		d    *Device
	}{{"admin", admin}, {"member", m1}} {
		for name, cmd := range map[string]string{
			"makes-no-admin":  "cbb admin " + m2.Name,
			"takes-no-rights": "cbb admin -revoke " + admin.Name,
			"removes-nobody":  "cbb remove " + m2.Name,
			"removes-no-main": "cbb remove " + root.Name,
			"sets-no-times":   "cbb ttl 10m",
			"closes-nothing":  "cbb leave -close -yes",
			"renames-nobody":  "cbb rename " + m2.Name + " other",
			"asks-no-proof":   "cbb keys proven",
		} {
			fails(ctx, r, p+"G21-"+by.name+"-"+name, by.d, errorCase{cmd: cmd, want: []string{mainOnly}})
		}
	}
	r.Case(p+"G21-nothing-changed", func() error {
		for name, mark := range map[string]string{root.Name: "root", admin.Name: "admin", m1.Name: "", m2.Name: ""} {
			if err := listsAs(ctx, g.members, name, mark, false, timeout); err != nil {
				return err
			}
		}
		return succeeds(ctx, m1, "cbb ttl", "", "A copy lives 5m in the group and a hidden text 1m")
	})
	r.Case(p+"no-such-device", func() error {
		for _, cmd := range []string{"cbb admin nobody", "cbb remove nobody", "cbb sync -on nobody off"} {
			if err := errorShown(ctx, root, errorCase{cmd: cmd, want: []string{`no device "nobody" in the group`}}); err != nil {
				return err
			}
		}
		return nil
	})
	// The main device has every right already, and only an admin's can be taken.
	fails(ctx, r, p+"main-is-no-admin", root, errorCase{cmd: "cbb admin " + root.Name, want: []string{"no such device"}})
	fails(ctx, r, p+"no-rights-to-take", root, errorCase{cmd: "cbb admin -revoke " + m1.Name, want: []string{"is no admin"}})
	r.Case(p+"rights-taken", func() error {
		if err := succeeds(ctx, root, "cbb admin -revoke "+admin.Name, "", "is no admin any more"); err != nil {
			return err
		}
		return eventually(ctx, timeout, func() error {
			for _, d := range g.members {
				row, err := statusRow(ctx, d, admin.Name)
				if err != nil {
					return err
				}
				if strings.Contains(row, " admin ") {
					return fmt.Errorf("%s still lists %s as an admin: %q", d.Name, admin.Name, row)
				}
			}
			return nil
		})
	})
	r.Case(p+"admin-again-after-restart", func() error {
		// The mark is in the group's settings, which each device keeps.
		if err := makeAdmin(ctx, root, admin, g.members, timeout); err != nil {
			return err
		}
		for _, d := range []*Device{root, m1} {
			if err := signalService(ctx, d, "KILL"); err != nil {
				return err
			}
		}
		return listsAs(ctx, g.members, admin.Name, "admin", false, timeout)
	})
	for _, by := range []*Device{root, admin, m1} {
		r.Case(p+"M5-sync-by-"+by.Name, func() error {
			for _, c := range []struct{ word, says string }{{"off", "Sync is off"}, {"on", "Sync is on"}} {
				if err := succeeds(ctx, by, "cbb sync -on "+m2.Name+" "+c.word, "", "Sync is "+c.word); err != nil {
					return err
				}
				if err := succeeds(ctx, m2, "cbb sync", "", c.says); err != nil {
					return err
				}
				if err := listsAs(ctx, []*Device{root, admin, m1}, m2.Name, " "+c.word+" ", false, timeout); err != nil {
					return err
				}
			}
			return nil
		})
	}
	r.Case(p+"M5-own-row", func() error {
		err := succeeds(ctx, m1, "cbb sync -on "+m2.Name+" off", "", "Sync is off")
		if err == nil {
			err = listsAs(ctx, []*Device{m2}, m2.Name, " off ", false, timeout)
		}
		return errors.Join(err, succeeds(ctx, m1, "cbb sync -on "+m2.Name+" on", "", "Sync is on"))
	})
	fails(ctx, r, p+"M5-not-this-device", m1, errorCase{cmd: "cbb sync -on " + m1.Name + " off", want: []string{"-on names this device"}})
	r.Case(p+"M5-stopped-target", func() error {
		if err := f.stop(ctx, m2); err != nil {
			return err
		}
		start := time.Now()
		if err := errorShown(ctx, m1, errorCase{cmd: "cbb sync -on " + m2.Name + " off", want: []string{"not connected", "No answer came"}}); err != nil {
			return err
		}
		if took := time.Since(start); took > 2*35*time.Second {
			return fmt.Errorf("the two refusals took %s", took.Round(time.Second))
		}
		if err := f.start(ctx, m2); err != nil {
			return err
		}
		return succeeds(ctx, m2, "cbb sync", "", "Sync is on")
	})
	// G30: the bus has no other names of devices yet. This case goes for those
	// of the catalogue once it has.
	fails(ctx, r, p+"G30-rename-not-yet", root, errorCase{cmd: "cbb rename " + m2.Name + " other", want: []string{notYet}})
}

// removal (G23, S24): the main device removes a member and an admin, by name
// and by the start of an ID, with nobody else asked. The removed device erases
// the group and says why, its connections close, and it gets and gives nothing;
// the others go on. One that cannot hear of its removal still does nothing to
// the others.
func removal(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G23-removal/"
	g := fleetGroup(ctx, r, f, "fleet/G23-removal", 6)
	if g == nil || len(g.members) < 6 {
		return
	}
	root, stays, byName, byID, admin, deaf := g.members[0], g.members[1], g.members[2], g.members[3], g.members[4], g.members[5]
	if r.Do(p+"admin", func() error { return makeAdmin(ctx, root, admin, g.members, timeout) }) != nil {
		return
	}
	live := []*Device{root, stays, deaf}
	gone := func(d *Device, target string) error {
		if err := succeeds(ctx, root, "cbb remove "+target, "", "Removed "+d.Name+" from the group"); err != nil {
			return err
		}
		if err := listsAs(ctx, live, d.Name, "", true, timeout); err != nil {
			return err
		}
		if err := overFor(ctx, d, wasRemoved, timeout); err != nil {
			return err
		}
		for _, m := range live {
			if err := eventually(ctx, timeout, func() error {
				dialled, taken, err := memberConns(ctx, m, d)
				if err == nil && dialled+taken > 0 {
					err = fmt.Errorf("%s keeps %d connections with %s, which was removed", m.Name, dialled+taken, d.Name)
				}
				return err
			}); err != nil {
				return err
			}
		}
		return nil
	}
	r.Case(p+"by-name", func() error { return gone(byName, byName.Name) })
	r.Case(p+"by-id", func() error {
		id, err := deviceOf(ctx, byID)
		if err != nil {
			return err
		}
		return gone(byID, id[:12])
	})
	r.Case(p+"an-admin", func() error { return gone(admin, admin.Name) })
	r.Case(p+"the-rest-syncs", func() error {
		for _, d := range live {
			text := "cbb-bench " + g.run + " after the removals from " + d.Name
			if err := Copy(ctx, d, text); err != nil {
				return err
			}
			for _, to := range live {
				if err := arrives(ctx, to, text, timeout); err != nil {
					return err
				}
			}
			for _, out := range []*Device{byName, byID, admin} {
				if err := hasNot(ctx, out, text); err != nil {
					return err
				}
			}
		}
		return nil
	})
	fails(ctx, r, p+"copies-nothing", byName, errorCase{cmd: "cbb copy", stdin: "from a removed device", want: []string{"in no group", "not in a group"}})
	r.Case(p+"unaware", func() error {
		// The main device cannot reach it, so it goes on as a member; the other
		// one knows and takes nothing from it.
		if err := cut(ctx, root, deaf); err != nil {
			return err
		}
		defer func() { _ = heal(ctx, root, deaf) }()
		if err := succeeds(ctx, root, "cbb remove "+deaf.Name, "", "Removed "); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{root, stays}, deaf.Name, "", true, timeout); err != nil {
			return err
		}
		if err := isInGroup(ctx, deaf, g.tag); err != nil {
			return fmt.Errorf("it heard of the removal, so this proves nothing: %w", err)
		}
		text := "cbb-bench " + g.run + " from a removed device that does not know"
		if err := copyAlone(ctx, deaf, text, false); err != nil {
			return err
		}
		if _, err := Run(ctx, deaf, "cbb sync -on "+stays.Name+" off", ""); err == nil {
			return errors.New("a removed device turned the sync of another one off")
		}
		if err := staysAway(ctx, stays, text); err != nil {
			return err
		}
		if err := succeeds(ctx, stays, "cbb sync", "", "Sync is on"); err != nil {
			return err
		}
		after := "cbb-bench " + g.run + " to the device that stays"
		if err := Copy(ctx, root, after); err != nil {
			return err
		}
		if err := arrives(ctx, stays, after, timeout); err != nil {
			return err
		}
		return hasNot(ctx, deaf, after)
	})
	r.Case(p+"hears-of-it-later", func() error {
		if err := heal(ctx, root, deaf); err != nil {
			return err
		}
		return overFor(ctx, deaf, wasRemoved, time.Minute)
	})
}

// leaving (G45): a device that leaves by itself asks first, erases the group
// and what the group gave it to do, and is gone for those that heard it; the
// main device keeps it in its list until its person removes it. The main device
// of a group with others does not leave it.
func leaving(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G45-leaving/"
	g := fleetGroup(ctx, r, f, "fleet/G45-leaving", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	root, m, d, away := g.members[0], g.members[1], g.members[2], g.members[3]
	r.Case(p+"asks-first", func() error {
		t, err := startTalk(ctx, d, "cbb leave")
		if err != nil {
			return err
		}
		defer t.stop()
		if _, err := t.see(leaveRE, joinTime); err != nil {
			return err
		}
		if err := t.say("n"); err != nil {
			return err
		}
		if err := t.refuses("Nothing changed", joinTime); err != nil {
			return err
		}
		return isInGroup(ctx, d, g.tag)
	})
	fails(ctx, r, p+"main-stays", root, errorCase{cmd: "cbb leave -yes", want: []string{stillOthers}})
	fails(ctx, r, p+"main-has-its-keys", root, errorCase{cmd: "cbb leave -without-closing -yes", want: []string{stillOthers}})
	if r.Do(p+"leaves", func() error {
		// What the group may do here goes with it, the device's own settings stay.
		for _, cmd := range []string{"cbb action enable restart -yes", "cbb paste-receive on", "cbb config max-copy 50MiB"} {
			if _, err := Run(ctx, d, cmd, ""); err != nil {
				return err
			}
		}
		if err := f.stop(ctx, away); err != nil {
			return err
		}
		t, err := startTalk(ctx, d, "cbb leave")
		if err != nil {
			return err
		}
		defer t.stop()
		if _, err := t.see(leaveRE, joinTime); err != nil {
			return err
		}
		if err := t.say("y"); err != nil {
			return err
		}
		if _, err := t.see(leftRE, joinTime); err != nil {
			return err
		}
		if err := t.end(joinTime); err != nil {
			return err
		}
		return errors.Join(inNoGroup(ctx, d), keepsNothing(ctx, d))
	}) != nil {
		return
	}
	r.Case(p+"settings-stay", func() error { return succeeds(ctx, d, "cbb config", "", "50 MiB") })
	r.Case(p+"gone-for-the-others", func() error { return listsAs(ctx, []*Device{m}, d.Name, "", true, timeout) })
	r.Case(p+"main-keeps-it-listed", func() error {
		row, err := statusRow(ctx, root, d.Name)
		if err == nil && strings.Contains(row, "online") {
			err = fmt.Errorf("%s lists %s, which left, as online: %q", root.Name, d.Name, row)
		}
		return err
	})
	r.Case(p+"unheard", func() error {
		// Nobody told the device that was off: it lists the one that left
		// until the main device removes it.
		if err := f.start(ctx, away); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{away}, root.Name, "online", false, timeout); err != nil {
			return err
		}
		if err := succeeds(ctx, root, "cbb remove "+d.Name, "", "Removed "); err != nil {
			return err
		}
		return listsAs(ctx, []*Device{root, m, away}, d.Name, "", true, timeout)
	})
	fails(ctx, r, p+"no-group-to-leave", d, errorCase{cmd: "cbb leave -yes", want: []string{"in no group, so there is nothing to leave"}})
	r.Case(p+"joins-again", func() error {
		if _, err := pairOne(ctx, root, d); err != nil {
			return err
		}
		// What the group's devices might do here did not outlive the group.
		out, err := Run(ctx, d, "cbb action; cbb paste-receive", "")
		if err != nil {
			return err
		}
		if !regexp.MustCompile(`(?m)^restart +off`).MatchString(out) || !strings.Contains(out, "Remote paste is off") {
			return fmt.Errorf("%s left the group and joined again, and its actions or remote paste are still on: %q", d.Name, out)
		}
		if err := setMode(ctx, d, "shared"); err != nil {
			return err
		}
		return syncs(ctx, g, d, m, "from the device that left and came back", timeout)
	})
	r.Case(p+"main-alone-leaves", func() error {
		// Several names are one change of the group.
		if err := succeeds(ctx, root, "cbb remove "+m.Name+" "+d.Name+" "+away.Name, "", "Removed "); err != nil {
			return err
		}
		for _, x := range []*Device{m, d, away} {
			if err := overFor(ctx, x, wasRemoved, timeout); err != nil {
				return err
			}
		}
		if err := succeeds(ctx, root, "cbb leave -yes", "", "Left the group"); err != nil {
			return err
		}
		return errors.Join(inNoGroup(ctx, root), keepsNothing(ctx, root))
	})
}

// closing (G46): the main device closes the group after a question that names
// the others: those that are on erase it now, one that was off once it meets the
// main device, which stays in the closed group and changes it no more. One that
// comes after the main device left keeps the group until it is left there.
func closing(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G46-closing/"
	g := fleetGroup(ctx, r, f, "fleet/G46-closing", 5)
	if g == nil || len(g.members) < 5 {
		return
	}
	root, on1, on2, late, never := g.members[0], g.members[1], g.members[2], g.members[3], g.members[4]
	if r.Do(p+"off", func() error { return errors.Join(f.stop(ctx, late), f.stop(ctx, never)) }) != nil {
		return
	}
	// asks runs cbb leave on the main device up to its question.
	asks := func(question *regexp.Regexp, names ...*Device) (*talk, error) {
		t, err := startTalk(ctx, root, "cbb leave")
		if err != nil {
			return nil, err
		}
		if _, err := t.see(question, joinTime); err != nil {
			t.stop()
			return nil, err
		}
		for _, d := range names {
			if !strings.Contains(t.shown(), d.Name) {
				t.stop()
				return nil, t.failed(fmt.Errorf("the question does not name %s", d.Name))
			}
		}
		return t, nil
	}
	r.Case(p+"asks-first", func() error {
		t, err := asks(closeRE, on1, on2, late, never)
		if err != nil {
			return err
		}
		defer t.stop()
		if err := t.say("n"); err != nil {
			return err
		}
		if err := t.refuses("Nothing changed", joinTime); err != nil {
			return err
		}
		return syncs(ctx, g, on1, on2, "after a no to closing the group", timeout)
	})
	if r.Do(p+"closes", func() error {
		t, err := asks(closeRE, on1, on2, late, never)
		if err != nil {
			return err
		}
		defer t.stop()
		if err := t.say("y"); err != nil {
			return err
		}
		if _, err := t.see(closedNowRE, joinTime); err != nil {
			return err
		}
		return t.end(joinTime)
	}) != nil {
		return
	}
	for _, d := range []*Device{on1, on2} {
		r.Case(p+"over-for-"+d.Name, func() error { return overFor(ctx, d, wasClosed, timeout) })
	}
	// stays checks that the main device is in the closed group.
	stays := func() error {
		if err := isInGroup(ctx, root, g.tag); err != nil {
			return err
		}
		return succeeds(ctx, root, "cbb status", "", wasClosed)
	}
	r.Case(p+"main-stays", func() error {
		if err := stays(); err != nil {
			return err
		}
		if err := signalService(ctx, root, "KILL"); err != nil {
			return err
		}
		return eventually(ctx, 20*time.Second, stays)
	})
	for name, ec := range map[string]errorCase{
		"no-times":    {cmd: "cbb ttl 10m"},
		"no-admin":    {cmd: "cbb admin " + late.Name},
		"no-removal":  {cmd: "cbb remove " + late.Name},
		"no-joining":  {cmd: "cbb pair"},
		"no-recovery": {cmd: "cbb recovery -yes", stdin: g.sheet + "\n"},
	} {
		ec.want = []string{"the group is closed"}
		fails(ctx, r, p+"closed-takes-"+name, root, ec)
	}
	r.Case(p+"late-learns", func() error {
		if err := f.start(ctx, late); err != nil {
			return err
		}
		return overFor(ctx, late, wasClosed, time.Minute)
	})
	r.Case(p+"main-leaves", func() error {
		t, err := asks(leaveRE)
		if err != nil {
			return err
		}
		defer t.stop()
		if !strings.Contains(t.shown(), "Devices that were off learn it only from this device") {
			return t.failed(errors.New("the question does not say what those that were off miss"))
		}
		if err := t.say("y"); err != nil {
			return err
		}
		if err := t.end(joinTime); err != nil {
			return err
		}
		return errors.Join(inNoGroup(ctx, root), keepsNothing(ctx, root))
	})
	r.Case(p+"too-late", func() error {
		if err := f.start(ctx, never); err != nil {
			return err
		}
		time.Sleep(quiet)
		if err := succeeds(ctx, never, "cbb status", "", "(Linux, member), group"); err != nil {
			return fmt.Errorf("nobody was there to tell it that the group is closed, and yet: %w", err)
		}
		if err := succeeds(ctx, never, "cbb leave -yes", "", "Left the group"); err != nil {
			return err
		}
		return errors.Join(inNoGroup(ctx, never), keepsNothing(ctx, never))
	})
}
