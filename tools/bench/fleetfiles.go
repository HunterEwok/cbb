// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"regexp"
	"strconv"
	"strings"
	"time"
)

// The fleet's copies of files and folders (O2, O3, O5), the command line
// (U2), what a member writes to its clipboard after an absence (Y20 to
// Y23), and a removed device over the internet and what the servers keep
// (W21, W40).

// tinyPNG is a 1x1 PNG.
const tinyPNG = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="

// treeSums lists every file under dir with its SHA-256 and every folder,
// sorted, relative to dir.
func treeSums(ctx context.Context, d *Device, dir string) (string, error) {
	return RunFor(ctx, d, "cd "+dir+" && { find . -type d | sort; find . -type f -exec sha256sum {} + | sort -k2; }", "", time.Minute)
}

// pasteInto saves d's clipboard copy into a new, empty folder dir.
func pasteInto(ctx context.Context, d *Device, dir string, timeout time.Duration) error {
	_, err := RunFor(ctx, d, "rm -rf "+dir+" && mkdir "+dir+" && cbb paste -o "+dir, "", timeout)
	return err
}

// whileItGrows runs f, which ends by itself, and ends it when count stays the same
// for still, or after most in all: how long f takes does not matter, only that
// it goes on.
func whileItGrows(ctx context.Context, still, most time.Duration, count func() (int, error), f func(context.Context) error) error {
	ctx, cancel := context.WithCancelCause(ctx)
	defer cancel(nil)
	done := make(chan error, 1)
	go func() { done <- f(ctx) }()
	begun := time.Now()
	had, grew := 0, begun
	look := time.NewTicker(min(time.Second, still/10))
	defer look.Stop()
	for {
		select {
		case err := <-done:
			if why := context.Cause(ctx); why != nil {
				return why
			}
			return err
		case <-look.C:
		}
		// A count that fails is none: the next one may tell.
		if n, err := count(); err == nil && n != had {
			had, grew = n, time.Now()
		}
		switch {
		case time.Since(grew) > still:
			cancel(fmt.Errorf("it stands still at %d files for %s", had, still))
		case time.Since(begun) > most:
			cancel(fmt.Errorf("it is at %d files after %s", had, most))
		}
	}
}

