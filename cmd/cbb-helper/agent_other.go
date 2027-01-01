// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build !darwin && !windows

package main

import "github.com/HunterEwok/cbb/internal/helper"

// serveAgent adds nothing: the agent of this system is cbb's own.
func serveAgent(*helper.Server) {}
