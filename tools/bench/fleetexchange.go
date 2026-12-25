// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"strings"
	"time"
)

// What cbb says of what goes between the devices; keep these in step with
// member/src and its service.
const (
	holdsHidden = "the clipboard holds a hidden text"
	staysHere   = "the copy stayed on this device"
	useSend     = "cbb send"
	notOnline   = "not connected"
	syncOffTo   = "sync is off"
	overLimit   = "limit of 1 MiB"
	overThere   = "more than that device takes at once"
	overTheHub  = "on, through the hub"
	isTheHub    = "this computer is a hub of the group"
)

// send has from send what (files and folders) to the device to, and returns
// what cbb send says besides. It says "Delivered" only of what is whole on the
// other device.
func send(ctx context.Context, from, to *Device, what string, timeout time.Duration) (string, error) {
	out, err := RunFor(ctx, from, "cbb send -on "+to.Name+" "+what+" 2>&1", "", timeout)
	if err == nil && !strings.Contains(out, "Delivered to "+to.Name+".") {
		err = fmt.Errorf("cbb send on %s does not say that %s has it: %q", from.Name, to.Name, out)
	}
	return out, err
}

// savesNothing checks that cbb paste -o on d finds no files that were sent to it.
func savesNothing(ctx context.Context, d *Device) error {
	out, err := runOut(ctx, d, "rm -rf /tmp/none && mkdir /tmp/none && cbb paste -o /tmp/none; ls -A /tmp/none | sed 's/^/saved /'", time.Minute)
	if err != nil {
		return err
	}
	if strings.Contains(out, "saved ") {
		return fmt.Errorf("%s has files that were not for it: %q", d.Name, out)
	}
	return nil
}

// serverOn makes d the hub of the group g and turns sync over the internet on
// at every member: from then on each has a mailbox on d, and what finds no way
// between two of them goes over d.
func serverOn(ctx context.Context, g *benchGroup, d *Device) error {
	ip, err := fleetIP(ctx, d)
	if err != nil {
		return err
	}
	for _, m := range g.members {
		if _, err := RunFor(ctx, m, "cbb global on -yes -firewall no", "", time.Minute); err != nil {
			return err
		}
	}
	if _, err := RunFor(ctx, d, "cbb global hub -firewall no "+ip+":8765", "", time.Minute); err != nil {
		return err
	}
	for _, m := range g.members {
		if err := eventually(ctx, time.Minute, func() error {
			out, err := Run(ctx, m, "cbb status", "")
			if err == nil && !strings.Contains(out, overTheHub) && !strings.Contains(out, isTheHub) {
				err = fmt.Errorf("%s does not reach the hub: %q", m.Name, out)
			}
			return err
		}); err != nil {
			return err
		}
	}
	return nil
}

// asleep freezes d while act runs, as a phone that the system put to sleep: it
// answers nobody, and its programs are as they were when it wakes up.
func asleep(ctx context.Context, d *Device, act func() error) error {
	if _, err := docker(ctx, "pause", d.Container); err != nil {
		return err
	}
	err := act()
	if _, woke := docker(context.WithoutCancel(ctx), "unpause", d.Container); woke != nil {
		return woke
	}
	return err
}

