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

// signalService sends sig to d's cbb service, not to the container's loop
// that starts it again.
func signalService(ctx context.Context, d *Device, sig string) error {
	_, err := Run(ctx, d, strings.ReplaceAll(fleetKill, "-KILL", "-"+sig), "")
	return err
}

// memoryOf is how much memory d's service holds, in MiB.
func memoryOf(ctx context.Context, d *Device) (int, error) {
	pid, err := servicePID(ctx, d)
	if err != nil {
		return 0, err
	}
	out, err := Run(ctx, d, "awk '/^VmRSS:/ {print int($2/1024)}' /proc/"+pid+"/status", "")
	if err != nil {
		return 0, err
	}
	return strconv.Atoi(strings.TrimSpace(out))
}

// notTaken is what the log of a device says of a copy that nobody took, before
// and after the number of the copy.
const notTaken = "no other device said in time that it has copy "

// What the log of a device says of a copy, by its number: why another device may
// not have it, and the answer that came after the device stopped waiting, which
// tells that it arrived.
var (
	copyNotTakenRE = regexp.MustCompile(`(?:did not answer|did not take|no way to \S+ for|said in time that it has) copy ([0-9a-f]{8})\b|copy ([0-9a-f]{8}) does not go to`)
	copyLateRE     = regexp.MustCompile(`answered copy ([0-9a-f]{8}), later than this device waits`)
)

// copiesLost reads in the log of a device with one other how many of its copies
// that one does not have, and how many it has and said so late. A device waits
// two seconds for an answer and sends no copy twice, so its own word that nobody
// has a copy tells only that the answer was late; the answer itself tells that
// the copy arrived. Each answer counts for its own copy alone: one to a copy made
// before the log begins says nothing of these.
func copiesLost(log string) (lost, late int) {
	missing := map[string]bool{}
	for l := range strings.Lines(log) {
		if m := copyNotTakenRE.FindStringSubmatch(l); m != nil {
			missing[m[1]+m[2]] = true
		}
	}
	for l := range strings.Lines(log) {
		if m := copyLateRE.FindStringSubmatch(l); m != nil && missing[m[1]] {
			delete(missing, m[1])
			late++
		}
	}
	return len(missing), late
}

const (
	// atATime is how many copies go before the other device has to have the last
	// of them. In a small group a device waits for the answers of 12 things at
	// once, and a copy that a newer one replaces before its turn goes to nobody:
	// with fewer on their way each of them goes.
	atATime = 8
	// neverComes is when the last of them is lost. A connection ends after 15
	// seconds of silence, and nothing goes again over the next one.
	neverComes = time.Minute
)

var (
	lastCopyRE = regexp.MustCompile(`last ([0-9a-f]{64})\n`)
	hasCopyRE  = regexp.MustCompile(`has ([0-9a-f]{64})\n`)
)

// copiesTo makes copies copies of 60 KB on a, atATime of them at once, and waits
// until b has the last of each lot, for as long as it can still come, within most
// in all. So a computer that holds one of the two up makes it slower and not fail.
func copiesTo(ctx context.Context, a, b *Device, copies int, most time.Duration) error {
	end := time.Now().Add(most)
	const file = "/tmp/cbbbench-lot"
	makes, err := startTalk(ctx, a, `while read n; do for i in $(seq $n); do head -c 45000 /dev/urandom | base64 -w0 >`+file+`; cbb copy <`+file+` || exit 1; done; echo "last $(sha256sum <`+file+` | cut -c1-64)"; done`)
	if err != nil {
		return err
	}
	defer makes.close()
	gets, err := startTalk(ctx, b, `while read want; do until [ "$(cbb paste 2>/dev/null | sha256sum | cut -c1-64)" = "$want" ]; do sleep 0.05; done; echo "has $want"; done`)
	if err != nil {
		return err
	}
	defer gets.close()
	for done := 0; done < copies; {
		n := min(atATime, copies-done)
		if err := makes.say(strconv.Itoa(n)); err != nil {
			return err
		}
		last, err := makes.see(lastCopyRE, time.Until(end))
		if err != nil {
			return err
		}
		done += n
		if err := gets.say(last[1]); err != nil {
			return err
		}
		if _, err := gets.see(hasCopyRE, min(neverComes, time.Until(end)), makes); err != nil {
			return fmt.Errorf("copy %d of %d of %s did not reach %s: %w", done, copies, a.Name, b.Name, err)
		}
	}
	return nil
}

