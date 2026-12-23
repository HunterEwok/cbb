// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package benchtime tells the bench's time-scaled build
// (docs/maintainers/testbench-catalogue.md, section 0.1, "time"), made with
// `-tags benchtime`, from every other one, so that its version says what it
// is. The clock and the scale are the Rust cbb's (member/src/benchtime.rs).
package benchtime

// Enabled reports whether this is the time-scaled build.
func Enabled() bool { return enabled }
