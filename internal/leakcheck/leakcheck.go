// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package leakcheck fails a package's tests when a goroutine outlives them
// (roadmap item 44): a leaked goroutine holds a connection, a timer or memory
// in the running program too. The packages run it from their TestMain.
package leakcheck

import (
	"testing"

	"go.uber.org/goleak"
)

// Main runs the package's tests and fails them when a goroutine is left
// over at the end. Each of stop runs after the tests and before the check:
// it ends what the package's tests share between them, such as one mDNS
// browser for all of them.
func Main(m *testing.M, stop ...func()) {
	goleak.VerifyTestMain(stopping{m, stop})
}

// stopping runs the tests, then the package's stop functions.
type stopping struct {
	m    *testing.M
	stop []func()
}

func (s stopping) Run() int {
	code := s.m.Run()
	for _, f := range s.stop {
		f()
	}
	return code
}
