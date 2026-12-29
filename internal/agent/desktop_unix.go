// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux || freebsd

package agent

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"syscall"
	"time"

	"github.com/HunterEwok/cbb/internal/connector"
	"github.com/HunterEwok/cbb/internal/desktop"
)

// runDesktop is the agent on a Linux desktop: it opens the session's
// clipboard through Wayland or X11, and opens it again when the display
// connection drops.
func runDesktop(ctx context.Context, socket string, logf func(string, ...any)) error {
	if !lockAgent() {
		logf("cbb: another agent links this session's clipboard already")
		return nil
	}
	backoff := firstWait
	failures := 0
	for ctx.Err() == nil {
		b, how, err := desktop.Open(logf)
		if err != nil {
			// The session is gone, or not there yet: try a few times, then
			// give up, so a connector does not outlive its session.
			if failures++; failures > 10 {
				return err
			}
		} else {
			failures, backoff = 0, firstWait
			logf("cbb: linked the clipboard through %s", how)
			err = connector.Run(ctx, connector.Config{Socket: socket, Board: b, Commands: true, Files: ReceivedFiles(), Downloads: Downloads(), Logf: logf})
			_ = b.Close()
			if err == nil || !errors.Is(err, connector.ErrBoardGone) {
				return nil
			}
			logf("cbb: %v; opening the display again", err)
		}
		select {
		case <-ctx.Done():
		case <-time.After(backoff):
		}
		backoff = min(2*backoff, 30*time.Second)
	}
	return nil
}

// firstWait is the first wait before the display is opened again; each
// failure doubles it, up to 30 seconds.
var firstWait = time.Second

// lockAgent reports whether this is the user's only agent: the user unit
// and the autostart entry may both start one. The lock lasts as long as
// the process; without a runtime directory, running twice beats not
// running.
func lockAgent() bool {
	dir := os.Getenv("XDG_RUNTIME_DIR")
	if dir == "" {
		return true
	}
	f, err := os.OpenFile(filepath.Join(dir, "cbb-agent.lock"), os.O_RDWR|os.O_CREATE, 0o600)
	if err != nil {
		return true
	}
	if err := syscall.Flock(int(f.Fd()), syscall.LOCK_EX|syscall.LOCK_NB); err != nil {
		_ = f.Close()
		return !errors.Is(err, syscall.EWOULDBLOCK)
	}
	agentLockFile = f // kept open, and so locked, until the process ends
	return true
}

var agentLockFile *os.File