// mailboxes (Y37 to Y41, T22): a group whose hub runs the server. It only
// helps: with it off two devices that see each other sync as before. What
// a sleeping device misses waits for it there, sealed, as long as the copy
// lives; two devices that do not see each other sync and send files through
// it; a command is too old after ten seconds; and a copy is sent once, so a
// device whose service started anew does not get those of before.
func mailboxes(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Y37-mailbox/"
	g := fleetGroup(ctx, r, f, "fleet/Y37-mailbox", 4)
	if g == nil || len(g.members) < 4 {
		return
	}
	root, hub, a, b := g.members[0], g.members[1], g.members[2], g.members[3]
	if r.Do(p+"server", func() error { return serverOn(ctx, g, hub) }) != nil {
		return
	}
	text := func(what string) string { return "cbb-bench " + g.run + " " + what }
	r.Case("fleet/Y37-asleep", func() error {
		last := text("the last while it slept")
		if err := asleep(ctx, b, func() error {
			for _, t := range []string{text("while it slept"), last} {
				if err := Copy(ctx, a, t); err != nil {
					return err
				}
				if err := arrives(ctx, root, t, timeout); err != nil {
					return err
				}
				time.Sleep(3 * time.Second)
			}
			// The server has them sealed.
			out, err := Run(ctx, hub, "grep -rl -- '"+last+"' /var/lib/cbb /run/cbb /tmp || true", "")
			if err == nil && strings.TrimSpace(out) != "" {
				err = fmt.Errorf("the copy is readable on the disk of the hub: %s", out)
			}
			return err
		}); err != nil {
			return err
		}
		return arrives(ctx, b, last, timeout)
	})
	r.Case("fleet/Y37-short-cut", func() error {
		// The connection is there still for both, and nothing gets through.
		others := []*Device{root, hub, a}
		for _, m := range others {
			if err := cut(ctx, m, b); err != nil {
				return err
			}
		}
		t := text("in a cut of three seconds")
		err := Copy(ctx, a, t)
		time.Sleep(3 * time.Second)
		if err := heal(ctx, g.members...); err != nil {
			return err
		}
		if err != nil {
			return err
		}
		for _, m := range []*Device{root, hub, b} {
			if err := arrives(ctx, m, t, time.Minute); err != nil {
				return err
			}
		}
		return nil
	})
	r.Case("fleet/Y38-no-way-between", func() error {
		if err := cut(ctx, a, b); err != nil {
			return err
		}
		defer func() { _ = heal(ctx, a, b) }()
		// The direct connection ends, and the two are online over the hub.
		time.Sleep(20 * time.Second)
		if err := online(ctx, a, b, true, time.Minute); err != nil {
			return err
		}
		if err := syncs(ctx, g, a, b, "over the hub", timeout); err != nil {
			return err
		}
		if err := syncs(ctx, g, b, a, "over the hub and back", timeout); err != nil {
			return err
		}
		sum, err := fileOn(ctx, a, "/tmp/over", 5)
		if err != nil {
			return err
		}
		if _, err := send(ctx, a, b, "/tmp/over", 3*time.Minute); err != nil {
			return err
		}
		got, err := pastedFile(ctx, b, time.Minute)
		if err == nil && got != sum {
			err = fmt.Errorf("%s has another file than %s sent over the hub", b.Name, a.Name)
		}
		return err
	})
	r.Case("fleet/Y39-started-anew", func() error {
		if err := online(ctx, a, b, true, time.Minute); err != nil {
			return err
		}
		t := text("before its service started anew")
		if err := asleep(ctx, b, func() error {
			if err := Copy(ctx, a, t); err != nil {
				return err
			}
			time.Sleep(5 * time.Second)
			return nil
		}); err != nil {
			return err
		}
		if err := arrives(ctx, b, t, timeout); err != nil {
			return err
		}
		if err := f.stop(ctx, b); err != nil {
			return err
		}
		t = text("while its service was away")
		if err := Copy(ctx, a, t); err != nil {
			return err
		}
		time.Sleep(5 * time.Second)
		if err := f.start(ctx, b); err != nil {
			return err
		}
		if err := notArrives(ctx, b, t, 20*time.Second); err != nil {
			return err
		}
		return syncs(ctx, g, a, b, "after its service started anew", time.Minute)
	})
	r.Case("fleet/Y40-lifetime", func() error {
		if err := succeeds(ctx, root, "cbb ttl 1m 5s", "", "A copy lives 1m in the group and a hidden text 5s"); err != nil {
			return err
		}
		if err := succeedsSoon(ctx, b, "cbb ttl", "a hidden text 5s", timeout); err != nil {
			return err
		}
		// late copies a text while b sleeps for a time, and returns whether b has
		// it in the end.
		late := func(what, flags string, sleeps time.Duration, want bool) error {
			if err := online(ctx, a, b, true, time.Minute); err != nil {
				return err
			}
			t := text(what)
			if err := asleep(ctx, b, func() error {
				_, err := Run(ctx, a, "cbb copy "+flags, t)
				time.Sleep(sleeps)
				return err
			}); err != nil {
				return err
			}
			if want {
				return arrives(ctx, b, t, timeout)
			}
			if err := notArrives(ctx, b, t, 20*time.Second); err != nil {
				return fmt.Errorf("%w after its lifetime", err)
			}
			return syncs(ctx, g, a, b, "after "+what, time.Minute)
		}
		if err := late("a hidden text past its 5 s", "-hidden", 10*time.Second, false); err != nil {
			return err
		}
		if err := late("a copy past its minute", "", 65*time.Second, false); err != nil {
			return err
		}
		if err := succeeds(ctx, root, "cbb ttl - 1m", "", "a hidden text 1m"); err != nil {
			return err
		}
		if err := succeedsSoon(ctx, a, "cbb ttl", "a hidden text 1m", timeout); err != nil {
			return err
		}
		return late("a hidden text within its minute", "-hidden", 10*time.Second, true)
	})
	r.Case("fleet/T22-late-command", func() error {
		if err := online(ctx, a, b, true, time.Minute); err != nil {
			return err
		}
		if _, err := Run(ctx, b, "tmux new-session -d -s cbb -x 120 -y 30 && tmux run-shell -b 'cbb paste-helper tmux >/tmp/cbb-helper.log 2>&1 || true' && cbb paste-receive on -console", ""); err != nil {
			return err
		}
		pane := func(t string) (bool, error) {
			out, err := Run(ctx, b, "tmux capture-pane -p -J -t cbb", "")
			return strings.Contains(out, t), err
		}
		if err := succeedsSoon(ctx, a, "sleep 1.2; echo "+shellQuote(text("in time"))+" | cbb paste -on "+b.Name, "Pasted on", timeout); err != nil {
			return err
		}
		t := text("too late")
		if err := asleep(ctx, b, func() error {
			start := time.Now()
			_, err := RunFor(ctx, a, "cbb paste -on "+b.Name, t, time.Minute)
			if err == nil {
				return fmt.Errorf("cbb paste -on says that %s, which slept, has the text", b.Name)
			}
			time.Sleep(time.Until(start.Add(15 * time.Second)))
			return nil
		}); err != nil {
			return err
		}
		time.Sleep(10 * time.Second)
		has, err := pane(t)
		if err == nil && has {
			err = fmt.Errorf("%s typed a text of more than 10 s ago", b.Name)
		}
		return err
	})
	r.Case("fleet/Y41-server-off", func() error {
		// The hub is a device like any other: without it the rest go on.
		if err := f.stop(ctx, hub); err != nil {
			return err
		}
		if err := syncs(ctx, g, a, b, "without the server", time.Minute); err != nil {
			return err
		}
		if err := f.start(ctx, hub); err != nil {
			return err
		}
		if err := syncs(ctx, g, a, hub, "to the hub that is back", time.Minute); err != nil {
			return err
		}
		t := text("asleep after the server came back")
		if err := asleep(ctx, b, func() error {
			err := Copy(ctx, a, t)
			time.Sleep(5 * time.Second)
			return err
		}); err != nil {
			return err
		}
		return arrives(ctx, b, t, timeout)
	})
}

// succeedsSoon is succeeds for what takes a moment to be so.
func succeedsSoon(ctx context.Context, d *Device, cmd, want string, timeout time.Duration) error {
	return eventually(ctx, timeout, func() error { return succeeds(ctx, d, cmd, "", want) })
}
