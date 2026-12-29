// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"maps"
	"math/rand/v2"
	"slices"
	"strings"
	"sync"
	"time"
)

// FleetSuite runs the catalogue's cases that need many devices or faults the
// real devices must not see, on members in containers on the controller
// (fleet.go). Every group it makes is thrown away with its containers, so
// nothing is revoked at the end. size is the number of members of the "many
// members" case (E3).
func FleetSuite(ctx context.Context, r *Report, cbb, reportDir string, size int, timeout time.Duration) {
	cleanFleet(ctx)
	var f *Fleet
	if r.Do("fleet/setup", func() error {
		var err error
		f, err = NewFleet(ctx, cbb)
		return err
	}) != nil {
		return
	}
	defer f.Close(ctx)
	f.journal(ctx, r, reportDir)

	var runs []suiteRun
	for _, s := range []suiteRun{
		{"G1-new", func() { makeGroup(ctx, r, f) }},
		{"G3-ways", func() { joinWays(ctx, r, f, timeout) }},
		{"G5-window", func() { pairingWindow(ctx, r, f) }},
		{"G5-late", func() { lateCodes(ctx, r, f) }},
		{"G20-roles", func() { roles(ctx, r, f, timeout) }},
		{"G23-removal", func() { removal(ctx, r, f, timeout) }},
		{"G47-carried", func() { carried(ctx, r, f, timeout) }},
		{"G45-leaving", func() { leaving(ctx, r, f, timeout) }},
		{"G46-closing", func() { closing(ctx, r, f, timeout) }},
		{"G26-recovery", func() { recovery(ctx, r, f, timeout) }},
		{"G26-back", func() { movesBack(ctx, r, f, timeout) }},
		{"G26-again", func() { movesAgain(ctx, r, f, timeout) }},
		{"G26-slept", func() { sleptThrough(ctx, r, f, timeout) }},
		{"G26-behind", func() { behindCopy(ctx, r, f, timeout) }},
		{"G26-stranger", func() { strangerTakesOver(ctx, r, f, timeout) }},
		{"G42-rejoin", func() { rejoin(ctx, r, f, timeout) }},
		{"G43-two-groups", func() { sideBySide(ctx, r, f, timeout) }},
		{"Y12-partition", func() { partition(ctx, r, f, timeout) }},
		{"Y16-line", func() { line(ctx, r, f, timeout) }},
		{"M6-new-device", func() { modes(ctx, r, f, timeout) }},
		{"D15-junk", func() { junk(ctx, r, f, timeout) }},
		{"E5-local-clients", func() { localClients(ctx, r, f) }},
		{"E9-restarts", func() { restarts(ctx, r, f, timeout) }},
		{"T2-tmux", func() { tmuxPaste(ctx, r, f, timeout) }},
		{"G25-offline", func() { offline(ctx, r, f, timeout) }},
		{"G33-at-once", func() { atOnce(ctx, r, f, timeout) }},
		{"S24-stolen-state", func() { stolenState(ctx, r, f, timeout) }},
		{"M4-mode-kept", func() { modeKept(ctx, r, f, timeout) }},
		{"M8-sync-off", func() { syncOffHere(ctx, r, f, timeout) }},
		{"M9-mute", func() { muteFromAfar(ctx, r, f, timeout) }},
		{"M10-ttl", func() { lifetimes(ctx, r, f, timeout) }},
		{"G4-paths", func() { joinPaths(ctx, r, f, timeout) }},
		{"G7-two-at-once", func() { twoAtOnce(ctx, r, f) }},
		{"D2-one-connection", func() { oneConnection(ctx, r, f, timeout) }},
		{"D6-networks", func() { knownNetworks(ctx, r, f, timeout) }},
		{"D12-heartbeats", func() { heartbeats(ctx, r, f, timeout) }},
		{"I19-no-network", func() { noNetworkAtStart(ctx, r, f, timeout) }},
		{"U8-disk-full", func() { diskFull(ctx, r, f, timeout) }},
		{"U7-damaged", func() { damagedRecords(ctx, r, f, timeout) }},
		{"U13-second-instance", func() { secondInstance(ctx, r, f, timeout) }},
		{"Q6-actions", func() { quickActions(ctx, r, f, timeout) }},
		{"G49-invitation", func() { invitations(ctx, r, f, timeout) }},
		{"Y37-mailbox", func() { mailboxes(ctx, r, f, timeout) }},
		{"Y34-hidden-memory", func() { hiddenMemory(ctx, r, f, timeout) }},
		{"D10-wan", func() { wanSide(ctx, r, f) }},
		{"Y36-joined-later", func() { joinedLater(ctx, r, f, timeout) }},
		{"E1-latency", func() { latency(ctx, r, f, timeout) }},
		{"E2-throughput", func() { throughput(ctx, r, f, timeout) }},
		{"E4-big", func() { bigTransfers(ctx, r, f, timeout) }},
		{"O2-files", func() { files(ctx, r, f, timeout) }},
		{"U2-cli", func() { commandLine(ctx, r, f) }},
		{"Y20-fresh", func() { freshness(ctx, r, f, timeout) }},
		{"U11-socket", func() { controlSocket(ctx, r, f) }},
		{"T17-tv", func() { tvRemote(ctx, r, f, timeout) }},
		{"D17-mdns", func() { mdnsRecords(ctx, r, f, timeout) }},
		{"D14-queue", func() { slowPeer(ctx, r, f, timeout) }},
		{"D13-handshakes", func() { handshakeSlots(ctx, r, f, timeout) }},
		{"Y15-duplicates", func() { duplicates(ctx, r, f, timeout) }},
		{"G16-broken-joining", func() { brokenJoining(ctx, r, f, timeout) }},
		{"G40-random-walk", func() { randomWalk(ctx, r, f, timeout) }},
		{"D11-dial-back", func() { dialBack(ctx, r, f, timeout) }},
		{"S21-stranger", func() { stranger(ctx, r, f, timeout) }},
		{"S20-fuzz", func() { fuzzing(ctx, r, f, timeout) }},
		{"K11-file-keys", func() { fileKeys(ctx, r, f, timeout) }},
		{"G41-matrix", func() { joinMatrix(ctx, r, f, timeout) }},
		{"I8-update", func() { updates(ctx, r, f, timeout) }},
		{"O9-cache", func() { cache(ctx, r, f, timeout) }},
		{"U9-small", func() { smallDevice(ctx, r, f, timeout) }},
		{"D9-subnets", func() { acrossSubnets(ctx, r, f, timeout) }},
		{"O14-router", func() { routerMedia(ctx, r, f, timeout) }},
		{"E12-budgets", func() { budgetsCase(ctx, r, f, timeout) }},
		{"E3-many", func() { manyMembers(ctx, r, f, size, timeout) }},
		{"E10-soak", func() { soak(ctx, r, f, timeout) }},
	} {
		if scenario(s.name) {
			runs = append(runs, s)
		}
	}
	unknownScenarios(r)
	for i, s := range runs {
		if ctx.Err() != nil {
			return
		}
		r.Progress(i+1, len(runs), s.name)
		f.scenario("fleet/" + s.name)
		r.Whole("fleet/"+s.name, s.run)
	}
}

