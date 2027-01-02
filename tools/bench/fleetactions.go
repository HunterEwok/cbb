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

// actionRefused runs cbb action -on target name on from, which must fail
// with reason.
func actionRefused(ctx context.Context, from, target *Device, name, reason string) error {
	out, err := Run(ctx, from, "cbb action -on "+target.Name+" "+name, "")
	var re *RunError
	switch {
	case err == nil:
		return fmt.Errorf("%s ran %s on %s, which should be refused: %s", from.Name, name, target.Name, firstLine(out))
	case !errors.As(err, &re):
		return err
	case !strings.Contains(re.Output, reason):
		return fmt.Errorf("refused with %q, not %q", strings.TrimSpace(re.Output), reason)
	}
	return nil
}

// The presets that cbb action lists, of which the restart needs no right of the system.
var presets = []string{"lock", "sleep", "reboot", "shutdown", "cancel-shutdown", "restart", "keyboard-layout"}

// The rule that lets the service do the presets that are on.
const polkitRule = "/etc/polkit-1/rules.d/60-cbb.rules"

// allowsAll tells whether the group may do everything on d, or nothing at all: every
// quick action, with the polkit rule for it, and remote paste with Enter and the
// consoles.
func allowsAll(ctx context.Context, d *Device, all bool) error {
	out, err := Run(ctx, d, "cbb action", "")
	if err != nil {
		return err
	}
	is := map[string]bool{}
	for l := range strings.Lines(out) {
		if name, how, ok := strings.Cut(strings.TrimSpace(l), " "); ok {
			is[name] = strings.HasPrefix(strings.TrimSpace(how), "on, ")
		}
	}
	for _, a := range presets {
		if on, listed := is[a]; !listed || on != all {
			return fmt.Errorf("cbb action on %s does not list %s as on=%v: %q", d.Name, a, all, out)
		}
	}
	paste := "Remote paste is off"
	if all {
		paste = "Remote paste is on: the group's devices may paste here, press Enter, and reach text consoles."
	}
	if err := succeeds(ctx, d, "cbb paste-receive", "", paste); err != nil {
		return err
	}
	rule, _ := Run(ctx, d, "cat "+polkitRule+" 2>/dev/null", "")
	if got := strings.Contains(rule, "org.freedesktop.login1.reboot"); got != all {
		return fmt.Errorf("the polkit rule on %s allows a reboot: %v, and the actions are on: %v", d.Name, got, all)
	}
	return nil
}

// allOn (Q1, W1): a device that joins allows the group everything and goes over the
// internet; each is turned off on the device itself, and stays off when the service
// starts anew, as after an update. A leave turns remote paste and the actions off, and
// the next joining turns everything on.
func allOn(ctx context.Context, r *Report, f *Fleet, main *Device) {
	var d *Device
	joins := func() error {
		if _, err := pairBy(ctx, main, d, byDigits); err != nil {
			return err
		}
		return errors.Join(allowsAll(ctx, d, true), succeeds(ctx, d, "cbb global", "", "Sync over the internet: on"))
	}
	if r.Do("fleet/Q1-on-after-joining", func() (err error) {
		if d, err = f.Add(ctx); err != nil {
			return err
		}
		return joins()
	}) != nil {
		return
	}
	internetOff := func() error { return succeeds(ctx, d, "cbb global", "", "Sync over the internet: off") }
	r.Case("fleet/Q1-off-here", func() error {
		if err := succeeds(ctx, d, "cbb action disable restart", "", "restart: off"); err != nil {
			return err
		}
		if err := actionRefused(ctx, main, d, "restart", "sudo cbb action enable"); err != nil {
			return err
		}
		for _, cmd := range []string{"cbb action off", "cbb paste-receive off", "cbb global off"} {
			if _, err := RunFor(ctx, d, cmd, "", time.Minute); err != nil {
				return err
			}
		}
		if err := errors.Join(allowsAll(ctx, d, false), internetOff()); err != nil {
			return err
		}
		return errorShown(ctx, main, errorCase{cmd: "cbb paste -on " + d.Name, stdin: "cbb-bench", want: []string{"Remote paste is off on that device"}})
	})
	r.Case("fleet/Q1-off-stays", func() error {
		if err := errors.Join(f.stop(ctx, d), f.start(ctx, d)); err != nil {
			return err
		}
		return errors.Join(allowsAll(ctx, d, false), internetOff())
	})
	r.Case("fleet/Q1-leave", func() error {
		for _, cmd := range []string{"cbb action enable restart -yes", "cbb paste-receive on -enter", "cbb leave -yes"} {
			if _, err := RunFor(ctx, d, cmd, "", time.Minute); err != nil {
				return err
			}
		}
		// cbb says them only in a group.
		out, err := Run(ctx, d, "cd /var/lib/cbb && cat actions.json && { [ ! -e paste-receive ] || cat paste-receive; }", "")
		if err == nil && strings.Contains(strings.ReplaceAll(out, " ", ""), `"on":true`) {
			err = fmt.Errorf("remote paste or an action of %s is on after it left: %q", d.Name, out)
		}
		return err
	})
	r.Case("fleet/Q1-joins-again", joins)
}

