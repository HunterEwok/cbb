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

// What cbb pair says of a code that is of no use (engine/src/cpb/joining.rs).
var (
	notThoseRE   = regexp.MustCompile(`(?i)these are not the digits of the new device`)
	otherTypedRE = regexp.MustCompile(`(?i)other digits were typed on the main device`)
	digitsOverRE = regexp.MustCompile(`(?i)the digits are over`)
)

// codeLife is how long a code is good for (docs/bus-joining.md).
const codeLife = 5 * time.Minute

// blockMDNS cuts d off from mDNS both ways; heal undoes it.
func blockMDNS(ctx context.Context, d *Device) error {
	_, err := Run(ctx, d, "iptables -I INPUT -p udp --dport 5353 -j DROP && iptables -I OUTPUT -p udp --dport 5353 -j DROP", "")
	return err
}

// joinWays (G3, G4): a device joins by each of the three ways, and by the two
// that carry addresses also where neither device hears the other's mDNS. The
// main device asks about it by its name, both say that it is in, and it syncs
// both ways.
func joinWays(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G3-ways/"
	g := fleetGroup(ctx, r, f, "fleet/G3-ways", 1)
	if g == nil {
		return
	}
	for _, c := range []struct {
		name string
		way  way
		deaf bool
	}{
		{"digits", byDigits, false},
		{"new-device-link", byNewLink, false},
		{"main-device-link", byMainLink, false},
		{"new-device-link-no-mdns", byNewLink, true},
		{"main-device-link-no-mdns", byMainLink, true},
	} {
		r.Case(p+c.name, func() error {
			d, err := f.Add(ctx)
			if err != nil {
				return err
			}
			if c.deaf {
				if err := blockMDNS(ctx, d); err != nil {
					return err
				}
			}
			pr, err := startPairing(ctx, g.hub, d, c.way)
			if err != nil {
				return err
			}
			defer pr.stop()
			if pr.name != d.Name {
				return pr.main.failed(fmt.Errorf("it asks about %q, not %q", pr.name, d.Name))
			}
			// The container's key is in a file, and it says so at the door.
			if !strings.Contains(pr.main.shown(), saysOfItself) {
				return pr.main.failed(fmt.Errorf("the question does not come with %q", saysOfItself))
			}
			if err := inNoGroup(ctx, d); err != nil {
				return fmt.Errorf("before the main device said yes: %w", err)
			}
			if err := pr.admit(); err != nil {
				return err
			}
			want, err := groupOf(ctx, g.hub)
			if err != nil {
				return err
			}
			if err := isInGroup(ctx, d, want); err != nil {
				return err
			}
			if err := setMode(ctx, d, "shared"); err != nil {
				return err
			}
			if err := syncs(ctx, g, g.hub, d, "to a device that joined by "+c.name, timeout); err != nil {
				return err
			}
			return syncs(ctx, g, d, g.hub, "from a device that joined by "+c.name, timeout)
		})
	}
}