// suiteRun is one scenario of the fleet.
type suiteRun struct {
	name string
	run  func()
}

// scenarios limits the fleet and time suites to the scenarios that
// -scenario names, each true once a suite has it; none given runs them all.
var scenarios map[string]bool

// scenario reports whether the scenario name runs.
func scenario(name string) bool {
	if len(scenarios) == 0 {
		return true
	}
	if _, named := scenarios[name]; !named {
		return false
	}
	scenarios[name] = true
	return true
}

// unknownScenarios fails for each name of -scenario that no suite has, so that a
// mistyped one does not pass by running nothing.
func unknownScenarios(r *Report) {
	for _, name := range slices.Sorted(maps.Keys(scenarios)) {
		if !scenarios[name] {
			r.Case("scenario/"+name, func() error { return errors.New("no scenario has this name") })
		}
	}
}

// fleetGroup starts n new members and forms a group of them, the first as
// its root, every one in the sync mode shared (R2).
func fleetGroup(ctx context.Context, r *Report, f *Fleet, suite string, n int, env ...string) *benchGroup {
	return fleetGroupOn(ctx, r, f, f.net, suite, n, env...)
}

// fleetGroupOn is fleetGroup on the network net.
func fleetGroupOn(ctx context.Context, r *Report, f *Fleet, net, suite string, n int, env ...string) *benchGroup {
	ds := make([]*Device, n)
	if r.Do(suite+"/start", func() error {
		errs := make([]error, n)
		var wg sync.WaitGroup
		for i := range n {
			wg.Add(1)
			go func() {
				defer wg.Done()
				ds[i], errs[i] = f.AddOn(ctx, net, env...)
			}()
		}
		wg.Wait()
		return errors.Join(errs...)
	}) != nil {
		return nil
	}
	ds[0].Roles = []string{"member", "main"}
	return formGroup(ctx, r, suite, ds)
}

