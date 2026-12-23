// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package clip holds what the helper's and the desktop's clipboards share
// about a copy: the largest text, and the types, limits and names of its
// images and files (docs/protocol.md, section 1).
// The member that syncs the copies is the Rust core's.
package clip

// MaxText is the largest text, in bytes, that the group carries.
const MaxText = 1 << 20
