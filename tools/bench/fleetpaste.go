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

// tmuxPaste (T1, T2, T6, T7, T9, T10, T13, T14): remote paste into root's tmux on a fleet
// member, with the helper tmux starts from cbb's tmux.conf, and
// each refusal with its reason sent back to the admin.
func tmuxPaste(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/T2-tmux/"
	g := fleetGroup(ctx, r, f, "fleet/T2-tmux", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	admin, b, member := g.members[0], g.members[1], g.members[2]
	var id string
	if r.Do(p+"helper", func() error {
		var err error
		if id, err = deviceOf(ctx, b); err != nil {
			return err
		}
		// The line of cbb.conf that starts the helper.
		_, err = Run(ctx, b, "tmux new-session -d -s cbb -x 120 -y 30 && tmux run-shell -b 'cbb paste-helper tmux >/tmp/cbb-helper.log 2>&1 || true'", "")
		return err
	}) != nil {
		return
	}
	// paste sends text from the admin with the flags, at most one a second
	// as the receiver allows, and returns the refusal's message, "" if it
	// was pasted.
	last := time.Time{}
	paste := func(flags, text string) (string, error) {
		if wait := time.Until(last.Add(1100 * time.Millisecond)); wait > 0 {
			time.Sleep(wait)
		}
		defer func() { last = time.Now() }()
		out, err := Run(ctx, admin, "cbb paste -on "+id+" "+flags, text)
		var re *RunError
		if errors.As(err, &re) {
			return re.Output, nil
		}
		if err == nil && !strings.Contains(out, "Pasted on") {
			err = fmt.Errorf("cbb paste -on printed %q", firstLine(out))
		}
		return "", err
	}
	refused := func(flags, text, reason string) error {
		return eventually(ctx, timeout, func() error {
			msg, err := paste(flags, text)
			switch {
			case err != nil:
				return err
			case msg == "":
				return fmt.Errorf("pasted %q with %q, which should be refused: %s", text, flags, reason)
			case !strings.Contains(msg, reason):
				return fmt.Errorf("refused with %q, not %q", strings.TrimSpace(msg), reason)
			}
			return nil
		})
	}
	inPane := func(text string) error {
		return eventually(ctx, timeout, func() error {
			out, err := Run(ctx, b, "tmux capture-pane -p -J -t cbb", "")
			if err == nil && !strings.Contains(out, text) {
				err = fmt.Errorf("the pane does not show %q: %q", text, strings.TrimSpace(out))
			}
			return err
		})
	}
	text := "cbb-bench-" + g.run

	r.Case(p+"T1-off-here", func() error {
		if err := succeeds(ctx, b, "cbb paste-receive", "", "Remote paste is on"); err != nil {
			return err
		}
		if _, err := Run(ctx, b, "cbb paste-receive off", ""); err != nil {
			return err
		}
		return refused("", text, "Remote paste is off on that device")
	})
	// Root's tmux is held to the console's rule.
	r.Case(p+"T6-console-not-allowed", func() error {
		if _, err := Run(ctx, b, "cbb paste-receive on", ""); err != nil {
			return err
		}
		return refused("", text, "Only a text console is open on that device")
	})
	r.Case(p+"T6-no-client", func() error {
		if _, err := Run(ctx, b, "cbb paste-receive on -console", ""); err != nil {
			return err
		}
		return refused("", text, "Nothing on that device can paste now")
	})
	// A client attached on a terminal of its own.
	if r.Do(p+"attach", func() error { return attachTmux(ctx, b) }) != nil {
		return
	}
	r.Case(p+"paste", func() error {
		if err := eventually(ctx, timeout, func() error {
			msg, err := paste("", text+"-pasted")
			if err == nil && msg != "" {
				err = fmt.Errorf("refused: %s", strings.TrimSpace(msg))
			}
			return err
		}); err != nil {
			return err
		}
		return inPane(text + "-pasted")
	})
	r.Case(p+"type", func() error {
		msg, err := paste("-type", text+"-typed")
		if err == nil && msg != "" {
			err = fmt.Errorf("refused: %s", strings.TrimSpace(msg))
		}
		if err != nil {
			return err
		}
		return inPane(text + "-typed")
	})
	// T7: any device of the group may, not only the main one.
	r.Case(p+"T7-any-device", func() error {
		if err := succeeds(ctx, member, "cbb paste -on "+id, text+"-member", "Pasted on"); err != nil {
			return err
		}
		return inPane(text + "-member")
	})
	// T9: at most one paste a second from one sender.
	r.Case(p+"T9-rate", func() error {
		if _, err := paste("", text+"-first"); err != nil {
			return err
		}
		_, err := Run(ctx, admin, "cbb paste -on "+id, text+"-second")
		last = time.Now()
		var re *RunError
		switch {
		case err == nil:
			return errors.New("two pastes within a second were both taken")
		case !errors.As(err, &re):
			return err
		case !strings.Contains(re.Output, "Too many at once"):
			return fmt.Errorf("refused with %q, not as one too many", strings.TrimSpace(re.Output))
		}
		return nil
	})
	r.Case(p+"T6-line-break", func() error {
		return refused("", "true\n"+text, "does not take Enter or line breaks")
	})
	r.Case(p+"T6-enter-not-allowed", func() error {
		return refused("-enter", text, "does not take Enter or line breaks")
	})
	// With Enter allowed, a pasted command runs in the pane's shell.
	r.Case(p+"enter", func() error {
		if _, err := Run(ctx, b, "cbb paste-receive on -console -enter", ""); err != nil {
			return err
		}
		// A new line first, so that the command does not follow the
		// texts pasted before it on the shell's line.
		if _, err := Run(ctx, b, "tmux send-keys -t cbb C-u", ""); err != nil {
			return err
		}
		msg, err := paste("-enter", "echo "+text+" >/tmp/cbb-ran")
		if err == nil && msg != "" {
			err = fmt.Errorf("refused: %s", strings.TrimSpace(msg))
		}
		if err != nil {
			return err
		}
		return eventually(ctx, timeout, func() error {
			out, err := Run(ctx, b, "cat /tmp/cbb-ran", "")
			if err == nil && strings.TrimSpace(out) != text {
				err = fmt.Errorf("the pasted command wrote %q", out)
			}
			return err
		})
	})
	// T10: an escape sequence never reaches the keys, and a byte that is not
	// UTF-8 at most as U+FFFD; the rest does. A program that keeps what it reads
	// shows it: the shell takes the sequences without a word.
	r.Case(p+"T10-cleaned", func() error {
		if _, err := Run(ctx, b, "tmux send-keys -t cbb C-u && tmux send-keys -t cbb 'cat >/tmp/t10' Enter", ""); err != nil {
			return err
		}
		msg, err := paste("", "t10a\x1b[201~\x1b[31m\a\xffb-"+g.run)
		if err == nil && msg != "" {
			err = fmt.Errorf("refused: %s", strings.TrimSpace(msg))
		}
		_, ended := Run(ctx, b, "sleep 1; tmux send-keys -t cbb Enter && tmux send-keys -t cbb C-d", "")
		if err := errors.Join(err, ended); err != nil {
			return err
		}
		whole := regexp.MustCompile(`^t10a\x{FFFD}?b-` + regexp.QuoteMeta(g.run) + `\n$`)
		return eventually(ctx, timeout, func() error {
			out, err := Run(ctx, b, "cat /tmp/t10", "")
			if err == nil && !whole.MatchString(out) {
				err = fmt.Errorf("the program in the pane read %q", out)
			}
			return err
		})
	})
	// T13: a command goes straight to the other device. With no path the sender
	// hears that it was not connected, and nothing is pasted later.
	r.Case(p+"T13-no-path", func() error {
		if err := cut(ctx, admin, b); err != nil {
			return err
		}
		defer func() { _ = heal(ctx, admin, b) }()
		if err := online(ctx, admin, b, false, time.Minute); err != nil {
			return err
		}
		if err := refused("", text+"-late", "not connected"); err != nil {
			return err
		}
		if err := errors.Join(heal(ctx, admin, b), syncs(ctx, g, admin, b, "after the cut", 2*timeout)); err != nil {
			return err
		}
		if _, err := Run(ctx, b, "tmux send-keys -t cbb C-u", ""); err != nil {
			return err
		}
		if err := succeeds(ctx, admin, "cbb paste -on "+id, text+"-after", "Pasted on"); err != nil {
			return err
		}
		if err := inPane(text + "-after"); err != nil {
			return err
		}
		out, err := Run(ctx, b, "tmux capture-pane -p -J -t cbb", "")
		if err == nil && strings.Contains(out, text+"-late") {
			err = fmt.Errorf("a paste that was not taken came later: %q", out)
		}
		return err
	})
	// An admin turns remote paste off there from afar.
	r.Case(p+"off-from-afar", func() error {
		if _, err := Run(ctx, admin, "cbb paste-receive off -on "+id, ""); err != nil {
			return err
		}
		return refused("", text, "Remote paste is off on that device")
	})
	// T14: off on every device at once; only the device's own user turns
	// it on again.
	r.Case(p+"T14-off-all", func() error {
		if _, err := Run(ctx, b, "cbb paste-receive on -console", ""); err != nil {
			return err
		}
		if _, err := Run(ctx, admin, "cbb paste-receive off -all", ""); err != nil {
			return err
		}
		if err := refused("", text, "Remote paste is off on that device"); err != nil {
			return err
		}
		if err := succeeds(ctx, b, "cbb paste-receive", "", "Remote paste is off"); err != nil {
			return err
		}
		if _, err := Run(ctx, b, "cbb paste-receive on -console", ""); err != nil {
			return err
		}
		return eventually(ctx, timeout, func() error {
			msg, err := paste("", text+"-again")
			if err == nil && msg != "" {
				err = fmt.Errorf("refused: %s", strings.TrimSpace(msg))
			}
			return err
		})
	})
}

// attachTmux has somebody look at d's tmux session cbb, on a terminal of its own:
// a session that nobody looks at takes no paste.
func attachTmux(ctx context.Context, d *Device) error {
	if _, err := docker(ctx, "exec", "-d", "-e", "TERM=xterm", d.Container, "sh", "-c", `sleep infinity | script -qfc "tmux attach -t cbb" /dev/null`); err != nil {
		return err
	}
	return eventually(ctx, 10*time.Second, func() error {
		out, err := Run(ctx, d, "tmux list-clients", "")
		if err == nil && strings.TrimSpace(out) == "" {
			err = errors.New("no tmux client attached")
		}
		return err
	})
}
