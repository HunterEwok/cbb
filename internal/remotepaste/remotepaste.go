// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package remotepaste reads the switches of remote paste that a member's own
// user sets (design.md, "Remote paste"), for the helper that types a paste.
// The Rust cbb writes them, and cleans, limits and logs the pastes.
package remotepaste

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
)

// Settings are the switches of remote paste on a device, which only its own
// user turns on: On lets the group's admins paste, Enter lets a paste press
// Enter, Console lets it reach text consoles and root's tmux, and
// NoLockCheck lets a target paste where it cannot tell whether the session
// is locked, which it otherwise refuses.
type Settings struct {
	On          bool `json:"on"`
	Enter       bool `json:"enter,omitempty"`
	Console     bool `json:"console,omitempty"`
	NoLockCheck bool `json:"no_lock_check,omitempty"`
}

// settingsFile holds the settings in the state directory.
const settingsFile = "paste-receive"

// Load reads the settings from dir: all off when there are none.
func Load(dir string) (Settings, error) {
	var s Settings
	b, err := os.ReadFile(filepath.Join(dir, settingsFile))
	if errors.Is(err, os.ErrNotExist) {
		return s, nil
	}
	if err != nil {
		return s, err
	}
	if err := json.Unmarshal(b, &s); err != nil {
		return Settings{}, fmt.Errorf("%s: %w", settingsFile, err)
	}
	return s, nil
}
