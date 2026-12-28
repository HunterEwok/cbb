// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"fmt"
	"os/exec"
	"regexp"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"time"
)

// Members with systemd (the installer's and the feed's cases, I1 to I12): a
// container that boots systemd, as a Linux computer does, with no cbb until
// the case installs one from a release archive with install.sh or get.sh.
// Its /tmp is the image's, not the tmpfs Debian 13 mounts there, so that
// what docker cp puts there is what the container sees.
const systemdImage = "cbbbench-systemd:4"

const systemdDockerfile = `FROM debian:stable-slim
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends systemd systemd-sysv dbus iproute2 iptables nftables procps curl ca-certificates openssl tmux ufw avahi-daemon avahi-utils && rm -rf /var/lib/apt/lists/*
RUN systemctl mask tmp.mount
STOPSIGNAL SIGRTMIN+3
CMD ["/sbin/init"]
`

// AddSystemd starts a container that boots systemd on the network net and
// waits until the system runs.
func (f *Fleet) AddSystemd(ctx context.Context, net string) (*Device, error) {
	if _, err := docker(ctx, "image", "inspect", systemdImage); err != nil {
		c := exec.CommandContext(ctx, "docker", "build", "-q", "-t", systemdImage, "-")
		c.Stdin = strings.NewReader(systemdDockerfile)
		if out, err := c.CombinedOutput(); err != nil {
			return nil, fmt.Errorf("cannot build the image with systemd: %w: %s", err, out)
		}
	}
	f.mu.Lock()
	f.n++
	n := f.n
	f.mu.Unlock()
	name := fmt.Sprintf("%s-%02d", f.run, n)
	args := []string{"run", "-d", "--name", name, "--hostname", fmt.Sprintf("m%02d", n),
		"--network", net, "--label", fleetMark, "--label", ownerLabel + "=" + owner(), "--cpu-shares", strconv.Itoa(fleetShares),
		// systemd as PID 1 needs the cgroups and a /run of its own, and a
		// console to say why it does not come up.
		"-t",
		"--privileged", "--cgroupns=host", "-v", "/sys/fs/cgroup:/sys/fs/cgroup:rw",
		"--tmpfs", "/run", "--tmpfs", "/run/lock"}
	if fleetCoverDir != "" {
		// The unit's environment does not reach the service; the case
		// that wants coverage adds GOCOVERDIR to cbb.env.
		args = append(args, "-v", fleetCoverDir+":/cover")
	}
	if _, err := docker(ctx, append(args, systemdImage)...); err != nil {
		return nil, err
	}
	d := &Device{Name: fmt.Sprintf("m%02d", n), OS: "fleet", Clipboard: "none", Container: name, Roles: []string{"member"}, Network: net, Systemd: true}
	f.mu.Lock()
	f.members = append(f.members, d)
	f.mu.Unlock()
	return d, boots(ctx, d, 2*time.Minute)
}

// boots waits until systemd on d runs. The machine gives one user so many
// inotify instances, and the systemds of all containers share them: one that
// gets none ends as it begins, and is started again until others leave some.
func boots(ctx context.Context, d *Device, timeout time.Duration) error {
	ended := 0
	return eventually(ctx, timeout, func() error {
		out, err := docker(ctx, "inspect", "-f", "{{.State.Status}} {{.State.ExitCode}}", d.Container)
		if err != nil {
			return err
		}
		if state := strings.TrimSpace(out); strings.HasPrefix(state, "exited") {
			ended++
			said, _ := docker(ctx, "logs", "--tail", "4", d.Container)
			why := fmt.Errorf("systemd on %s ended %d times as it began; it %s and said: %s", d.Name, ended, state, plain(said))
			if ended == 1 {
				fmt.Println("NOTE", why)
			}
			if _, err := docker(ctx, "start", d.Container); err != nil {
				return errors.Join(why, err)
			}
			return why
		}
		out, err = Run(ctx, d, "systemctl is-system-running", "")
		if s := strings.TrimSpace(out); s != "running" && s != "degraded" {
			return fmt.Errorf("systemd on %s is %q: %w", d.Name, s, err)
		}
		return nil
	})
}

// plain is what a terminal showed, in one line and without its colors.
func plain(s string) string {
	return strings.Join(strings.Fields(colors.ReplaceAllString(s, "")), " ")
}

var colors = regexp.MustCompile(`\x1b\[[0-9;?]*[A-Za-z]`)

// installArchive copies the release archive in dir to d and runs its
// install.sh with flags, and returns what it printed, and the end of the
// service's log when it failed.
func installArchive(ctx context.Context, d *Device, dir, flags string) (string, error) {
	if _, err := docker(ctx, "cp", dir+"/cbb-linux-"+goarchOf()+".tar.gz", d.Container+":/tmp/cbb.tar.gz"); err != nil {
		return "", err
	}
	return RunFor(ctx, d, "cd /tmp && rm -rf cbb && tar xzf cbb.tar.gz && sh cbb/packaging/linux/install.sh "+flags+" cbb/cbb || { journalctl -u cbb -n 12 --no-pager -o cat; exit 1; }", "", 3*time.Minute)
}

// runsVersion waits until the service on d answers with version.
func runsVersion(ctx context.Context, d *Device, version string) error {
	return eventually(ctx, 30*time.Second, func() error {
		out, err := Run(ctx, d, "cbb status", "")
		if err != nil {
			return err
		}
		// The first line names the version, bare or as "cbb vX.Y.Z (...)".
		words := strings.Fields(firstLine(out))
		if !slices.Contains(words, version) && !slices.Contains(words, "v"+version) {
			return fmt.Errorf("%s runs %q, not %s", d.Name, firstLine(out), version)
		}
		return nil
	})
}

// goarchOf is the controller's CPU, which the fleet's containers share.
func goarchOf() string { return runtime.GOARCH }
