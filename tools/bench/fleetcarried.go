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

// What cbb pair shows on an admin about a code on its way to the main device, and
// on that one about the device; keep these in step with member/src/pair_cli.rs and
// member/src/service/group.rs.
var (
	opensRE     = regexp.MustCompile(`(?m)^Open CBB on (.*)\.\r?\n`)
	looksRE     = regexp.MustCompile(`(?m)^(.*) is looking for the new device…\r?\n`)
	confirmOnRE = regexp.MustCompile(`(?m)^Confirm (.*) on (.*)\.\r?\n`)
	stateRE     = regexp.MustCompile(`(?m)^.*the copy of the group is \d+\.\d+`)
	forwardedRE = regexp.MustCompile(`(?m)^Forwarded by (.*)\r?\n`)
)

const (
	notAdmin    = "only the main device or an admin can do this"
	mainRefused = "the person at the main device did not let the new device in"
	mainBusy    = "another device is being added on the main device"
	mainAgain   = "CBB on the main device started again"
	mainLate    = "the new device was not added in time"
)

// carriedCode is a new device whose code an admin takes to the main device.
type carriedCode struct {
	admin, new *talk
	code       string
}

// groupStates says which state of the group each of these devices logged last,
// for a failure about rights: it shows at once whether they agree.
func groupStates(ctx context.Context, devices ...*Device) string {
	var said []string
	for _, d := range devices {
		logs, err := docker(ctx, "logs", "--timestamps", d.Container)
		if err != nil {
			said = append(said, fmt.Sprintf("%s: %v", d.Name, err))
			continue
		}
		said = append(said, d.Name+": "+lastState(logs))
	}
	return strings.Join(said, "\n")
}

// lastState finds the last line of a log that names a state of the group; the
// words are of core/src/bus/keeping.rs.
func lastState(logs string) string {
	if all := stateRE.FindAllString(logs, -1); len(all) > 0 {
		return all[len(all)-1]
	}
	return "its log names no state of the group"
}

func (c *carriedCode) stop() {
	c.admin.stop()
	c.new.stop()
}

// carryCode has d show the code of the way w, and types it on admin.
func carryCode(ctx context.Context, admin, d *Device, w way) (*carriedCode, error) {
	showing, code, err := showPair(ctx, d, w)
	if err != nil {
		return nil, err
	}
	typing, err := typeCode(ctx, admin, code)
	if err != nil {
		showing.stop()
		return nil, err
	}
	return &carriedCode{admin: typing, new: showing, code: code}, nil
}

// waitsFor waits until the admin says that main asks its person about d.
func (c *carriedCode) waitsFor(main, d *Device) error {
	said, err := c.admin.see(confirmOnRE, joinTime, c.new)
	if err == nil && (said[1] != d.Name || said[2] != main.Name) {
		err = c.admin.failed(fmt.Errorf("it names %q and %q, not %s and %s", said[1], said[2], d.Name, main.Name))
	}
	return err
}

// asksAbout runs cbb pair on main, which asks at once about d, says which admin
// forwarded it and what it says of itself.
func asksAbout(ctx context.Context, main, admin, d *Device) (*talk, error) {
	t, err := startTalk(ctx, main, "cbb pair")
	if err != nil {
		return nil, err
	}
	by, err := t.see(forwardedRE, joinTime)
	if err == nil && by[1] != admin.Name {
		err = t.failed(fmt.Errorf("it names %q as the one that forwarded the device, not %s", by[1], admin.Name))
	}
	if err == nil {
		var name []string
		if name, err = t.see(asksRE, joinTime); err == nil && name[1] != d.Name {
			err = t.failed(fmt.Errorf("it asks about %q, not %s", name[1], d.Name))
		}
	}
	if err == nil && !strings.Contains(t.shown(), saysOfItself) {
		err = t.failed(fmt.Errorf("the question does not come with %q", saysOfItself))
	}
	if err != nil {
		t.stop()
		return nil, err
	}
	return t, nil
}

// admitCarried says yes on main, and waits until all three devices say that the new
// one is in.
func (c *carriedCode) admitCarried(ctx context.Context, main, admin, d *Device) error {
	t, err := asksAbout(ctx, main, admin, d)
	if err != nil {
		return err
	}
	defer t.stop()
	if err := inNoGroup(ctx, d); err != nil {
		return fmt.Errorf("before the main device said yes: %w", err)
	}
	if err := t.say("y"); err != nil {
		return err
	}
	for _, at := range []*talk{t, c.admin} {
		if _, err := at.see(inGroupRE, joinTime, c.new); err != nil {
			return err
		}
	}
	return errors.Join(t.end(joinTime), c.admin.end(joinTime), c.new.end(joinTime))
}

