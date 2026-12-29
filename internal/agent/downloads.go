// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package agent

import "path/filepath"

// Downloads is the folder where the agent saves the files that other
// devices send to this one: CBB in the user's downloads. "" saves none, and
// they wait for cbb paste -o.
func Downloads() string {
	dir := downloads()
	if dir == "" {
		return ""
	}
	return filepath.Join(dir, "CBB")
}
