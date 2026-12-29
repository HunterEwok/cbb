// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"encoding/base64"
	"errors"
	"fmt"
	"regexp"
	"slices"
	"strings"
	"time"
)

// place is what a device announces by mDNS, as the forge's browser found it.
type place struct {
	name, port, addr string
	txt              []string
}

var (
	placeNameRE = regexp.MustCompile(`^[0-9a-f]{16}$`)
	marksRE     = regexp.MustCompile(`^m=([A-Za-z0-9_-]{64})$`)
)

// startBrowser starts the forge's mDNS browser on the network net.
func startBrowser(ctx context.Context, f *Fleet, net string) (*Device, error) {
	return forgeServer(ctx, f, net, "-addr /tmp/mdns mdns-browse")
}

// places is what the browser finds now.
func places(ctx context.Context, browser *Device) ([]place, error) {
	out, err := Run(ctx, browser, "cat /tmp/mdns/places 2>/dev/null || true", "")
	if err != nil {
		return nil, err
	}
	var ps []place
	for l := range strings.Lines(out) {
		if fs := strings.Fields(l); len(fs) >= 3 {
			ps = append(ps, place{name: fs[0], port: fs[1], addr: fs[2], txt: fs[3:]})
		}
	}
	return ps, nil
}

// placeOf waits until the browser finds d, once.
func placeOf(ctx context.Context, browser, d *Device, timeout time.Duration) (place, error) {
	ip, err := fleetIP(ctx, d)
	if err != nil {
		return place{}, err
	}
	var at place
	err = eventually(ctx, timeout, func() error {
		ps, err := places(ctx, browser)
		if err != nil {
			return err
		}
		of := slices.DeleteFunc(slices.Clone(ps), func(p place) bool { return p.addr != ip })
		if len(of) != 1 {
			return fmt.Errorf("the browser finds %s at %s %d times, not once: %v", d.Name, ip, len(of), ps)
		}
		at = of[0]
		return nil
	})
	return at, err
}

// marks is the text of the marks in the place's TXT record, when the place has
// the form that docs/bus.md gives it and nothing more.
func (p place) marks() (string, error) {
	if !placeNameRE.MatchString(p.name) || p.port != "8764" {
		return "", fmt.Errorf("a place that is not 8 bytes in hex and the port 8764: %v", p)
	}
	if len(p.txt) != 2 || !slices.Contains(p.txt, "v=3") {
		return "", fmt.Errorf("the TXT record is not v=3 and the marks: %q", p.txt)
	}
	for _, t := range p.txt {
		if m := marksRE.FindStringSubmatch(t); m != nil {
			return m[1], nil
		}
	}
	return "", fmt.Errorf("the TXT record has no marks: %q", p.txt)
}

// each are the three marks of the text.
func each(marks string) ([]string, error) {
	b, err := base64.RawURLEncoding.DecodeString(marks)
	if err != nil || len(b) != 48 {
		return nil, fmt.Errorf("%q is not three marks of 16 bytes in base64", marks)
	}
	return []string{string(b[:16]), string(b[16:32]), string(b[32:])}, nil
}

// announceAs announces a place with the forge for secs seconds and returns the
// devices of ds that connected to it.
func announceAs(ctx context.Context, from *Device, p place, secs int, ds []*Device) ([]*Device, error) {
	out, err := RunFor(ctx, from, fmt.Sprintf("cbbbench-forge mdns:%d:%s:%s:%s", secs, p.name, p.port, strings.Join(p.txt, ",")), "", time.Duration(secs+20)*time.Second)
	if err != nil {
		return nil, err
	}
	var dialed []*Device
	for _, d := range ds {
		ip, err := fleetIP(ctx, d)
		if err != nil {
			return nil, err
		}
		if strings.Contains(out, "dialed from "+ip+"\n") {
			dialed = append(dialed, d)
		}
	}
	return dialed, nil
}

