// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"fmt"
	"os"
	"path/filepath"
	"testing"
	"time"
)

// testClock is the clock of a service under test, in a file which the
// service reads each time, so that a test can move the wall clock while the
// service runs (member/src/uptime.rs). Only a cbb built with the feature
// testhooks reads the file, never a release's.
type testClock struct {
	file  string
	ahead time.Duration
}

func newTestClock(t *testing.T) *testClock {
	t.Helper()
	c := &testClock{file: filepath.Join(t.TempDir(), "clock")}
	c.nextSecond(t)
	return c
}

// nextSecond moves the clock two seconds on, for the limit of one paste or
// action a second from one device: the next one comes as a person's would,
// without the test waiting.
func (c *testClock) nextSecond(t *testing.T) {
	t.Helper()
	c.ahead += 2 * time.Second
	if err := os.WriteFile(c.file, []byte(fmt.Sprintf("%d 0", c.ahead.Milliseconds())), 0o600); err != nil {
		t.Fatal(err)
	}
}

// env is the service's environment for the clock.
func (c *testClock) env() string { return "CBB_TEST_AHEAD_FILE=" + c.file }
