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

// What cbb invite and cbb pair -invite show; keep these in step with
// member/src/pair_cli.rs and member/src/service/group.rs.
var (
	invitedRE     = regexp.MustCompile(`Keep this running: it asks you`)
	fingerprintRE = regexp.MustCompile(`(?m)^ {4}(\d{5}(?: \d{5}){5})\r?\n`)
)

const (
	inviteOver    = "this invitation is no longer valid; ask for a new one"
	inviteUsed    = "another device used this invitation first; tell the person who invited you"
	inviteAnother = "the invitation is no longer valid; make a new one"
	notLetInHere  = "did not let this device in"
)

// inviting is a main device that uses a server of its own, and devices in
// networks from which only that server is reached.
type inviting struct {
	f     *Fleet
	g     *benchGroup
	texts []string // the invitations of the run, which nothing else may show
}

// invite runs cbb invite on the main device and returns it with the text of the
// invitation, from the file that its owner alone reads.
func (v *inviting) invite(ctx context.Context, valid string) (*talk, string, error) {
	file := fmt.Sprintf("/tmp/%d.cbbinvite", len(v.texts))
	t, err := startTalk(ctx, v.g.main, "cbb invite -for "+valid+" -o "+file)
	if err != nil {
		return nil, "", err
	}
	if _, err := t.see(invitedRE, joinTime); err != nil {
		t.stop()
		return nil, "", err
	}
	out, err := Run(ctx, v.g.main, "stat -c %a "+file+" && cat "+file, "")
	mode, text, _ := strings.Cut(strings.TrimSpace(out), "\n")
	if err == nil && (mode != "600" || !strings.HasPrefix(text, "cbb://join#")) {
		err = fmt.Errorf("the file of the invitation has the mode %s and %d characters", mode, len(text))
	}
	if err != nil {
		t.stop()
		return nil, "", err
	}
	v.texts = append(v.texts, text)
	return t, text, nil
}

// comes has d join with the invitation text, given on standard input.
func comes(ctx context.Context, d *Device, text string) (*talk, error) {
	t, err := startTalk(ctx, d, "cbb pair -invite - -yes")
	if err == nil {
		err = t.say(text)
	}
	return t, err
}

// comparesThem waits until the main device asks about the device that guest runs on,
// and checks that both show one fingerprint.
func comparesThem(main, guest *talk) (*pairing, error) {
	p := &pairing{main: main, new: guest}
	here, err := guest.see(fingerprintRE, 2*joinTime)
	if err != nil {
		return p, err
	}
	there, err := main.see(fingerprintRE, 2*joinTime, guest)
	if err != nil {
		return p, err
	}
	if here[1] != there[1] {
		return p, fmt.Errorf("%s shows the fingerprint %s and %s asks about %s", guest.d.Name, here[1], main.d.Name, there[1])
	}
	if err := p.asked(); err != nil {
		return p, err
	}
	if p.name != guest.d.Name {
		return p, fmt.Errorf("%s asks about %q, not about %s", main.d.Name, p.name, guest.d.Name)
	}
	return p, nil
}

// joins brings d into the group by an invitation of its own; between is done
// after the invitation is made, and has the device come.
func (v *inviting) joins(ctx context.Context, d *Device, between func(text string) (*talk, error)) error {
	t, text, err := v.invite(ctx, "1h")
	if err != nil {
		return err
	}
	defer t.stop()
	guest, err := between(text)
	if guest != nil {
		defer guest.stop()
	}
	if err != nil {
		return err
	}
	p, err := comparesThem(t, guest)
	if err == nil {
		err = p.admit()
	}
	if err != nil {
		return err
	}
	v.g.members = append(v.g.members, d)
	if err := v.noFile(ctx); err != nil {
		return err
	}
	if err := shareClipboard(ctx, d); err != nil {
		return err
	}
	_, err = forgeOn(ctx, d)
	return err
}

// noFile checks that no file of an invitation is left on the main device.
func (v *inviting) noFile(ctx context.Context) error {
	out, err := Run(ctx, v.g.main, "ls /tmp | grep cbbinvite || true", "")
	if err == nil && strings.TrimSpace(out) != "" {
		err = fmt.Errorf("a file of an invitation that is over is still there: %q", out)
	}
	return err
}

// turnedAway has d come with the invitation text, which is refused with why, and
// checks that d is in no group and the main device does not know it.
func (v *inviting) turnedAway(ctx context.Context, d *Device, text, why string) error {
	t, err := comes(ctx, d, text)
	if t != nil {
		defer t.stop()
	}
	if err == nil {
		err = t.refuses(why, 2*joinTime)
	}
	return errors.Join(err, notLetIn(ctx, v.g.main, d))
}