// refuseCarried says no on main, and waits until the admin hears of it; the new
// device is in no group.
func (c *carriedCode) refuseCarried(ctx context.Context, main, admin, d *Device) error {
	t, err := asksAbout(ctx, main, admin, d)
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
	if _, err := c.admin.see(regexp.MustCompile(mainRefused), joinTime); err != nil {
		return err
	}
	return notLetIn(ctx, main, d)
}

// carried (G47): an admin takes the code of a new device to the main device, whose
// person decides about it, as about any other. The admin says how that ends, and
// nothing about the network of the main device.
func carried(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G47-carried/"
	g := fleetGroup(ctx, r, f, "fleet/G47-carried", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	main, admin, m := g.members[0], g.members[1], g.members[2]
	fails(ctx, r, p+"no-admin", admin, errorCase{cmd: "cbb pair -code", stdin: "12345678\n", want: []string{notAdmin}})
	if r.Do(p+"admin", func() error { return makeAdmin(ctx, main, admin, g.members, timeout) }) != nil {
		return
	}
	var codes []string
	// brought has a new device ask at the main device over the admin.
	brought := func(d *Device, w way) (*carriedCode, error) {
		c, err := carryCode(ctx, admin, d, w)
		if err != nil {
			return nil, err
		}
		codes = append(codes, c.code)
		if err := c.waitsFor(main, d); err != nil {
			c.stop()
			return nil, err
		}
		return c, nil
	}
	for _, w := range []way{byDigits, byNewLink} {
		r.Case(p+string(w), func() error {
			d, err := f.Add(ctx)
			if err != nil {
				return err
			}
			c, err := brought(d, w)
			if err != nil {
				return err
			}
			defer c.stop()
			if err := c.admitCarried(ctx, main, admin, d); err != nil {
				return err
			}
			if err := setMode(ctx, d, "shared"); err != nil {
				return err
			}
			if err := listsAs(ctx, []*Device{main, admin, m, d}, d.Name, "in a file", false, timeout); err != nil {
				return err
			}
			// In as any other device: the main one alone changes the group.
			if err := errorShown(ctx, d, errorCase{cmd: "cbb pair", want: []string{notAdmin}}); err != nil {
				return err
			}
			return errors.Join(syncs(ctx, g, d, m, "from a device that an admin added by "+string(w), timeout),
				syncs(ctx, g, m, d, "to a device that an admin added by "+string(w), timeout))
		})
	}
	var d *Device
	if r.Do(p+"new-device", func() error {
		var err error
		d, err = f.Add(ctx)
		return err
	}) != nil {
		return
	}
	r.Case(p+"person-says-no", func() error {
		c, err := brought(d, byDigits)
		if err != nil {
			return err
		}
		defer c.stop()
		return c.refuseCarried(ctx, main, admin, d)
	})
	r.Case(p+"wrong-digits", func() error {
		// Without -code the admin asks for the digits too.
		showing, dead, err := showPair(ctx, d, byDigits)
		if err != nil {
			return err
		}
		typing, err := startTalk(ctx, admin, "cbb pair")
		if err != nil {
			showing.stop()
			return err
		}
		c := &carriedCode{admin: typing, new: showing}
		defer c.stop()
		fresh := func() (string, error) {
			if err := showing.say(""); err != nil {
				return "", err
			}
			return byDigits.showCode(showing)
		}
		if _, err := fresh(); err != nil {
			return err
		}
		if _, err := typing.see(typesRE, joinTime); err != nil {
			return err
		}
		if err := typing.say(dead); err != nil {
			return err
		}
		if _, err := typing.see(notThoseRE, joinTime, showing); err != nil {
			return err
		}
		if _, err := showing.see(otherTypedRE, joinTime); err != nil {
			return err
		}
		if c.code, err = fresh(); err != nil {
			return err
		}
		codes = append(codes, c.code)
		if _, err := typing.see(typesRE, joinTime); err != nil {
			return err
		}
		if err := typing.say(c.code); err != nil {
			return err
		}
		if err := c.waitsFor(main, d); err != nil {
			return err
		}
		return c.refuseCarried(ctx, main, admin, d)
	})
	r.Case(p+"main-device-busy", func() error {
		// The person at the main device adds one themselves.
		window, _, err := showPair(ctx, main, byMainLink)
		if err != nil {
			return err
		}
		defer window.stop()
		c, err := carryCode(ctx, admin, d, byDigits)
		if err != nil {
			return err
		}
		defer c.stop()
		if _, err := c.admin.see(regexp.MustCompile(mainBusy), joinTime); err != nil {
			return err
		}
		return notLetIn(ctx, main, d)
	})
	r.Case(p+"main-device-away", func() error {
		if err := f.stop(ctx, main); err != nil {
			return err
		}
		c, err := carryCode(ctx, admin, d, byNewLink)
		if err != nil {
			return errors.Join(err, f.start(ctx, main))
		}
		defer c.stop()
		said, err := c.admin.see(opensRE, joinTime)
		if err == nil && said[1] != main.Name {
			err = c.admin.failed(fmt.Errorf("it names %q, not %s", said[1], main.Name))
		}
		if err := errors.Join(err, f.start(ctx, main)); err != nil {
			return err
		}
		// The code goes on by itself, and the main device asks.
		if _, err := c.admin.see(looksRE, time.Minute); err != nil {
			return err
		}
		if err := c.waitsFor(main, d); err != nil {
			return err
		}
		return c.refuseCarried(ctx, main, admin, d)
	})
	r.Case(p+"main-device-restarted", func() error {
		// The question of before is gone with the service, and nobody is let in.
		c, err := brought(d, byDigits)
		if err != nil {
			return err
		}
		defer c.stop()
		if err := signalService(ctx, main, "KILL"); err != nil {
			return err
		}
		if _, err := c.admin.see(regexp.MustCompile(mainAgain), time.Minute); err != nil {
			return err
		}
		return notLetIn(ctx, main, d)
	})
	r.Case(p+"admin-leaves", func() error {
		// The code is at the main device, so the command may end on the admin.
		// Another code waits until that one is over, and the next command shows
		// how it stands.
		c, err := brought(d, byNewLink)
		if err != nil {
			return err
		}
		defer c.stop()
		c.admin.stop()
		if err := errorShown(ctx, admin, errorCase{cmd: "cbb pair -code", stdin: "12345678\n",
			want: []string{"the main device still has the code you sent before"}}); err != nil {
			return err
		}
		if c.admin, err = startTalk(ctx, admin, "cbb pair"); err != nil {
			return err
		}
		if err := c.waitsFor(main, d); err != nil {
			return err
		}
		if err := c.admitCarried(ctx, main, admin, d); err != nil {
			return err
		}
		return listsAs(ctx, []*Device{main, admin, m, d}, d.Name, "", false, timeout)
	})
	r.Case(p+"no-way-to-it", func() error {
		// The main device does not reach the new one. The admin hears of that only
		// when the code is over, and no reason.
		far, err := f.Add(ctx)
		if err != nil {
			return err
		}
		if err := cut(ctx, main, far); err != nil {
			return err
		}
		defer func() { _ = heal(ctx, main, far) }()
		c, err := carryCode(ctx, admin, far, byNewLink)
		if err != nil {
			return err
		}
		defer c.stop()
		start := time.Now()
		if _, err := c.admin.see(regexp.MustCompile(mainLate), codeLife+time.Minute); err != nil {
			return err
		}
		if took := time.Since(start); took < codeLife-10*time.Second {
			return fmt.Errorf("the admin heard after %s that the main device does not reach the address of the code", took.Round(time.Second))
		}
		return notLetIn(ctx, main, far)
	})
	r.Case(p+"rights-taken", func() error {
		if err := succeeds(ctx, main, "cbb admin -revoke "+admin.Name, "", "is no admin any more"); err != nil {
			return err
		}
		err := eventually(ctx, timeout, func() error {
			return errorShown(ctx, admin, errorCase{cmd: "cbb pair", want: []string{notAdmin}})
		})
		if err != nil {
			return fmt.Errorf("%w\n%s", err, groupStates(ctx, main, admin))
		}
		return nil
	})
	r.Case(p+"codes-not-in-logs", func() error {
		for _, x := range []*Device{main, admin} {
			logs, err := docker(ctx, "logs", x.Container)
			if err != nil {
				return err
			}
			for _, code := range codes {
				for _, form := range codeForms(code) {
					if strings.Contains(logs, form) {
						return fmt.Errorf("the log of %s has the code of a new device", x.Name)
					}
				}
			}
		}
		return nil
	})
}