// files (O2, O3, O5): a folder's tree arrives whole at the one device it is sent
// to, without links and special files and with names made safe; 10 000 entries
// go and 10 001 do not; cbb paste -o never replaces a file; the group gets
// none of it, and cbb copy takes no files; what the other device does not take,
// or cannot get, the sender hears; each device's limits.
func files(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	g := fleetGroup(ctx, r, f, "fleet/O2-files", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	a, b, c := g.members[0], g.members[1], g.members[2]
	wait := 3 * time.Minute
	r.Case("fleet/O2-tree", func() error {
		// 100 files in ten folders, an empty file and folder, a link and
		// a pipe, which stay behind.
		mk := "rm -rf /tmp/t && mkdir -p /tmp/t/top/empty && cd /tmp/t/top && for i in $(seq 0 9); do mkdir d$i; for j in $(seq 0 9); do head -c $((i*1000+j)) /dev/urandom >d$i/f$j; done; done && : >zero && ln -s d0/f0 link && mkfifo pipe"
		if _, err := RunFor(ctx, a, mk, "", time.Minute); err != nil {
			return err
		}
		out, err := send(ctx, a, b, "/tmp/t/top", wait)
		if err != nil {
			return err
		}
		if !strings.Contains(out, "left out 2 links and special files") {
			return fmt.Errorf("cbb send did not say it left the link and the pipe out: %q", out)
		}
		want, err := treeSums(ctx, a, "/tmp/t/top")
		if err != nil {
			return err
		}
		// "Delivered" says that it is there, so nobody waits.
		if err := pasteInto(ctx, b, "/tmp/o", time.Minute); err != nil {
			return err
		}
		got, err := treeSums(ctx, b, "/tmp/o/top")
		if err != nil {
			return err
		}
		if got != want {
			return fmt.Errorf("%s saved another tree than %s sent:\n%s\nnot\n%s", b.Name, a.Name, got, want)
		}
		_, err = Run(ctx, b, "test ! -e /tmp/o/top/link && test ! -e /tmp/o/top/pipe && test -d /tmp/o/top/empty && test -f /tmp/o/top/zero", "")
		return err
	})
	r.Case("fleet/O2-names", func() error {
		long := strings.Repeat("x", 255)
		mk := "rm -rf /tmp/n && mkdir -p /tmp/n/names && cd /tmp/n/names && echo 1 >CON && echo 2 >notes. && echo 3 >\"$(printf 'a\\001b')\" && echo 4 >'q?' && echo 5 >" + long
		if _, err := Run(ctx, a, mk, ""); err != nil {
			return err
		}
		if _, err := send(ctx, a, b, "/tmp/n/names", wait); err != nil {
			return err
		}
		if err := pasteInto(ctx, b, "/tmp/o", time.Minute); err != nil {
			return err
		}
		out, err := Run(ctx, b, "ls /tmp/o/names | LC_ALL=C sort", "")
		if err != nil {
			return err
		}
		want := []string{"CON_", "a_b", "notes._", "q_", long}
		if got := strings.Fields(out); strings.Join(got, " ") != strings.Join(want, " ") {
			return fmt.Errorf("%s saved the names %q, not %q", b.Name, got, want)
		}
		return nil
	})
	r.Case("fleet/O2-ten-thousand", func() error {
		// The folder and 9 999 files are 10 000 entries.
		if _, err := RunFor(ctx, a, "rm -rf /tmp/m && mkdir -p /tmp/m/many && cd /tmp/m/many && seq 1 9999 | xargs touch", "", time.Minute); err != nil {
			return err
		}
		if _, err := send(ctx, a, b, "/tmp/m/many", wait); err != nil {
			return err
		}
		// Each file is put on the disk before the next, so how long it takes is
		// the disk's: it goes on while files come.
		count := func() (int, error) {
			out, err := Run(ctx, b, "ls /tmp/o/many 2>/dev/null | wc -l", "")
			if err != nil {
				return 0, err
			}
			return strconv.Atoi(strings.TrimSpace(out))
		}
		if err := whileItGrows(ctx, 30*time.Second, 10*time.Minute, count, func(ctx context.Context) error {
			return pasteInto(ctx, b, "/tmp/o", 10*time.Minute)
		}); err != nil {
			// The cbb in the container does not end with the command here.
			_, _ = Run(context.WithoutCancel(ctx), b, "pkill -f 'cbb paste -o /tmp/o' || true", "")
			return err
		}
		out, err := Run(ctx, b, "ls /tmp/o/many | wc -l", "")
		if err == nil && strings.TrimSpace(out) != "9999" {
			err = fmt.Errorf("%s saved %s of 9999 files", b.Name, strings.TrimSpace(out))
		}
		return err
	})
	fails(ctx, r, "fleet/O2-ten-thousand-one", a, errorCase{cmd: "touch /tmp/m/many/10000 && cbb send -on " + b.Name + " /tmp/m/many", want: []string{"at most 10000 files and folders"}})

	r.Case("fleet/O3-never-replaces", func() error {
		if _, err := Run(ctx, a, "rm -rf /tmp/s && mkdir /tmp/s && echo theirs >/tmp/s/same.txt", ""); err != nil {
			return err
		}
		if _, err := send(ctx, a, b, "/tmp/s/same.txt", wait); err != nil {
			return err
		}
		out, err := Run(ctx, b, "rm -rf /tmp/k && mkdir /tmp/k && echo mine >/tmp/k/same.txt && cbb paste -o /tmp/k >/dev/null && cat /tmp/k/same.txt '/tmp/k/same (2).txt' && ls /tmp/k | wc -l", "")
		if err != nil {
			return err
		}
		if strings.Join(strings.Fields(out), " ") != "mine theirs 2" {
			return fmt.Errorf("cbb paste -o does not keep the file that is there and save the other beside it: %q", out)
		}
		return nil
	})
	r.Case("fleet/O3-to-one-device", func() error {
		// The text of the group stays what it was, everywhere, and the third
		// device has no file.
		text := "cbb-bench " + g.run + " the text beside a file"
		if err := Copy(ctx, c, text); err != nil {
			return err
		}
		for _, d := range []*Device{a, b} {
			if err := arrives(ctx, d, text, timeout); err != nil {
				return err
			}
		}
		if _, err := Run(ctx, a, "echo "+tinyPNG+" | base64 -d >/tmp/i.png", ""); err != nil {
			return err
		}
		if _, err := send(ctx, a, b, "/tmp/i.png", wait); err != nil {
			return err
		}
		if err := pasteInto(ctx, b, "/tmp/o", time.Minute); err != nil {
			return err
		}
		if _, err := Run(ctx, b, "echo "+tinyPNG+" | base64 -d | cmp - /tmp/o/i.png", ""); err != nil {
			return err
		}
		for _, d := range g.members {
			if err := arrives(ctx, d, text, timeout); err != nil {
				return fmt.Errorf("after a file: %w", err)
			}
		}
		return savesNothing(ctx, c)
	})
	r.Case("fleet/O3-restart-keeps-it", func() error {
		// What was delivered outlives the service that took it; paste -o takes
		// it away, so it goes again.
		if _, err := send(ctx, a, b, "/tmp/i.png", wait); err != nil {
			return err
		}
		if err := f.stop(ctx, b); err != nil {
			return err
		}
		if err := f.start(ctx, b); err != nil {
			return err
		}
		if err := pasteInto(ctx, b, "/tmp/o", time.Minute); err != nil {
			return err
		}
		_, err := Run(ctx, b, "echo "+tinyPNG+" | base64 -d | cmp - /tmp/o/i.png", "")
		return err
	})
	for name, cmd := range map[string]string{"file": "cbb copy /tmp/i.png", "image": "cbb copy -image /tmp/i.png", "folder": "cbb copy /tmp/s"} {
		fails(ctx, r, "fleet/O3-copy-takes-no-"+name, a, errorCase{cmd: cmd, want: []string{useSend}})
	}
	r.Case("fleet/O3-sync-off-there", func() error {
		if err := setMode(ctx, b, "own"); err != nil {
			return err
		}
		defer func() { _ = shareClipboard(context.WithoutCancel(ctx), b) }()
		if err := listsAs(ctx, []*Device{a}, b.Name, " off ", false, timeout); err != nil {
			return err
		}
		return errorShown(ctx, a, errorCase{cmd: "cbb send -on " + b.Name + " /tmp/s/same.txt", want: []string{syncOffTo}})
	})
	r.Case("fleet/O3-not-connected", func() error {
		if err := f.stop(ctx, c); err != nil {
			return err
		}
		if err := gone(ctx, a, c.Name, time.Minute); err != nil {
			return errors.Join(err, f.start(ctx, c))
		}
		said := errorShown(ctx, a, errorCase{cmd: "cbb send -on " + c.Name + " /tmp/s/same.txt", want: []string{notOnline}})
		if err := errors.Join(said, f.start(ctx, c)); err != nil {
			return err
		}
		if err := syncs(ctx, g, a, c, "after a file that did not go", time.Minute); err != nil {
			return err
		}
		return savesNothing(ctx, c)
	})

	fails(ctx, r, "fleet/O5-below-1MiB", a, errorCase{cmd: "cbb config max-copy 512KiB", want: []string{"max-copy must be from 1 MiB to 1 GiB"}})
	fails(ctx, r, "fleet/O5-over-1GiB", a, errorCase{cmd: "cbb config max-copy 2GiB", want: []string{"max-copy must be from 1 MiB to 1 GiB"}})
	fails(ctx, r, "fleet/O5-away-over-home", a, errorCase{cmd: "cbb config max-copy-away 200MiB", want: []string{"max-copy-away must be from 1 MiB to max-copy, 100 MiB"}})
	// The limit of either device: the sender hears why, and nothing is saved.
	for name, on := range map[string]struct {
		d    *Device
		says string
	}{"sender's": {a, overLimit}, "receiver's": {c, overThere}} {
		d := on.d
		r.Case("fleet/O5-"+name+"-limit", func() error {
			if err := succeeds(ctx, d, "cbb config max-copy 1MiB", "", "1 MiB"); err != nil {
				return err
			}
			defer func() { _, _ = Run(context.WithoutCancel(ctx), d, "cbb config max-copy 100MiB", "") }()
			if _, err := fileOn(ctx, a, "/tmp/two", 2); err != nil {
				return err
			}
			if err := errorShown(ctx, a, errorCase{cmd: "cbb send -on " + c.Name + " /tmp/two", want: []string{on.says}}); err != nil {
				return err
			}
			return savesNothing(ctx, c)
		})
	}
}

// usageCommands are the commands of cbb's usage, each of which prints its
// usage for -h without doing anything.
var usageCommands = []string{"copy", "paste", "send", "paste-receive", "action", "status", "remove", "rename", "admin", "keys",
	"ttl", "recovery", "global", "new", "leave", "sync", "mute", "unmute", "config", "pair", "invite", "keyboard",
	"remote", "watch", "update", "version", "network", "service", "agent", "paste-helper", "install"}

// commandLine (U2): cbb version and help, each command's -h, and unknown
// commands and flags, on a member whose service runs.
func commandLine(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/U2-cli/"
	g := fleetGroup(ctx, r, f, "fleet/U2-cli", 2)
	if g == nil {
		return
	}
	d := g.members[1]
	r.Case(p+"version", func() error {
		out, err := Run(ctx, d, "cbb version", "")
		if err == nil && !regexp.MustCompile(`^cbb \S+ .*linux/`).MatchString(out) {
			err = fmt.Errorf("cbb version printed %q", firstLine(out))
		}
		return err
	})
	r.Case(p+"help", func() error { return succeeds(ctx, d, "cbb help", "", "Usage: cbb <command>") })
	r.Case(p+"each-h", func() error {
		var errs []error
		for _, c := range usageCommands {
			out, err := Run(ctx, d, "cbb "+c+" -h; echo \"exit $?\"", "")
			if err != nil {
				return err
			}
			if !strings.HasSuffix(strings.TrimSpace(out), "exit 0") || !strings.Contains(out, c) {
				errs = append(errs, fmt.Errorf("cbb %s -h: %q", c, out))
			}
		}
		return errors.Join(errs...)
	})
	fails(ctx, r, p+"unknown-command", d, errorCase{cmd: "cbb frobnicate", want: []string{`unknown command "frobnicate"`}})
	fails(ctx, r, p+"unknown-flag", d, errorCase{cmd: "cbb copy -frobnicate", want: []string{"usage: cbb copy"}})
	r.Case(p+"nothing-done", func() error {
		// The -h runs above left, removed, muted and took nothing over.
		return listsAs(ctx, g.members, d.Name, "", false, 10*time.Second)
	})
}

// freshness (Y20 to Y23, D16): what a member has of the copies made while it was
// not there, in a group without a server. A member that only lost its peers
// keeps its text. A copy goes out once, so neither after a network drop nor
// after its service was away does a member get the older one, and the next one
// reaches it. Then a member's address changes and it syncs on.
func freshness(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	g := fleetGroup(ctx, r, f, "fleet/Y20-fresh", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	a, b, c := g.members[0], g.members[1], g.members[2]
	before := "cbb-bench " + g.run + " before the drop"
	if r.Do("fleet/Y20-live", func() error {
		if err := Copy(ctx, a, before); err != nil {
			return err
		}
		return arrives(ctx, c, before, timeout)
	}) != nil {
		return
	}
	old := "cbb-bench " + g.run + " during the drop"
	r.Case("fleet/Y23-keeps-its-text", func() error {
		if err := cut(ctx, c, a); err != nil {
			return err
		}
		if err := cut(ctx, c, b); err != nil {
			return err
		}
		if err := Copy(ctx, a, old); err != nil {
			return err
		}
		if err := arrives(ctx, b, old, timeout); err != nil {
			return err
		}
		time.Sleep(65 * time.Second)
		got, err := Paste(ctx, c)
		if err == nil && strings.TrimSpace(got) != before {
			err = fmt.Errorf("%s, alone, has %s, not its own text", c.Name, describe(got))
		}
		return err
	})
	r.Case("fleet/Y22-after-a-drop", func() error {
		if err := heal(ctx, a, b, c); err != nil {
			return err
		}
		// Back in sync: c lists a as online again; the old text
		// stays off its clipboard meanwhile and after.
		if err := eventually(ctx, time.Minute, func() error {
			row, err := statusRow(ctx, c, a.Name)
			if err == nil && !strings.Contains(row, "online") {
				err = fmt.Errorf("%s lists %s as %q", c.Name, a.Name, row)
			}
			return err
		}); err != nil {
			return err
		}
		time.Sleep(35 * time.Second)
		got, err := Paste(ctx, c)
		if err == nil && strings.TrimSpace(got) != before {
			err = fmt.Errorf("%s wrote the group's text of 65 s ago after a network drop: %s", c.Name, describe(got))
		}
		if err != nil {
			return err
		}
		return syncs(ctx, g, a, c, "after the drop", timeout)
	})
	r.Case("fleet/Y21-service-was-away", func() error {
		if err := f.stop(ctx, c); err != nil {
			return err
		}
		texts := []string{"cbb-bench " + g.run + " while the service was away", "cbb-bench " + g.run + " hidden while the service was away"}
		for i, flag := range []string{"", " -hidden"} {
			if _, err := Run(ctx, a, "cbb copy"+flag, texts[i]); err != nil {
				return err
			}
			if err := arrives(ctx, b, texts[i], timeout); err != nil {
				return err
			}
		}
		if err := f.start(ctx, c); err != nil {
			return err
		}
		if err := online(ctx, a, c, true, time.Minute); err != nil {
			return err
		}
		for _, t := range texts {
			if err := notArrives(ctx, c, t, 10*time.Second); err != nil {
				return err
			}
		}
		return syncs(ctx, g, a, c, "after the service was away", timeout)
	})
	r.Case("fleet/D16-new-address", func() error {
		ip, err := fleetIP(ctx, c)
		if err != nil {
			return err
		}
		if _, err := docker(ctx, "network", "disconnect", c.Network, c.Container); err != nil {
			return err
		}
		// A copy goes out once: a that still counts on the old address would
		// send it there.
		for _, d := range []*Device{a, b} {
			if err := online(ctx, d, c, false, time.Minute); err != nil {
				return err
			}
		}
		// A new lease: another member takes the old address meanwhile.
		taker, err := f.AddOn(ctx, c.Network)
		if err != nil {
			return err
		}
		if _, err := docker(ctx, "network", "connect", c.Network, c.Container); err != nil {
			return err
		}
		if now, err := fleetIP(ctx, c); err != nil || now == ip {
			return fmt.Errorf("%s kept the address %s (%w)", c.Name, ip, err)
		}
		_ = f.stop(ctx, taker)
		if err := syncs(ctx, g, a, c, "to the new address", time.Minute); err != nil {
			return err
		}
		return syncs(ctx, g, c, b, "from the new address", time.Minute)
	})
}

// controlSocket (U11): what no cbb sends on the control socket: junk, a
// header too long or with a bad length, an unknown operation, one that
// changes the group, a payload cut short and a hundred connections that
// send nothing; the service answers or closes each, and still answers.
func controlSocket(ctx context.Context, r *Report, f *Fleet) {
	const p = "fleet/U11-socket/"
	g := fleetGroup(ctx, r, f, "fleet/U11-socket", 2)
	if g == nil {
		return
	}
	d := g.members[1]
	var out string
	if r.Do(p+"forge", func() error {
		bin, err := forgeOn(ctx, d)
		if err != nil {
			return err
		}
		out, err = RunFor(ctx, d, bin+" control:junk control:long control:big control:negative control:unknown control:admin control:short control:idle-100", "", 2*time.Minute)
		return err
	}) != nil {
		return
	}
	for _, c := range []struct{ name, want string }{
		{"junk", "closed"}, {"long", "closed"}, {"big", "closed"}, {"negative", "closed"},
		{"unknown", "answered: "}, {"admin", "answered: this computer cannot confirm the admin action"}, {"short", "closed"},
		{"idle-100", "100 open, 36 closed, status refused while open, answered after"}, {"status", "answered"},
	} {
		r.Case(p+c.name, func() error {
			for _, l := range strings.Split(out, "\n") {
				if rest, ok := strings.CutPrefix(l, c.name+": "); ok {
					if !strings.HasPrefix(rest, c.want) {
						return fmt.Errorf("the service %s, not %s", rest, c.want)
					}
					return nil
				}
			}
			return fmt.Errorf("the forge printed nothing for %s: %q", c.name, out)
		})
	}
}