// invitations (G49): devices on other networks join by an invitation over the
// server of the group. An invitation is for one device, for its time, and until it
// is cancelled or refused; a main device that sleeps does not lose it; two
// devices that came so sync without the main device, though they never met.
func invitations(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G49-invitation/"
	g := fleetGroup(ctx, r, f, "fleet/G49-invitation", 1)
	if g == nil || len(g.members) != 1 {
		return
	}
	main, v := g.main, &inviting{f: f, g: g}
	var server, a, b, c *Device
	if r.Do(p+"server", func() (err error) {
		if server, _, err = f.newServer(ctx); err != nil {
			return err
		}
		// Each new device is on a network of its own, and the server on all of them.
		// Docker lets no packet through between two networks, and knows the server by
		// its name on each.
		for _, d := range []**Device{&a, &b, &c} {
			far, err := f.Network(ctx)
			if err != nil {
				return err
			}
			if _, err := docker(ctx, "network", "connect", far, server.Container); err != nil {
				return err
			}
			if *d, err = f.AddOn(ctx, far); err != nil {
				return err
			}
		}
		link, err := Run(ctx, server, "cbb-mailbox link "+server.Container, "")
		if err != nil {
			return err
		}
		if err := moveToServer(ctx, g, strings.TrimSpace(link)); err != nil {
			return err
		}
		if _, err := RunFor(ctx, main, "cbb global on -yes", "", time.Minute); err != nil {
			return err
		}
		if err := succeedsSoon(ctx, main, "cbb status", overServer+server.Container+":8765", time.Minute); err != nil {
			return err
		}
		ip, err := fleetIP(ctx, main)
		if err == nil && listens(ctx, a, ip+":8764") {
			err = fmt.Errorf("%s reaches %s without the server", a.Name, main.Name)
		}
		return err
	}) != nil {
		return
	}
	var used string
	if r.Do(p+"joins", func() error {
		if err := v.joins(ctx, a, func(text string) (*talk, error) {
			used = text
			return comes(ctx, a, text)
		}); err != nil {
			return err
		}
		if err := syncs(ctx, g, main, a, "to the invited one", timeout); err != nil {
			return err
		}
		return syncs(ctx, g, a, main, "from the invited one", timeout)
	}) != nil {
		return
	}
	r.Case(p+"used-again", func() error { return v.turnedAway(ctx, b, used, inviteOver) })
	r.Case(p+"expired", func() error {
		t, text, err := v.invite(ctx, "15s")
		if err != nil {
			return err
		}
		defer t.stop()
		if err := t.refuses("no device joined in time", time.Minute); err != nil {
			return err
		}
		return errors.Join(v.noFile(ctx), v.turnedAway(ctx, b, text, inviteOver))
	})
	r.Case(p+"cancelled", func() error {
		t, text, err := v.invite(ctx, "1h")
		if err != nil {
			return err
		}
		defer t.stop()
		// Ctrl+C of the person.
		if _, err := Run(ctx, main, "pkill -INT -f '[c]bb invite'", ""); err != nil {
			return err
		}
		if err := t.refuses("The invitation is cancelled", joinTime); err != nil {
			return err
		}
		return errors.Join(v.noFile(ctx), v.turnedAway(ctx, b, text, inviteOver))
	})
	r.Case(p+"stranger", func() error {
		t, text, err := v.invite(ctx, "1h")
		if err != nil {
			return err
		}
		defer t.stop()
		// Somebody else read the invitation, and comes first with it.
		stranger, err := comes(ctx, c, text)
		if stranger != nil {
			defer stranger.stop()
		}
		if err != nil {
			return err
		}
		q, err := comparesThem(t, stranger)
		if err != nil {
			return err
		}
		if err := v.turnedAway(ctx, b, text, inviteUsed); err != nil {
			return err
		}
		if err := q.main.say("n"); err != nil {
			return err
		}
		if err := errors.Join(t.refuses(inviteAnother, joinTime), stranger.refuses(notLetInHere, joinTime)); err != nil {
			return err
		}
		return errors.Join(notLetIn(ctx, main, c), v.noFile(ctx), v.turnedAway(ctx, b, text, inviteOver))
	})
	if r.Do(p+"main-device-asleep", func() error {
		if err := v.joins(ctx, b, func(text string) (t *talk, err error) {
			err = asleep(ctx, main, func() error {
				if t, err = comes(ctx, b, text); err != nil {
					return err
				}
				// Longer than the service waits for whoever follows an invitation.
				time.Sleep(45 * time.Second)
				if t.ended() {
					return t.failed(errors.New("it did not wait for the main device"))
				}
				return nil
			})
			return t, err
		}); err != nil {
			return err
		}
		return syncs(ctx, g, main, b, "to the one that waited", timeout)
	}) != nil {
		return
	}
	r.Case(p+"never-met", func() error {
		if err := f.stop(ctx, main); err != nil {
			return err
		}
		err := online(ctx, a, b, true, 3*time.Minute)
		if err == nil {
			err = syncs(ctx, g, a, b, "without the main device", timeout)
		}
		if err == nil {
			err = syncs(ctx, g, b, a, "without the main device and back", timeout)
		}
		if err := errors.Join(err, f.start(ctx, main)); err != nil {
			return err
		}
		return syncs(ctx, g, a, main, "with the main device again", 3*time.Minute)
	})
	r.Case(p+"nowhere-else", func() error {
		for _, d := range []*Device{main, server, a, b, c} {
			logs, err := docker(ctx, "logs", d.Container)
			if err != nil {
				return err
			}
			for _, text := range v.texts {
				// The code itself stands at the beginning.
				if secret := strings.TrimPrefix(text, "cbb://join#")[:40]; strings.Contains(logs, secret) {
					return fmt.Errorf("the log of %s has an invitation", d.Name)
				}
			}
		}
		return nil
	})
}
