// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"sync"
	"time"
)

// journalMax is how much of a device's log is kept; its end says the most.
const journalMax = 5 << 20

// linkRE is a link with a secret in it: of an invitation, a code or a server.
var linkRE = regexp.MustCompile(`cbb://[^\s"]{16,}`)

// textRE is the beginning of what the cases copy.
var textRE = regexp.MustCompile(`cbb-bench \d{8}T\d{6}-`)

// secrets are the texts of a run that no log may show: what was copied and
// pasted, the invitations and the recovery keys.
type secrets struct {
	mu   sync.Mutex
	seen map[string]string
}

// said has those of this run.
var said secrets

// note keeps the beginning of text, which is of the kind what. A short text,
// such as an answer to a question, says nothing.
func (s *secrets) note(what, text string) {
	text = strings.TrimSpace(strings.TrimPrefix(text, "cbb://join#"))
	text, _, _ = strings.Cut(text, "\n")
	if len(text) < 16 {
		return
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.seen == nil {
		s.seen = map[string]string{}
	}
	s.seen[text[:min(len(text), 64)]] = what
}

// in says which kind of a secret log shows, or "" when it shows none.
func (s *secrets) in(log string) string {
	if linkRE.MatchString(log) {
		return "a link with a secret"
	}
	if textRE.MatchString(log) {
		return "a text of the run"
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	for text, what := range s.seen {
		if strings.Contains(log, text) {
			return what
		}
	}
	return ""
}

// lastBytes is the end of log, from the beginning of a line, in at most limit
// bytes.
func lastBytes(log string, limit int) string {
	if len(log) <= limit {
		return log
	}
	_, rest, _ := strings.Cut(log[len(log)-limit:], "\n")
	return rest
}

// scenario begins the scenario name: the containers that start from now on are
// its devices.
func (f *Fleet) scenario(name string) {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.now, f.first = name, len(f.members)
}

// journal has r keep the logs of a scenario's devices when a case of it fails,
// and what cbb status says on each at that moment, before the containers go:
// in dir/devices/SCENARIO. Without a dir nothing is kept.
func (f *Fleet) journal(ctx context.Context, r *Report, dir string) {
	if dir == "" {
		return
	}
	r.onFailure(func(c string) {
		f.mu.Lock()
		name, ds := f.now, append([]*Device(nil), f.members[f.first:]...)
		f.mu.Unlock()
		to := filepath.Join(dir, "devices", filepath.FromSlash(name))
		var wg sync.WaitGroup
		for _, d := range ds {
			wg.Add(1)
			go func() {
				defer wg.Done()
				if err := keepDevice(context.WithoutCancel(ctx), d, to, strings.ReplaceAll(c, "/", "_")); err != nil {
					r.add(Case{Name: c + "/journal-" + d.Name, Failure: err.Error()})
				}
			}()
		}
		wg.Wait()
	})
}

// systemdState is how a container with systemd stands: docker's log of it is
// empty, so this alone says why the system does not come up.
func systemdState(ctx context.Context, d *Device) string {
	var b strings.Builder
	part := func(what, out string, err error) {
		fmt.Fprintf(&b, "== %s\n%s\n", what, strings.TrimSpace(out))
		if err != nil {
			fmt.Fprintln(&b, err)
		}
	}
	out, err := docker(ctx, "inspect", d.Container)
	part("docker inspect", out, err)
	for _, c := range []string{"systemctl status --no-pager", "systemctl list-jobs --no-pager", "systemctl --failed --no-pager", "journalctl -b -n 300 --no-pager"} {
		out, err := RunFor(ctx, d, c, "", 20*time.Second)
		part(c, out, err)
	}
	return b.String()
}

// keepDevice writes the log of d and its status at the end of the case c. One
// with a secret in it is a mistake of cbb, and is not kept.
func keepDevice(ctx context.Context, d *Device, dir, c string) error {
	logs, err := docker(ctx, "logs", "-t", "--tail", "50000", d.Container)
	if err != nil {
		return err
	}
	status, err := RunFor(ctx, d, "cbb status", "", 20*time.Second)
	if err != nil {
		// A container that is off, or a server, has none.
		status += "\n" + err.Error() + "\n"
	}
	if err := os.MkdirAll(dir, 0o700); err != nil {
		return err
	}
	files := map[string]string{d.Name + ".log": logs, c + "." + d.Name + ".status.txt": status}
	if d.Systemd {
		files[c+"."+d.Name+".systemd.txt"] = systemdState(ctx, d)
	}
	for name, text := range files {
		if what := said.in(text); what != "" {
			return fmt.Errorf("%s of %s shows %s, so it is not kept", name, d.Name, what)
		}
		if err := os.WriteFile(filepath.Join(dir, name), []byte(lastBytes(text, journalMax)), 0o600); err != nil {
			return err
		}
	}
	return nil
}