// fails runs a command that must fail and checks its message as R6 says.
func fails(ctx context.Context, r *Report, name string, d *Device, ec errorCase) {
	r.Case(name, func() error { return errorShown(ctx, d, ec) })
}

// succeeds runs a command that must succeed and print want.
func succeeds(ctx context.Context, d *Device, cmd, stdin, want string) error {
	out, err := Run(ctx, d, cmd, stdin)
	if err != nil {
		return err
	}
	if !strings.Contains(out, want) {
		return fmt.Errorf("%s printed %q, not %q", firstLine(cmd), firstLine(out), want)
	}
	return nil
}

// errNotListed: cbb status answered, and has no line of the device.
var errNotListed = errors.New("not listed")

// statusRow is the line of a device in the devices list of cbb status on d, which
// ends with its ID; other lines may begin with its name as well.
func statusRow(ctx context.Context, d *Device, name string) (string, error) {
	out, err := Run(ctx, d, "cbb status", "")
	if err != nil {
		return "", err
	}
	for _, l := range strings.Split(out, "\n") {
		if fs := strings.Fields(l); strings.HasPrefix(l, name+" ") && deviceIDRE.MatchString(fs[len(fs)-1]) {
			return l, nil
		}
	}
	return "", fmt.Errorf("%s: %s: %w", d.Name, name, errNotListed)
}

// listsAs waits until every member lists the device name with the mark (an
// empty mark: listed at all), or, with gone, no longer lists it.
func listsAs(ctx context.Context, members []*Device, name, mark string, gone bool, timeout time.Duration) error {
	for _, m := range members {
		if err := eventually(ctx, timeout, func() error {
			row, err := statusRow(ctx, m, name)
			if gone {
				if err == nil {
					return fmt.Errorf("%s still lists %s: %s", m.Name, name, row)
				}
				if errors.Is(err, errNotListed) {
					return nil
				}
				return err
			}
			if err == nil && !strings.Contains(row, mark) {
				err = fmt.Errorf("%s lists %s as %q, without %q", m.Name, name, row, mark)
			}
			return err
		}); err != nil {
			return err
		}
	}
	return nil
}

// rejoin (G42): a removed device joins again under its name, as it is and with
// its state deleted, each time with a new device ID; the old ID stays out.
func rejoin(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G42-rejoin/"
	g := fleetGroup(ctx, r, f, "fleet/G42-rejoin", 3)
	if g == nil || len(g.members) < 3 {
		return
	}
	root, m, d := g.members[0], g.members[1], g.members[2]
	old := map[string]bool{}
	removes := func() error {
		id, err := deviceOf(ctx, d)
		if err != nil {
			return err
		}
		old[id] = true
		if _, err := Run(ctx, root, "cbb remove "+id, ""); err != nil {
			return err
		}
		return overFor(ctx, d, wasRemoved, timeout)
	}
	joins := func(what string) error {
		if _, err := pairOne(ctx, root, d); err != nil {
			return err
		}
		id, err := deviceOf(ctx, d)
		if err != nil {
			return err
		}
		if old[id] {
			return fmt.Errorf("%s joined again with its old device ID", d.Name)
		}
		if err := setMode(ctx, d, "shared"); err != nil {
			return err
		}
		for _, x := range []*Device{root, m} {
			out, err := Run(ctx, x, "cbb status", "")
			if err != nil {
				return err
			}
			for gone := range old {
				if strings.Contains(out, gone) {
					return fmt.Errorf("%s lists the old device ID of %s", x.Name, d.Name)
				}
			}
		}
		return syncs(ctx, g, d, m, "after joining again "+what, timeout)
	}
	r.Case(p+"removed", removes)
	r.Case(p+"joins-again", func() error { return joins("as it is") })
	r.Case(p+"removed-again", removes)
	r.Case(p+"state-deleted", func() error {
		if _, err := Run(ctx, d, "rm -rf /var/lib/cbb/*", ""); err != nil {
			return err
		}
		if _, err := docker(ctx, "restart", "-t", "1", d.Container); err != nil {
			return err
		}
		return errors.Join(inNoGroup(ctx, d), joins("with its state deleted"))
	})
}