// quickActions (Q1, Q2, Q4, Q5, Q6, Q7): the quick actions that are on once a device
// joins, and the group's devices run on it, the restart of the service among them; the
// others need a session or a real system (Q3) and run on the real devices.
func quickActions(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Q6-actions/"
	g := fleetGroup(ctx, r, f, "fleet/Q6-actions", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	root, m, t := g.members[0], g.members[1], g.members[2]
	if r.Do(p+"off", func() error {
		_, err := Run(ctx, m, "cbb action off", "")
		_, other := Run(ctx, t, "cbb action off", "")
		return errors.Join(err, other)
	}) != nil {
		return
	}
	r.Case(p+"off-says-how", func() error {
		return actionRefused(ctx, root, t, "lock", "sudo cbb action enable")
	})
	// Q2: enabling writes the polkit rule for what is on, disabling takes
	// it back.
	r.Case("fleet/Q2-polkit", func() error {
		if err := succeeds(ctx, t, "cbb action enable reboot -yes", "", "reboot: on"); err != nil {
			return err
		}
		if err := succeeds(ctx, t, "cat "+polkitRule, "", "org.freedesktop.login1.reboot"); err != nil {
			return err
		}
		if err := succeeds(ctx, t, "cbb action disable reboot", "", "reboot: off"); err != nil {
			return err
		}
		out, _ := Run(ctx, t, "cat "+polkitRule+" 2>/dev/null", "")
		if strings.Contains(out, "login1.reboot") {
			return fmt.Errorf("the polkit rule still allows reboot: %q", out)
		}
		return nil
	})
	// Q4: whoever sends commands reboots a device and shuts it down; that the keys
	// of these containers are in files changes nothing. A container has no system to
	// reboot: the device tries, and its log of the actions says what was missing.
	r.Case("fleet/Q4-file-keys", func() error {
		defer func() { _, _ = Run(ctx, m, "cbb action off", "") }()
		for a, by := range map[string]*Device{"reboot": root, "shutdown": t} {
			if err := succeeds(ctx, m, "cbb action enable "+a+" -yes", "", a+": on, for every device of the group"); err != nil {
				return err
			}
			if err := actionRefused(ctx, by, m, a, "did not do it"); err != nil {
				return err
			}
			if err := succeeds(ctx, m, "cat /var/lib/cbb/actions-log.json", "", "so CBB cannot "+a+" it"); err != nil {
				return err
			}
		}
		return nil
	})
	// restarts runs the action restart, which is on, on the device on, and waits
	// until both have each other again: the service restarts a moment after its
	// answer went out, and until then nothing else reaches it.
	restarts := func(by, on *Device) error {
		before, err := servicePID(ctx, on)
		if err != nil {
			return err
		}
		if err := succeeds(ctx, by, "cbb action -on "+on.Name+" restart", "", "ran restart"); err != nil {
			return err
		}
		if err := eventually(ctx, timeout, func() error {
			now, err := servicePID(ctx, on)
			if err == nil && now == before {
				err = fmt.Errorf("%s's service has not restarted", on.Name)
			}
			return err
		}); err != nil {
			return err
		}
		return eventually(ctx, timeout, func() error { return syncs(ctx, g, by, on, "after a restart", timeout) })
	}
	// allowed switches the action restart on, and has by run it.
	allowed := func(by, on *Device) error {
		if err := succeeds(ctx, on, "cbb action enable restart -yes", "", "restart: on, for every device of the group"); err != nil {
			return err
		}
		// Each has the other again after the restart before.
		if err := syncs(ctx, g, by, on, "before a restart", timeout); err != nil {
			return err
		}
		return restarts(by, on)
	}
	// Q6: the restart runs, and the device is back in the group. Any
	// device of the group may ask for it.
	r.Case(p+"restart-runs", func() error { return allowed(m, t) })
	r.Case(p+"any-device", func() error { return allowed(t, m) })
	// Q5: an action of the user's own takes a full path and runs in the
	// user's session, which a container has not.
	fails(ctx, r, "fleet/Q5-relative-path", t, errorCase{cmd: "cbb action add mine -yes -- bin/true", want: []string{"full path"}})
	r.Case("fleet/Q5-no-session", func() error {
		if err := succeeds(ctx, t, "cbb action add mine -yes -- /bin/true", "", "mine: on"); err != nil {
			return err
		}
		defer func() { _, _ = Run(ctx, t, "cbb action remove mine", "") }()
		return actionRefused(ctx, root, t, "mine", "Nobody is signed in at that computer")
	})
	// Q7: off from afar, on one device and on all; only the device's user
	// turns them on again.
	r.Case("fleet/Q7-off-one", func() error {
		if _, err := Run(ctx, m, "cbb action off -on "+t.Name, ""); err != nil {
			return err
		}
		if err := eventually(ctx, timeout, func() error {
			return actionRefused(ctx, root, t, "restart", "off")
		}); err != nil {
			return err
		}
		return succeeds(ctx, t, "cbb action enable restart -yes", "", "restart: on")
	})
	r.Case("fleet/Q7-off-all", func() error {
		if err := succeeds(ctx, m, "cbb action enable restart -yes", "", "restart: on"); err != nil {
			return err
		}
		if _, err := Run(ctx, root, "cbb action off -all", ""); err != nil {
			return err
		}
		for _, d := range []*Device{t, m} {
			if err := eventually(ctx, timeout, func() error {
				return succeeds(ctx, d, "cbb action", "", "restart          off")
			}); err != nil {
				return err
			}
		}
		return nil
	})
	r.Case(p+"stopped-target", func() error {
		if err := f.stop(ctx, m); err != nil {
			return err
		}
		if err := actionRefused(ctx, t, m, "restart", "not connected"); err != nil {
			return err
		}
		return f.start(ctx, m)
	})
	// A removed device that does not know of it runs nothing.
	r.Case(p+"removed-refused", func() error {
		if err := succeeds(ctx, t, "cbb action enable restart -yes", "", "restart: on"); err != nil {
			return err
		}
		if err := cut(ctx, root, m); err != nil {
			return err
		}
		defer func() { _ = heal(ctx, root, m) }()
		if _, err := Run(ctx, root, "cbb remove "+m.Name, ""); err != nil {
			return err
		}
		if err := listsAs(ctx, []*Device{t}, m.Name, "", true, timeout); err != nil {
			return err
		}
		if err := isInGroup(ctx, m, g.tag); err != nil {
			return fmt.Errorf("it heard of the removal, so this proves nothing: %w", err)
		}
		before, err := servicePID(ctx, t)
		if err != nil {
			return err
		}
		if _, err := Run(ctx, m, "cbb action -on "+t.Name+" restart", ""); err == nil {
			return errors.New("a removed device ran an action")
		}
		now, err := servicePID(ctx, t)
		if err == nil && now != before {
			err = fmt.Errorf("a removed device restarted the service of %s", t.Name)
		}
		return err
	})
	allOn(ctx, r, f, root)
}