// pairingWindow (G5, G6, G9): what does not let a device in: wrong digits, a
// no, a code that was used, one that another took the place of, and a member
// that is not the main device. After each the right way still works.
func pairingWindow(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/G5-window/"
	g := fleetGroup(ctx, r, f, "fleet/G5-window", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	var a, b *Device
	if r.Do(p+"joiners", func() error {
		ds, err := f.AddN(ctx, 2)
		a, b = ds[0], ds[1]
		return err
	}) != nil {
		return
	}
	r.Case(p+"wrong-digits", func() error { return wrongDigits(ctx, g.hub, a) })
	r.Case(p+"not-digits", func() error {
		for _, typed := range []string{"00000000", "1234", "abcdefgh"} {
			if err := errorShown(ctx, g.hub, errorCase{cmd: "cbb pair -code", stdin: typed + "\n", want: []string{"not the digits of a new device"}}); err != nil {
				return err
			}
		}
		return errorShown(ctx, a, errorCase{cmd: "cbb pair -code", stdin: "12345678\n", want: []string{"not a code of CBB"}})
	})
	r.Case(p+"no", func() error {
		pr, err := startPairing(ctx, g.hub, a, byDigits)
		if err != nil {
			return err
		}
		defer pr.stop()
		if err := pr.main.say("n"); err != nil {
			return err
		}
		if err := errors.Join(pr.main.refuses("Nothing changed", joinTime), pr.new.refuses("did not let this device in", joinTime)); err != nil {
			return err
		}
		return notLetIn(ctx, g.hub, a)
	})
	r.Case("fleet/G6-another-code", func() error {
		// Another cbb pair on the main device ends the joining before it.
		first, old, err := showPair(ctx, g.hub, byMainLink)
		if err != nil {
			return err
		}
		defer first.stop()
		late, err := typeCode(ctx, b, old)
		if err != nil {
			return err
		}
		defer late.stop()
		if _, err := first.see(asksRE, joinTime, late); err != nil {
			return err
		}
		pr, err := startPairing(ctx, g.hub, a, byDigits)
		if err != nil {
			return err
		}
		defer pr.stop()
		if err := first.refuses("another program began to add a device", joinTime); err != nil {
			return err
		}
		if pr.name != a.Name {
			return pr.main.failed(fmt.Errorf("it asks about %q, not %q", pr.name, a.Name))
		}
		if err := pr.main.say("n"); err != nil {
			return err
		}
		return errors.Join(notLetIn(ctx, g.hub, b), notLetIn(ctx, g.hub, a))
	})
	r.Case(p+"code-once", func() error {
		// b types the code with which a is in, and then the main device
		// lets b in by b's own: it asked nothing in between.
		pr, err := startPairing(ctx, g.hub, a, byMainLink)
		if err != nil {
			return err
		}
		defer pr.stop()
		second, err := typeCode(ctx, b, pr.code)
		if err != nil {
			return err
		}
		defer second.stop()
		if err := pr.admit(); err != nil {
			return err
		}
		if err := notLetIn(ctx, g.hub, b); err != nil {
			return err
		}
		second.stop()
		_, err = pairOne(ctx, g.hub, b)
		return err
	})
	r.Case("fleet/G9-not-main", func() error {
		// Until an admin can bring a code to the main device, only that one
		// lets a device in.
		want := []string{"only the group's main device does this"}
		m := g.members[1]
		for _, ec := range []errorCase{
			{cmd: "cbb pair", want: want},
			{cmd: "cbb pair -code", stdin: "12345678\n", want: want},
		} {
			if err := errorShown(ctx, m, ec); err != nil {
				return err
			}
		}
		return isInGroup(ctx, m, g.tag)
	})
}

// wrongDigits: one wrong try takes the digits that d shows. Both devices say
// so, not even the right digits work then, and those that the person at d asks
// for do.
func wrongDigits(ctx context.Context, hub, d *Device) error {
	showing, dead, err := showPair(ctx, d, byDigits)
	if err != nil {
		return err
	}
	defer showing.stop()
	// Those that Enter took away are digits that no device shows.
	other := func() (string, error) {
		if err := showing.say(""); err != nil {
			return "", err
		}
		return byDigits.showCode(showing)
	}
	shown, err := other()
	if err != nil {
		return err
	}
	typing, err := typeCode(ctx, hub, dead)
	if err != nil {
		return err
	}
	defer typing.stop()
	// refused waits until both devices say that the digits were wrong, and
	// the main one asks for others.
	refused := func() error {
		if _, err := typing.see(notThoseRE, joinTime, showing); err != nil {
			return err
		}
		if _, err := showing.see(otherTypedRE, joinTime); err != nil {
			return err
		}
		_, err := typing.see(typesRE, joinTime)
		return err
	}
	if err := refused(); err != nil {
		return err
	}
	// The main device goes on looking with those that were right before the
	// wrong try, and finds d only as d shows others: one more wrong try.
	if err := typing.say(shown); err != nil {
		return err
	}
	if _, err := other(); err != nil {
		return err
	}
	if err := refused(); err != nil {
		return fmt.Errorf("with the digits of before the wrong try: %w", err)
	}
	fresh, err := other()
	if err != nil {
		return err
	}
	if err := typing.say(fresh); err != nil {
		return err
	}
	if _, err := typing.see(asksRE, joinTime, showing); err != nil {
		return err
	}
	if err := typing.say("n"); err != nil {
		return err
	}
	if err := typing.refuses("Nothing changed", joinTime); err != nil {
		return err
	}
	return notLetIn(ctx, hub, d)
}

// notLetIn checks that d is in no group and hub does not list it.
func notLetIn(ctx context.Context, hub, d *Device) error {
	if err := inNoGroup(ctx, d); err != nil {
		return err
	}
	if row, err := statusRow(ctx, hub, d.Name); err == nil {
		return fmt.Errorf("%s lists %s, which did not join: %s", hub.Name, d.Name, row)
	}
	return nil
}

// lateCodes (G5): five minutes after they were shown no code lets a device in:
// both devices say so, and new ones work. A new device that has a code of the
// main device which is over, or used, does not look for it without an end.
func lateCodes(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/G5-late/"
	var hub, d, late *Device
	var window, showing *talk
	var link, digits string
	shown := time.Now()
	if r.Do(p+"codes", func() error {
		ds, err := f.AddN(ctx, 3)
		if err != nil {
			return err
		}
		hub, d, late = ds[0], ds[1], ds[2]
		if _, err := Run(ctx, hub, "cbb new -yes -keys-in-file", ""); err != nil {
			return err
		}
		shown = time.Now()
		if window, link, err = showPair(ctx, hub, byMainLink); err != nil {
			return err
		}
		showing, digits, err = showPair(ctx, d, byDigits)
		return err
	}) != nil {
		if window != nil {
			window.stop()
		}
		return
	}
	defer window.stop()
	defer showing.stop()
	deadLinks := map[string]string{"over": link}
	r.Case(p+"main-device-says", func() error {
		if err := window.refuses("No device joined in time", codeLife+joinTime); err != nil {
			return err
		}
		if took := time.Since(shown); took < codeLife-5*time.Second {
			return window.failed(fmt.Errorf("the code was over after %s", took.Round(time.Second)))
		}
		return nil
	})
	r.Case(p+"new-device-says", func() error {
		_, err := showing.see(digitsOverRE, codeLife+joinTime)
		return err
	})
	r.Case(p+"no-use", func() error {
		// late types the old link, the main device the old digits; then d
		// shows others, which work.
		old, err := typeCode(ctx, late, link)
		if err != nil {
			return err
		}
		defer old.stop()
		typing, err := typeCode(ctx, hub, digits)
		if err != nil {
			return err
		}
		defer typing.stop()
		if err := showing.say(""); err != nil {
			return err
		}
		fresh, err := byDigits.showCode(showing)
		if err != nil {
			return err
		}
		if m := typing.next(asksRE); m != nil {
			return typing.failed(errors.New("it took digits that were over"))
		}
		if err := typing.say(fresh); err != nil {
			return err
		}
		pr := &pairing{main: typing, new: showing}
		if err := pr.asked(); err != nil {
			return err
		}
		if err := pr.admit(); err != nil {
			return err
		}
		return notLetIn(ctx, hub, late)
	})
	r.Case(p+"looks-no-longer", func() error {
		// Whatever is wrong with the code, the new device hears the same: from
		// the network it cannot tell why nobody answers.
		ds, err := f.AddN(ctx, 3)
		if err != nil {
			return err
		}
		if deadLinks["used"], err = pairBy(ctx, hub, ds[0], byMainLink); err != nil {
			return err
		}
		looking := map[string]*talk{}
		for i, why := range []string{"over", "used"} {
			t, err := typeCode(ctx, ds[i+1], deadLinks[why])
			if err != nil {
				return err
			}
			defer t.stop()
			looking[why] = t
		}
		var errs []error
		over := time.Now().Add(codeLife + joinTime)
		for why, t := range looking {
			if err := t.refuses("the main device did not answer; show a new code on it", time.Until(over)); err != nil {
				errs = append(errs, fmt.Errorf("with a code that is %s: %w", why, err))
			}
			t.stop()
			errs = append(errs, inNoGroup(ctx, t.d), keepsNothing(ctx, t.d))
		}
		return errors.Join(errs...)
	})
}

// twoAtOnce (G7): two main devices let a new device in each at the same time
// on one network. The digits lead each to its own one.
func twoAtOnce(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/G7-two-at-once/"
	var hubs, news [2]*Device
	if r.Do(p+"groups", func() error {
		ds, err := f.AddN(ctx, 4)
		if err != nil {
			return err
		}
		hubs, news = [2]*Device(ds[:2]), [2]*Device(ds[2:])
		for _, h := range hubs {
			if _, err := Run(ctx, h, "cbb new -yes -keys-in-file", ""); err != nil {
				return err
			}
		}
		return nil
	}) != nil {
		return
	}
	r.Case(p+"each-to-its-own", func() error {
		// Both show their digits before a main device looks for any.
		var showing [2]*talk
		var digits [2]string
		for i, d := range news {
			var err error
			if showing[i], digits[i], err = showPair(ctx, d, byDigits); err != nil {
				return err
			}
			defer showing[i].stop()
		}
		var prs [2]*pairing
		for i, h := range hubs {
			typing, err := typeCode(ctx, h, digits[i])
			if err != nil {
				return err
			}
			prs[i] = &pairing{main: typing, new: showing[i]}
			defer typing.stop()
		}
		for i, pr := range prs {
			if err := pr.asked(); err != nil {
				return err
			}
			if pr.name != news[i].Name {
				return pr.main.failed(fmt.Errorf("it asks about %q, not %q", pr.name, news[i].Name))
			}
		}
		for i, pr := range prs {
			if err := pr.admit(); err != nil {
				return err
			}
			want, err := groupOf(ctx, hubs[i])
			if err != nil {
				return err
			}
			if err := isInGroup(ctx, news[i], want); err != nil {
				return err
			}
		}
		return nil
	})
}

// keepDoorOpen has hub let new devices in until stop: it begins again when
// the code is over.
func keepDoorOpen(ctx context.Context, hub *Device) (stop func(), err error) {
	ctx, cancel := context.WithCancel(ctx)
	t, _, err := showPair(ctx, hub, byMainLink)
	if err != nil {
		cancel()
		return nil, err
	}
	done := make(chan struct{})
	go func() {
		defer close(done)
		for t != nil {
			select {
			case <-ctx.Done():
				t.stop()
				return
			case <-t.done:
				t.stop()
				t, _, _ = showPair(ctx, hub, byMainLink)
			}
		}
	}()
	return func() { cancel(); <-done }, nil
}

// others are the IDs of the devices that d lists beside itself. One that is in
// the group and never said a word in it has no name there.
func others(ctx context.Context, d *Device) ([]string, error) {
	out, err := Run(ctx, d, "cbb status", "")
	if err != nil {
		return nil, err
	}
	var ids []string
	for l := range strings.Lines(out) {
		fs := strings.Fields(l)
		if len(fs) > 0 && deviceIDRE.MatchString(fs[len(fs)-1]) && !strings.Contains(l, "(this device)") {
			ids = append(ids, fs[len(fs)-1])
		}
	}
	return ids, nil
}