// mdnsRecords (D17, D3): what each device announces, and which places the
// devices connect to. The forge browses beside them and announces places of its
// own. A place that has only copied marks gets no connection, since a mark is
// bound to the name and the port; one that repeats a device whole gets one, and
// the device it repeats is met again all the same.
func mdnsRecords(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D17-mdns/"
	g := fleetGroup(ctx, r, f, "fleet/D17-mdns", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	var browser *Device
	if r.Do(p+"browser", func() error {
		var err error
		browser, err = startBrowser(ctx, f, f.net)
		return err
	}) != nil {
		return
	}
	a, b := g.members[1], g.members[2]
	var ofA place
	if r.Do("fleet/D17-txt", func() error {
		// No mark is on two devices: by one that is, a stranger would see that
		// they belong together.
		seen := map[string]string{}
		for _, d := range g.members {
			at, err := placeOf(ctx, browser, d, 20*time.Second)
			if err != nil {
				return err
			}
			text, err := at.marks()
			if err != nil {
				return fmt.Errorf("%s: %w", d.Name, err)
			}
			marks, err := each(text)
			if err != nil {
				return err
			}
			for _, m := range marks {
				if of, ok := seen[m]; ok {
					return fmt.Errorf("%s and %s announce the same mark: %q", of, d.Name, text)
				}
				seen[m] = d.Name
			}
			if d == a {
				ofA = at
			}
		}
		return nil
	}) != nil {
		return
	}
	// From here on nobody has the name ofA, and its marks are still in time: the
	// place copied to another port is the only one of that name.
	r.Case("fleet/D17-goodbye-and-announce", func() error { return goodbye(ctx, browser, a) })
	marks, err := ofA.marks()
	if err != nil {
		r.Case(p+"marks", func() error { return err })
		return
	}
	for _, c := range []struct {
		name string
		at   place
	}{
		{"D3-copied-marks", place{name: "0123456789abcdef", port: "8790", txt: []string{"v=3", "m=" + marks}}},
		{"D3-copied-to-a-port", place{name: ofA.name, port: "8790", txt: []string{"v=3", "m=" + marks}}},
		{"D3-other-group", place{name: "0123456789abcde0", port: "8790", txt: []string{"v=3", "m=" + strings.Repeat("cbbB", 16)}}},
		{"D3-no-marks", place{name: "0123456789abcde1", port: "8790", txt: []string{"v=3"}}},
		{"D3-joins", place{name: "0123456789abcde2", port: "8790", txt: []string{"v=3", "j=1"}}},
	} {
		r.Case("fleet/"+c.name, func() error {
			dialed, err := announceAs(ctx, browser, c.at, 15, g.members)
			if err == nil && len(dialed) > 0 {
				err = fmt.Errorf("%s connected to a place that announces %v", dialed[0].Name, c.at)
			}
			return err
		})
	}
	r.Case("fleet/D3-joins-dialed", func() error {
		// While the main device looks for the digits that somebody typed there,
		// it alone connects to a place that says it joins.
		t, err := typeCode(ctx, g.main, "12345674")
		if err != nil {
			return err
		}
		defer t.stop()
		at := place{name: "0123456789abcde3", port: "8790", txt: []string{"v=3", "j=1"}}
		dialed, err := announceAs(ctx, browser, at, 15, g.members)
		if err == nil && (len(dialed) != 1 || dialed[0] != g.main) {
			err = t.failed(fmt.Errorf("%d devices connected to a place that joins, not only the main one", len(dialed)))
		}
		return err
	})
	r.Case("fleet/D3-repeated", func() error { return repeated(ctx, g, browser, a, b, timeout) })
}

// goodbye: a stopped service says goodbye, so its place goes at once and not
// when its time to live runs out; started again, it announces itself under a
// new name.
func goodbye(ctx context.Context, browser, d *Device) error {
	old, err := placeOf(ctx, browser, d, 20*time.Second)
	if err != nil {
		return err
	}
	// The container's loop, held until then, starts the service again.
	if _, err := docker(ctx, "kill", "-s", "STOP", d.Container); err != nil {
		return err
	}
	goOn := func() error {
		_, err := docker(context.WithoutCancel(ctx), "kill", "-s", "CONT", d.Container)
		return err
	}
	if err := signalService(ctx, d, "TERM"); err != nil {
		return errors.Join(err, goOn())
	}
	err = eventually(ctx, 5*time.Second, func() error {
		ps, err := places(ctx, browser)
		if err == nil && slices.ContainsFunc(ps, func(p place) bool { return p.name == old.name }) {
			err = fmt.Errorf("the browser did not lose %s when its service stopped", d.Name)
		}
		return err
	})
	if err := errors.Join(err, goOn()); err != nil {
		return err
	}
	fresh, err := placeOf(ctx, browser, d, 20*time.Second)
	if err == nil && fresh.name == old.name {
		err = fmt.Errorf("%s announces itself under the name of before the restart: %s", d.Name, old.name)
	}
	return err
}

// repeated: while a is away, a stranger repeats a's announcement as it was, with
// its own address. The marks fit, so b connects, hears nothing that proves the
// group, and meets a again when a is back.
func repeated(ctx context.Context, g *benchGroup, browser, a, b *Device, timeout time.Duration) error {
	at, err := placeOf(ctx, browser, a, 20*time.Second)
	if err != nil {
		return err
	}
	if _, err := docker(ctx, "pause", a.Container); err != nil {
		return err
	}
	back := func() error {
		_, err := docker(context.WithoutCancel(ctx), "unpause", a.Container)
		return err
	}
	// b holds its connection to a for up to 15 seconds of silence, and connects
	// to the place again a second later.
	dialed, err := announceAs(ctx, browser, at, 40, []*Device{b})
	if err := errors.Join(err, back()); err != nil {
		return err
	}
	if len(dialed) == 0 {
		return fmt.Errorf("%s did not connect to a place whose marks fit its group, so the cases before prove nothing", b.Name)
	}
	if err := syncs(ctx, g, a, b, "after its announcement was repeated", 2*timeout); err != nil {
		return err
	}
	return syncs(ctx, g, b, a, "to the one whose announcement was repeated", timeout)
}
