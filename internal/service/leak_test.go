// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"testing"

	"github.com/HunterEwok/cbb/internal/leakcheck"
)

// TestMain fails the package's tests when a goroutine outlives them; the
// mDNS browser the tests share stops first.
func TestMain(m *testing.M) { leakcheck.Main(m, stopBrowse) }
