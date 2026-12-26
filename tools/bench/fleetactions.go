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

// quickActions (Q1, Q2, Q4, Q5, Q6, Q7): the quick actions a device's user
// turns on and the group's devices run on it, the restart of the service
// among them; the others need a session or a real system (Q3) and run on
// the real devices.
func quickActions(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Q6-actions/"
	g := fleetGroup(ctx, r, f, "fleet/Q6-actions", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	root, m, t := g.members[0], g.members[1], g.members[2]
	r.Case("fleet/Q1-all-off", func() error {
		out, err := Run(ctx, t, "cbb action", "")
		if err != nil {
			return err
		}
		for _, a := range []string{"lock", "sleep", "reboot", "shutdown", "cancel-shutdown", "restart"} {
			found := false
			for _, l := range strings.Split(out, "\n") {
				if f := strings.Fields(l); len(f) == 2 && f[0] == a && f[1] == "off" {
					found = true
				}
			}
			if !found {
				return fmt.Errorf("cbb action does not list %s as off: %q", a, out)
			}
		}
		return nil
	})
	r.Case(p+"off-says-how", func() error {
		return actionRefused(ctx, root, t, "lock", "sudo cbb action enable")
	})
	// Q2: enabling writes the polkit rule for what is on, disabling takes
	// it back.
	const rule = "/etc/polkit-1/rules.d/60-cbb.rules"
	r.Case("fleet/Q2-polkit", func() error {
		if err := succeeds(ctx, t, "cbb action enable reboot -yes", "", "reboot: on"); err != nil {
			return err
		}
		if err := succeeds(ctx, t, "cat "+rule, "", "org.freedesktop.login1.reboot"); err != nil {
			return err
		}
		if err := succeeds(ctx, t, "cbb action disable reboot", "", "reboot: off"); err != nil {
			return err
		}
		out, _ := Run(ctx, t, "cat "+rule+" 2>/dev/null", "")
		if strings.Contains(out, "login1.reboot") {
			return fmt.Errorf("the polkit rule still allows reboot: %q", out)
		}
		return nil
	})
	// Q4: reboot only for keys in hardware unless -any-key; -by limits whose.
	r.Case("fleet/Q4-file-keys", func() error {
		if err := succeeds(ctx, t, "cbb action enable reboot -yes", "", "keys in hardware only"); err != nil {
			return err
		}
		defer func() { _, _ = Run(ctx, t, "cbb action disable reboot", "") }()
		return actionRefused(ctx, root, t, "reboot", "whose keys are in hardware")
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
	r.Case("fleet/Q4-by", func() error {
		if err := succeeds(ctx, t, "cbb action enable restart -yes -by root", "", "restart: on, for root"); err != nil {
			return err
		}
		if err := actionRefused(ctx, m, t, "restart", "only for other devices"); err != nil {
			return err
		}
		return restarts(root, t)
	})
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
	// Q6: the restart runs, and the device is back in the group. No device is
	// refused for what it is: only -by does that.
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
}