// sideBySide (G43, S13): two groups on one network keep apart.
func sideBySide(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/G43-two-groups/"
	a := fleetGroup(ctx, r, f, "fleet/G43-a", 2)
	b := fleetGroup(ctx, r, f, "fleet/G43-b", 2)
	if a == nil || b == nil || len(a.members) < 2 || len(b.members) < 2 {
		return
	}
	r.Case(p+"apart", func() error {
		ta := "cbb-bench " + a.run + " group a"
		tb := "cbb-bench " + b.run + " group b"
		if err := Copy(ctx, a.members[0], ta); err != nil {
			return err
		}
		if err := Copy(ctx, b.members[0], tb); err != nil {
			return err
		}
		if err := arrives(ctx, a.members[1], ta, timeout); err != nil {
			return err
		}
		if err := arrives(ctx, b.members[1], tb, timeout); err != nil {
			return err
		}
		if _, err := statusRow(ctx, a.members[0], b.members[0].Name); err == nil {
			return errors.New("group a lists a device of group b")
		}
		return nil
	})
}

// partition (Y12): the group split in two halves that each copy. Without a
// server each half keeps its text when they are together again, for a copy goes
// out once, and the next one is everywhere. With a server that both halves reach,
// the split is none for the texts: the later one wins at once.
func partition(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Y12-partition/"
	g := fleetGroup(ctx, r, f, "fleet/Y12-partition", 5)
	if g == nil || len(g.members) < 5 {
		return
	}
	main, left, right := g.members[0], g.members[1:3], g.members[3:]
	split := func(left, right []*Device) error {
		for _, a := range left {
			for _, b := range right {
				if err := cut(ctx, a, b); err != nil {
					return err
				}
			}
		}
		// Silent for 15 s, a connection ends.
		time.Sleep(20 * time.Second)
		return nil
	}
	copies := func(what string) (l, r string, err error) {
		l, r = "cbb-bench "+g.run+" left "+what, "cbb-bench "+g.run+" right "+what
		if err := Copy(ctx, left[0], l); err != nil {
			return l, r, err
		}
		time.Sleep(time.Second)
		return l, r, Copy(ctx, right[0], r)
	}
	with := append([]*Device{main}, left...)
	r.Case(p+"each-half", func() error {
		if err := split(with, right); err != nil {
			return errors.Join(err, heal(ctx, g.members...))
		}
		tl, tr, err := copies("without a server")
		err = errors.Join(err, arrives(ctx, left[1], tl, timeout), arrives(ctx, right[1], tr, timeout))
		// A copy goes to no device that comes later.
		time.Sleep(10 * time.Second)
		if err := errors.Join(err, heal(ctx, g.members...)); err != nil {
			return err
		}
		if err := online(ctx, left[0], right[0], true, time.Minute); err != nil {
			return err
		}
		return errors.Join(notArrives(ctx, left[1], tr, 5*time.Second), notArrives(ctx, right[1], tl, 5*time.Second))
	})
	r.Case(p+"next-everywhere", func() error {
		for _, m := range g.members[1:] {
			if err := online(ctx, main, m, true, time.Minute); err != nil {
				return err
			}
		}
		text := "cbb-bench " + g.run + " after the split"
		if err := Copy(ctx, main, text); err != nil {
			return err
		}
		return sameTextIs(ctx, g.members, text, timeout)
	})
	if r.Do(p+"server", func() error {
		_, err := serverOn(ctx, f, g)
		return err
	}) != nil {
		return
	}
	r.Case(p+"over-the-server", func() error {
		if err := split(left, right); err != nil {
			return errors.Join(err, heal(ctx, g.members...))
		}
		_, last, err := copies("over the server")
		return errors.Join(err, sameTextIs(ctx, g.members, last, time.Minute), heal(ctx, g.members...))
	})
}

// sameTextIs waits until every member holds text.
func sameTextIs(ctx context.Context, members []*Device, text string, timeout time.Duration) error {
	for _, m := range members {
		if err := arrives(ctx, m, text, timeout); err != nil {
			return err
		}
	}
	return nil
}

