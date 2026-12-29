// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"regexp"
	"strings"
	"sync"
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
			pr, err := startPairing(ctx, g.main, d, c.way)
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
			want, err := groupOf(ctx, g.main)
			if err != nil {
				return err
			}
			if err := isInGroup(ctx, d, want); err != nil {
				return err
			}
			if err := setMode(ctx, d, "shared"); err != nil {
				return err
			}
			if err := syncs(ctx, g, g.main, d, "to a device that joined by "+c.name, timeout); err != nil {
				return err
			}
			return syncs(ctx, g, d, g.main, "from a device that joined by "+c.name, timeout)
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
	r.Case(p+"wrong-digits", func() error { return wrongDigits(ctx, g.main, a) })
	r.Case(p+"not-digits", func() error {
		for _, typed := range []string{"00000000", "1234", "abcdefgh"} {
			if err := errorShown(ctx, g.main, errorCase{cmd: "cbb pair -code", stdin: typed + "\n", want: []string{"not the digits of a new device"}}); err != nil {
				return err
			}
		}
		return errorShown(ctx, a, errorCase{cmd: "cbb pair -code", stdin: "12345678\n", want: []string{"not a code of CBB"}})
	})
	r.Case(p+"no", func() error {
		pr, err := startPairing(ctx, g.main, a, byDigits)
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
		return notLetIn(ctx, g.main, a)
	})
	r.Case("fleet/G6-another-code", func() error {
		// Another cbb pair on the main device ends the joining before it.
		first, old, err := showPair(ctx, g.main, byMainLink)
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
		pr, err := startPairing(ctx, g.main, a, byDigits)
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
		return errors.Join(notLetIn(ctx, g.main, b), notLetIn(ctx, g.main, a))
	})
	r.Case(p+"code-once", func() error {
		// b types the code with which a is in, and then the main device
		// lets b in by b's own: it asked nothing in between.
		pr, err := startPairing(ctx, g.main, a, byMainLink)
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
		if err := notLetIn(ctx, g.main, b); err != nil {
			return err
		}
		second.stop()
		_, err = pairOne(ctx, g.main, b)
		return err
	})
	r.Case("fleet/G9-not-main", func() error {
		want := []string{notAdmin}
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
func wrongDigits(ctx context.Context, main, d *Device) error {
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
	typing, err := typeCode(ctx, main, dead)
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
	return notLetIn(ctx, main, d)
}

// notLetIn checks that d is in no group and main does not list it.
func notLetIn(ctx context.Context, main, d *Device) error {
	if err := inNoGroup(ctx, d); err != nil {
		return err
	}
	if row, err := statusRow(ctx, main, d.Name); err == nil {
		return fmt.Errorf("%s lists %s, which did not join: %s", main.Name, d.Name, row)
	}
	return nil
}

// lateCodes (G5): five minutes after they were shown no code lets a device in:
// both devices say so, and new ones work. A new device that has a code of the
// main device which is over, or used, does not look for it without an end.
func lateCodes(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/G5-late/"
	var main, d, late *Device
	var window, showing *talk
	var link, digits string
	shown := time.Now()
	if r.Do(p+"codes", func() error {
		ds, err := f.AddN(ctx, 3)
		if err != nil {
			return err
		}
		main, d, late = ds[0], ds[1], ds[2]
		if _, err := Run(ctx, main, "cbb new -yes -keys-in-file", ""); err != nil {
			return err
		}
		shown = time.Now()
		if window, link, err = showPair(ctx, main, byMainLink); err != nil {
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
		typing, err := typeCode(ctx, main, digits)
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
		return notLetIn(ctx, main, late)
	})
	r.Case(p+"looks-no-longer", func() error {
		// Whatever is wrong with the code, the new device hears the same: from
		// the network it cannot tell why nobody answers.
		ds, err := f.AddN(ctx, 3)
		if err != nil {
			return err
		}
		if deadLinks["used"], err = pairBy(ctx, main, ds[0], byMainLink); err != nil {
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

// asksOrNotRE is either end of a try with digits, on the main device.
var asksOrNotRE = regexp.MustCompile(asksRE.String() + `|` + notThoseRE.String())

// tried waits for what became of the digits typed on the main device: it asks
// about the new device, or both devices say that the digits were wrong.
func (p *pairing) tried() (asks bool, err error) {
	m, err := p.main.see(asksOrNotRE, joinTime, p.new)
	if err != nil {
		return false, err
	}
	if m[1] != "" {
		p.name = m[1]
		return true, nil
	}
	_, err = p.new.see(otherTypedRE, joinTime)
	return false, err
}

// again has the person at the new device ask for other digits, which the main
// device takes: with those it asks about the new device.
func (p *pairing) again() error {
	if _, err := p.main.see(typesRE, joinTime); err != nil {
		return err
	}
	if m := p.new.next(digitsRE); m != nil {
		return p.new.failed(errors.New("it showed other digits before its person asked for them"))
	}
	if err := p.new.say(""); err != nil {
		return err
	}
	fresh, err := byDigits.showCode(p.new)
	if err != nil {
		return err
	}
	if err := p.main.say(fresh); err != nil {
		return err
	}
	return p.asked()
}

// twoAtOnce (G7): two devices join by digits at the same time on one network,
// in two groups and in one. A main device tries its digits on every new device
// it finds, and a new device takes one try, so digits may be used up by the
// other joining: then both devices say so, and new digits work.
func twoAtOnce(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/G7-two-at-once/"
	var mains, news [2]*Device
	var late *Device
	if r.Do(p+"groups", func() error {
		ds, err := f.AddN(ctx, 5)
		if err != nil {
			return err
		}
		mains, news, late = [2]*Device(ds[:2]), [2]*Device(ds[2:4]), ds[4]
		for _, h := range mains {
			if _, err := Run(ctx, h, "cbb new -yes -keys-in-file", ""); err != nil {
				return err
			}
		}
		return nil
	}) != nil {
		return
	}
	r.Case(p+"each-to-its-own", func() error { return twoGroupsAtOnce(ctx, mains, news) })
	r.Case(p+"one-main-device", func() error { return oneOfTwo(ctx, f, mains[0], late) })
}

// twoGroupsAtOnce: each of mains lets one of news in at the same time. At least
// one of them joins by its first digits, the other one by those or by new
// ones, and none is ever in the other group.
func twoGroupsAtOnce(ctx context.Context, mains, news [2]*Device) error {
	// Both show their digits before a main device looks for any.
	var prs [2]*pairing
	for i, d := range news {
		showing, digits, err := showPair(ctx, d, byDigits)
		if err != nil {
			return err
		}
		defer showing.stop()
		prs[i] = &pairing{new: showing, code: digits}
	}
	var errs [2]error
	var wg sync.WaitGroup
	for i, h := range mains {
		wg.Go(func() { prs[i].main, errs[i] = typeCode(ctx, h, prs[i].code) })
	}
	wg.Wait()
	for _, pr := range prs {
		if pr.main != nil {
			defer pr.main.stop()
		}
	}
	if err := errors.Join(errs[:]...); err != nil {
		return err
	}
	var asks [2]bool
	for i, pr := range prs {
		wg.Go(func() { asks[i], errs[i] = pr.tried() })
	}
	wg.Wait()
	if err := errors.Join(errs[:]...); err != nil {
		return err
	}
	if !asks[0] && !asks[1] {
		return errors.New("both main devices say that the digits were wrong: neither device joins at the first try")
	}
	for i, pr := range prs {
		if !asks[i] {
			if err := pr.again(); err != nil {
				return fmt.Errorf("with new digits: %w", err)
			}
		}
		if pr.name != news[i].Name {
			return pr.main.failed(fmt.Errorf("it asks about %q, not %q", pr.name, news[i].Name))
		}
	}
	for _, pr := range prs {
		if err := pr.admit(); err != nil {
			return err
		}
	}
	for i, d := range news {
		want, err := groupOf(ctx, mains[i])
		if err != nil {
			return err
		}
		if err := isInGroup(ctx, d, want); err != nil {
			return err
		}
		if row, err := statusRow(ctx, mains[1-i], d.Name); err == nil {
			return fmt.Errorf("%s lists %s, which joined the other group: %s", mains[1-i].Name, d.Name, row)
		}
	}
	return nil
}

// oneOfTwo: two new devices show their digits to one main device. The one
// whose digits are typed joins by them. When the main device tried them on the
// other one first, that one says so at once, and joins by new ones.
func oneOfTwo(ctx context.Context, f *Fleet, main, first *Device) error {
	second, err := f.Add(ctx)
	if err != nil {
		return err
	}
	pr := &pairing{}
	if pr.new, pr.code, err = showPair(ctx, first, byDigits); err != nil {
		return err
	}
	defer pr.new.stop()
	other := &pairing{}
	if other.new, other.code, err = showPair(ctx, second, byDigits); err != nil {
		return err
	}
	defer other.new.stop()
	if pr.main, err = typeCode(ctx, main, pr.code); err != nil {
		return err
	}
	defer pr.main.stop()
	asks, err := pr.tried()
	if err != nil {
		return err
	}
	if !asks {
		return pr.main.failed(fmt.Errorf("it says that the digits of %s are wrong", first.Name))
	}
	if pr.name != first.Name {
		return pr.main.failed(fmt.Errorf("it asks about %q, not %q", pr.name, first.Name))
	}
	if err := pr.admit(); err != nil {
		return err
	}
	// The main device asked once its digits had their turn everywhere before.
	lost := other.new.next(otherTypedRE) != nil
	if other.main, err = typeCode(ctx, main, other.code); err != nil {
		return err
	}
	defer other.main.stop()
	if lost {
		if _, err := other.main.see(notThoseRE, joinTime, other.new); err != nil {
			return err
		}
		err = other.again()
	} else if asks, err = other.tried(); err == nil && !asks {
		err = other.new.failed(errors.New("its digits were used up, and it said nothing of it before they were typed"))
	}
	if err != nil {
		return err
	}
	if other.name != second.Name {
		return other.main.failed(fmt.Errorf("it asks about %q, not %q", other.name, second.Name))
	}
	if err := other.admit(); err != nil {
		return err
	}
	want, err := groupOf(ctx, main)
	if err != nil {
		return err
	}
	return errors.Join(isInGroup(ctx, first, want), isInGroup(ctx, second, want))
}

// keepDoorOpen has main let new devices in until stop: it begins again when
// the code is over.
func keepDoorOpen(ctx context.Context, main *Device) (stop func(), err error) {
	ctx, cancel := context.WithCancel(ctx)
	t, _, err := showPair(ctx, main, byMainLink)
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
				t, _, _ = showPair(ctx, main, byMainLink)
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
