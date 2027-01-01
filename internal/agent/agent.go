// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package agent links a user session's clipboard with the service on a Mac
// and on Windows, through the system's pasteboard; on Windows it is the
// remote paste target too, and on both it runs the quick actions of the
// session. cbb-helper runs it for cbb agent (docs/design.md, "The service
// and its helper").
package agent

import (
	"context"
	"errors"
	"os"
	"path/filepath"

	"github.com/HunterEwok/cbb/internal/actions"
	"github.com/HunterEwok/cbb/internal/connector"
	"github.com/HunterEwok/cbb/internal/pasteboard"
)

// Run links this session's clipboard with the service at socket until ctx
// ends or the service goes. It returns at once, with no error, when
// another agent links this session already.
func Run(ctx context.Context, socket string, logf func(string, ...any)) error {
	if !first() {
		logf("cbb: another agent links this session's clipboard already")
		return nil
	}
	if err := letServiceQuery(); err != nil {
		logf("cbb: the service may not see who runs this agent, so it gets no remote pastes or quick actions: %v", err)
	}
	b := pasteboard.General()
	if _, _, err := b.Read(); errors.Is(err, pasteboard.ErrUnsupported) {
		return err
	}
	w := pasteboard.NewWatch(b)
	return connector.Run(ctx, connector.Config{Socket: socket, Board: w, Target: target(w), Actor: actions.Session(), Commands: true, Files: ReceivedFiles(), Downloads: Downloads(), Logf: logf})
}

// ReceivedFiles is the folder where the agent keeps the files that another
// device pastes here, a folder for each paste, in the user's cache:
// ~/Library/Caches on a Mac, %LocalAppData% on Windows. "" takes no files.
func ReceivedFiles() string {
	dir, err := os.UserCacheDir()
	if err != nil {
		return ""
	}
	return filepath.Join(dir, "cbb", "received")
}