// line (Y16): five members in a line, where each reaches only its neighbours, and
// no server: a copy goes to those that its device reaches, and nobody passes it
// on; once all see each other again, the next one is everywhere.
func line(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/Y16-line/"
	g := fleetGroup(ctx, r, f, "fleet/Y16-line", 5)
	if g == nil || len(g.members) < 5 {
		return
	}
	ms := g.members
	defer func() { _ = heal(ctx, ms...) }()
	if r.Do(p+"cut", func() error {
		for i := range ms {
			for j := i + 2; j < len(ms); j++ {
				if err := cut(ctx, ms[i], ms[j]); err != nil {
					return err
				}
			}
		}
		for _, m := range ms[2:] {
			if err := online(ctx, ms[0], m, false, time.Minute); err != nil {
				return err
			}
		}
		return online(ctx, ms[0], ms[1], true, time.Minute)
	}) != nil {
		return
	}
	r.Case(p+"neighbours", func() error {
		text := "cbb-bench " + g.run + " along the line"
		if err := Copy(ctx, ms[0], text); err != nil {
			return err
		}
		if err := arrives(ctx, ms[1], text, timeout); err != nil {
			return err
		}
		for _, m := range ms[2:] {
			if err := staysAway(ctx, m, text); err != nil {
				return err
			}
		}
		return nil
	})
	r.Case(p+"all-again", func() error {
		if err := heal(ctx, ms...); err != nil {
			return err
		}
		for _, m := range ms[1:] {
			if err := online(ctx, ms[0], m, true, time.Minute); err != nil {
				return err
			}
		}
		text := "cbb-bench " + g.run + " to all of the line"
		if err := Copy(ctx, ms[0], text); err != nil {
			return err
		}
		return sameTextIs(ctx, ms, text, timeout)
	})
}

