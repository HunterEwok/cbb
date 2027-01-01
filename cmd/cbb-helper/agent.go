// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build darwin || windows

package main

import (
	"os"

	"github.com/HunterEwok/cbb/internal/agent"
	"github.com/HunterEwok/cbb/internal/helper"
)

// serveAgent adds the session's agent.
func serveAgent(s *helper.Server) { s.HandleAgent(os.Stderr, agent.Run) }
