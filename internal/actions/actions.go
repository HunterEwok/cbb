// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package actions is the Go side of a member's quick actions (design.md,
// "Quick actions"), which the Rust cbb decides on: the agent's part, which
// runs a preset in the user's session (Session) or a command the user set
// as that user (OwnCommandAllowed, RunCommand).
package actions

import (
	"context"
	"fmt"
	"os/exec"
	"path/filepath"
	"time"
)

// The presets: lock the screen, sleep, reboot, shut down, cancel a reboot
// or shutdown that is pending, restart the service, and switch the layout
// the computer's Bluetooth keyboard types in to the next one, after the
// device it types on switched its own.
const (
	Lock     = "lock"
	Sleep    = "sleep"
	Reboot   = "reboot"
	Shutdown = "shutdown"
	Cancel   = "cancel-shutdown"
	Restart  = "restart"
	Layout   = "keyboard-layout"
)

// CommandWait bounds how long the agent waits for an action's program to
// end, inside the service's wait for the result.
const CommandWait = 15 * time.Second

// RunCommand runs an action's program, without a shell, and waits for it
// up to CommandWait; only its exit status comes back.
func RunCommand(ctx context.Context, command []string) error {
	ctx, cancel := context.WithTimeout(ctx, CommandWait)
	defer cancel()
	cmd := exec.CommandContext(ctx, command[0], command[1:]...)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = nil, nil, nil
	err := cmd.Run()
	if ctx.Err() != nil {
		return fmt.Errorf("%s ran longer than %v; an action starts longer work in the background", filepath.Base(command[0]), CommandWait)
	}
	return err
}

// Refusal says why a member does not run an action; its reason goes to the
// sender as it is.
type Refusal struct{ Reason string }

func (r *Refusal) Error() string { return r.Reason }