// modes (M3, M6): the clipboard of a new device goes with the group's from the
// start; with sync off cbb paste there prints the text that came before.
func modes(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/M6-new-device/"
	g := fleetGroup(ctx, r, f, "fleet/M6-new-device", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	var d *Device
	r.Case(p+"syncs", func() error {
		var err error
		if d, err = f.Add(ctx); err != nil {
			return err
		}
		if _, err := pairOne(ctx, g.main, d); err != nil {
			return err
		}
		return succeeds(ctx, d, "cbb sync", "", "Sync is on")
	})
	if d == nil {
		return
	}
	r.Case(p+"M3-paste-prints-last", func() error {
		text := "cbb-bench " + g.run + " before sync is off"
		if err := Copy(ctx, g.main, text); err != nil {
			return err
		}
		if err := arrives(ctx, d, text, timeout); err != nil {
			return err
		}
		if err := succeeds(ctx, d, "cbb sync off", "", "Sync is off"); err != nil {
			return err
		}
		later := "cbb-bench " + g.run + " to a device with sync off"
		if err := Copy(ctx, g.main, later); err != nil {
			return err
		}
		if err := notArrives(ctx, d, later, 10*time.Second); err != nil {
			return err
		}
		return arrives(ctx, d, text, timeout)
	})
}

// junk (D15, S14): garbage on the member port leaves the service unharmed.
func junk(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/D15-junk/"
	g := fleetGroup(ctx, r, f, "fleet/D15-junk", 2)
	if g == nil || len(g.members) < 2 {
		return
	}
	var stranger *Device
	if r.Do(p+"stranger", func() error {
		var err error
		stranger, err = f.Add(ctx)
		return err
	}) != nil {
		return
	}
	ip, err := fleetIP(ctx, g.main)
	if err != nil {
		r.Case(p+"address", func() error { return err })
		return
	}
	for name, cmd := range map[string]string{
		"random-bytes": "head -c 65536 /dev/urandom >&3",
		"plain-http":   `printf 'GET / HTTP/1.1\r\nHost: x\r\n\r\n' >&3`,
		"tls-hello":    `printf '\026\003\001\002\000\001\000\001\374\003\003' >&3; head -c 600 /dev/zero >&3`,
		"huge-frame":   `printf '\377\377\377\377' >&3; head -c 1048576 /dev/zero >&3`,
	} {
		r.Case(p+name, func() error {
			// bash's /dev/tcp; a refused or reset connection is what
			// the case expects, so only the member's health counts.
			_, _ = Run(ctx, stranger, "timeout 10 bash -c "+shellQuote("exec 3<>/dev/tcp/"+ip+"/8764; "+cmd+"; sleep 1"), "")
			if _, err := Run(ctx, g.main, "cbb status", ""); err != nil {
				return err
			}
			text := fmt.Sprintf("cbb-bench %s after %s", g.run, name)
			if err := Copy(ctx, g.members[1], text); err != nil {
				return err
			}
			return arrives(ctx, g.main, text, timeout)
		})
	}
}

// localClients (E5): a hundred cbb status at once on one member all answer.
func localClients(ctx context.Context, r *Report, f *Fleet) {
	r.Case("fleet/E5-local-clients", func() error {
		d, err := f.Add(ctx)
		if err != nil {
			return err
		}
		out, err := RunFor(ctx, d, `fail=0; for i in $(seq 100); do cbb status >/dev/null 2>&1 & done; for j in $(jobs -p); do wait $j || fail=$((fail+1)); done; echo failed $fail`, "", 2*time.Minute)
		if err != nil {
			return err
		}
		if strings.TrimSpace(out) != "failed 0" {
			return fmt.Errorf("of 100 cbb status at once, %s", strings.TrimSpace(out))
		}
		return nil
	})
}

// restarts (E9): members killed at random while the others copy; the group
// ends on one text.
func restarts(ctx context.Context, r *Report, f *Fleet, timeout time.Duration) {
	const p = "fleet/E9-restarts/"
	g := fleetGroup(ctx, r, f, "fleet/E9-restarts", 5)
	if g == nil || len(g.members) < 5 {
		return
	}
	ms := g.members
	r.Case(p+"chaos", func() error {
		stop := time.Now().Add(60 * time.Second)
		var wg sync.WaitGroup
		var errs []error
		var mu sync.Mutex
		wg.Add(1)
		go func() {
			defer wg.Done()
			for time.Now().Before(stop) {
				d := ms[1+rand.IntN(len(ms)-1)]
				_, _ = Run(ctx, d, fleetKill, "")
				time.Sleep(10 * time.Second)
			}
		}()
		for i := 0; time.Now().Before(stop); i++ {
			d := ms[rand.IntN(len(ms))]
			if err := Copy(ctx, d, fmt.Sprintf("cbb-bench %s chaos %d", g.run, i)); err != nil {
				mu.Lock()
				errs = append(errs, err)
				mu.Unlock()
			}
			time.Sleep(time.Second)
		}
		wg.Wait()
		// Copies on a member being killed may fail; the group must not.
		if len(errs) > 20 {
			return fmt.Errorf("%d copies failed: %w", len(errs), errs[0])
		}
		return nil
	})
	r.Case(p+"converge", func() error {
		for _, d := range ms {
			if err := eventually(ctx, 30*time.Second, func() error {
				_, err := Run(ctx, d, "cbb status", "")
				return err
			}); err != nil {
				return err
			}
		}
		text := "cbb-bench " + g.run + " after the chaos"
		if err := Copy(ctx, ms[0], text); err != nil {
			return err
		}
		for _, d := range ms[1:] {
			if err := arrives(ctx, d, text, 2*timeout); err != nil {
				return err
			}
		}
		return nil
	})
}

// manyMembers (E3): one group of size members; all join and see each other
// online, a copy reaches all, half are removed and the rest still sync.
func manyMembers(ctx context.Context, r *Report, f *Fleet, size int, timeout time.Duration) {
	const p = "fleet/E3-many/"
	if size < 4 {
		r.Skip(p, "-fleet-size is under 4")
		return
	}
	g := fleetGroup(ctx, r, f, "fleet/E3-many", size)
	if g == nil || len(g.members) < size {
		return
	}
	if r.Do(p+"all-online", func() error { return allOnline(ctx, g.members, 2*time.Minute) }) != nil {
		return
	}
	text := "cbb-bench " + g.run + " to many"
	r.Case(p+"copy", func() error { return Copy(ctx, g.members[1], text) })
	spread(ctx, r, p+"arrives/", g.members, g.members[1], text, 3*timeout)
	half := g.members[size/2:]
	r.Case(p+"remove-half", func() error {
		for _, d := range half {
			if _, err := Run(ctx, g.main, "cbb remove "+d.Name, ""); err != nil {
				return err
			}
		}
		return nil
	})
	rest := g.members[:size/2]
	text2 := "cbb-bench " + g.run + " to the rest"
	r.Case(p+"copy-rest", func() error { return Copy(ctx, rest[len(rest)-1], text2) })
	spread(ctx, r, p+"rest/", rest, rest[len(rest)-1], text2, 2*timeout)
}