// slowPeer (D14): a device whose peer stops reading holds a few of the copies
// it makes, not all of them, and ends the connection after 15 seconds of silence;
// its log says that nobody took them, and the peer, back, gets the next copy.
func slowPeer(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D14-queue/"
	// The copies are 60 KB each, 60 MB together; 4 MiB of them may wait.
	const copies, holds = 1000, 24
	g := fleetGroup(ctx, r, f, "fleet/D14-queue", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	script := fmt.Sprintf(`for i in $(seq 1 %d); do head -c 45000 /dev/urandom | base64 -w0 | cbb copy || exit 1; done`, copies)
	var before int
	if r.Do(p+"connected", func() error {
		// The same copies with a peer that reads: what the service holds then
		// has nothing to do with the peer. It gets every one of them, also
		// when the computer holds it up for a while.
		const most = 3 * time.Minute
		start := time.Now()
		if err := copiesTo(ctx, a, b, copies, most); err != nil {
			return err
		}
		if err := syncs(ctx, g, a, b, "before", timeout); err != nil {
			return err
		}
		if err := oneLink(ctx, a, b, nil, timeout); err != nil {
			return err
		}
		late := 0
		err := eventually(ctx, max(timeout, most-time.Since(start)), func() error {
			logs, err := docker(ctx, "logs", "--since", start.UTC().Format(time.RFC3339Nano), a.Container)
			if err != nil {
				return err
			}
			var lost int
			if lost, late = copiesLost(logs); lost > 0 {
				return fmt.Errorf("%d of the %d copies of %s did not reach %s, which was there all the time", lost, copies, a.Name, b.Name)
			}
			return nil
		})
		if err != nil {
			return err
		}
		if late > 0 {
			r.Note(p+"connected", fmt.Sprintf("%d of %d copies reached %s later than %s waits for the answer", late, copies, b.Name, a.Name))
		}
		before, err = memoryOf(ctx, a)
		return err
	}) != nil {
		return
	}
	text := "cbb-bench " + g.run + " while the peer read nothing"
	r.Case("fleet/D14-frozen-peer", func() error {
		ip, err := fleetIP(ctx, b)
		if err != nil {
			return err
		}
		start := time.Now()
		if err := signalService(ctx, b, "STOP"); err != nil {
			return err
		}
		defer func() { _ = signalService(context.WithoutCancel(ctx), b, "CONT") }()
		if _, err := RunFor(ctx, a, script, "", 3*time.Minute); err != nil {
			return err
		}
		after, err := memoryOf(ctx, a)
		if err != nil {
			return err
		}
		_, _ = fmt.Fprintf(r.out, "%s's service holds %d MiB after %d copies that %s did not read, %d MiB before\n", a.Name, after, copies, b.Name, before)
		if after > before+holds {
			return fmt.Errorf("%s holds the copies that %s does not read: %d MiB, %d MiB before", a.Name, b.Name, after, before)
		}
		if err := Copy(ctx, a, text); err != nil {
			return err
		}
		// The kernel of the frozen one goes on taking connections, so the
		// socket does not tell; the log does.
		return eventually(ctx, 30*time.Second, func() error {
			logs, err := docker(ctx, "logs", "--since", start.UTC().Format(time.RFC3339Nano), a.Container)
			if err != nil {
				return err
			}
			if !strings.Contains(logs, "the connection with "+ip+" is closed: it is silent") {
				return fmt.Errorf("%s did not end the connection to %s, which reads nothing", a.Name, b.Name)
			}
			if !strings.Contains(logs, notTaken) {
				return fmt.Errorf("the log of %s does not say that %s, which reads nothing, has no copy", a.Name, b.Name)
			}
			return nil
		})
	})
	r.Case("fleet/D14-catches-up", func() error {
		if err := online(ctx, a, b, true, time.Minute); err != nil {
			return err
		}
		return syncs(ctx, g, a, b, "after the peer read again", 2*timeout)
	})
}

// servicePID is the process ID of d's cbb service.
func servicePID(ctx context.Context, d *Device) (string, error) {
	out, err := Run(ctx, d, `for p in /proc/[0-9]*; do [ "$(cat $p/comm 2>/dev/null)" = cbb ] && tr '\0' ' ' <$p/cmdline | grep -q 'cbb service' && echo ${p#/proc/}; done; true`, "")
	if err != nil {
		return "", err
	}
	if f := strings.Fields(out); len(f) == 1 {
		return f[0], nil
	}
	return "", fmt.Errorf("%s runs %d cbb services", d.Name, len(strings.Fields(out)))
}

// floodScript opens n TCP connections to addr that send nothing, waits a
// second, and prints how many the far side closed and how many are still
// open; it then holds the open ones for hold seconds.
func floodScript(addr string, n, hold int) string {
	host, port, _ := strings.Cut(addr, ":")
	return fmt.Sprintf(`fds=""
for i in $(seq 1 %d); do exec {fd}<>/dev/tcp/%s/%s || exit 1; fds="$fds $fd"; done
sleep 1
closed=0; open=0
for fd in $fds; do if read -t 0.2 -u $fd x; then closed=$((closed+1)); else rc=$?; if [ $rc -gt 128 ]; then open=$((open+1)); else closed=$((closed+1)); fi; fi; done
echo "closed $closed open $open"
sleep %d`, n, host, port, hold)
}

// flood opens n idle connections from d to addr, holds those that stay for hold
// seconds, and returns how many stayed.
func flood(ctx context.Context, d *Device, addr string, n, hold int) (int, error) {
	out, err := RunFor(ctx, d, "bash", floodScript(addr, n, hold), time.Minute)
	if err != nil {
		return 0, err
	}
	var closed, open int
	if _, err := fmt.Sscanf(strings.TrimSpace(out), "closed %d open %d", &closed, &open); err != nil || closed+open != n {
		return 0, fmt.Errorf("the flood printed %q", out)
	}
	return open, nil
}

// handshakeSlots (D13): of idle strangers at the port at most 4 of one address
// stay, and 16 in all; the devices already connected keep syncing, and once the
// strangers' 10 seconds are over a device connects again. A service out of file
// descriptors takes no connection, says so in its log, and recovers once some
// are free.
func handshakeSlots(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D13-handshakes/"
	const ofOne, inAll = 4, 16
	g := fleetGroup(ctx, r, f, "fleet/D13-handshakes", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	a, b := g.members[0], g.members[1]
	var addr string
	strangers := make([]*Device, 5)
	if r.Do(p+"connected", func() error {
		ip, err := fleetIP(ctx, a)
		addr = ip + ":8764"
		if err != nil {
			return err
		}
		for i := range strangers {
			if strangers[i], err = f.addServer(ctx, f.net, nil, "exec sleep infinity"); err != nil {
				return err
			}
		}
		return syncs(ctx, g, a, b, "before", timeout)
	}) != nil {
		return
	}
	r.Case("fleet/D13-one-address", func() error {
		open, err := flood(ctx, strangers[0], addr, 40, 0)
		if err == nil && open != ofOne {
			err = fmt.Errorf("of 40 idle connections of one address %s kept %d, not %d", a.Name, open, ofOne)
		}
		return err
	})
	r.Case("fleet/D13-many-addresses", func() error {
		// Synchronized by what they hold: each keeps its own for 8 seconds, and
		// the sync comes while they do.
		type kept struct {
			open int
			err  error
		}
		done := make(chan kept, len(strangers))
		for _, s := range strangers {
			go func() {
				open, err := flood(ctx, s, addr, 8, 8)
				done <- kept{open, err}
			}()
		}
		err := eventually(ctx, 8*time.Second, func() error {
			out, err := Run(ctx, a, "ss -tnH state established sport = :8764 | wc -l", "")
			if n, _ := strconv.Atoi(strings.TrimSpace(out)); err == nil && n < inAll {
				err = fmt.Errorf("%s holds %d connections, not %d", a.Name, n, inAll)
			}
			return err
		})
		if err == nil {
			err = syncs(ctx, g, a, b, "while the port is full", 5*time.Second)
		}
		all := 0
		for range strangers {
			k := <-done
			all += k.open
			err = errors.Join(err, k.err)
		}
		if err == nil && all != inAll {
			err = fmt.Errorf("of the idle connections of %d addresses %s kept %d, not %d", len(strangers), a.Name, all, inAll)
		}
		return err
	})
	r.Case("fleet/D13-connects-after", func() error {
		if err := signalService(ctx, b, "KILL"); err != nil {
			return err
		}
		return syncs(ctx, g, a, b, "after the flood", 2*timeout)
	})
	r.Case("fleet/D13-out-of-descriptors", func() error {
		pid, err := servicePID(ctx, a)
		if err != nil {
			return err
		}
		out, err := Run(ctx, a, "ls /proc/"+pid+"/fd | wc -l; prlimit --nofile --output SOFT,HARD --noheadings --pid "+pid, "")
		if err != nil {
			return err
		}
		f := strings.Fields(out)
		if len(f) != 3 {
			return fmt.Errorf("prlimit printed %q", out)
		}
		var used int
		if _, err := fmt.Sscan(f[0], &used); err != nil {
			return fmt.Errorf("prlimit printed %q", out)
		}
		// Below what it holds, so that no descriptor it closes meanwhile
		// leaves room for another: accepting fails.
		if _, err := Run(ctx, a, fmt.Sprintf("prlimit --pid %s --nofile=%d:%s", pid, used-2, f[2]), ""); err != nil {
			return err
		}
		restore := func() {
			_, _ = Run(context.WithoutCancel(ctx), a, fmt.Sprintf("prlimit --pid %s --nofile=%s:%s", pid, f[1], f[2]), "")
		}
		defer restore()
		open, err := flood(ctx, strangers[0], addr, 20, 2)
		if err != nil {
			return err
		}
		logs, err := docker(ctx, "logs", "--tail", "200", a.Container)
		if err != nil {
			return err
		}
		if !strings.Contains(logs, "the port takes no connection: ") {
			return fmt.Errorf("%s did not log running out of file descriptors (%d of 20 connections stayed)", a.Name, open)
		}
		restore()
		if err := signalService(ctx, b, "KILL"); err != nil {
			return err
		}
		return syncs(ctx, g, a, b, "after running out of file descriptors", 2*timeout)
	})
}
