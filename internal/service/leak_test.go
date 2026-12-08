// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"fmt"
	"os"
	"testing"

	"github.com/HunterEwok/cbb/internal/leakcheck"
)

// TestMain has the cbb the tests start speak English, whose texts they
// read, whatever the language of this computer (internal/l10n); and fails
// the package's tests when a goroutine outlives them, the mDNS browser the
// tests share stopped first.
func TestMain(m *testing.M) {
	// The tests' computers keep their keys in files, which a root never
	// makes admins (D-151); a test build's root does here. A computer with
	// its Hub setting on makes itself a hub at the project's forwarder; the
	// tests make their hubs one by one, at their own forwarders, and the
	// test that a computer is a hub by itself turns it on again.
	for k, v := range map[string]string{"CBB_LANG": "en", "CBB_TEST_ADMIN_IN_FILE": "yes", "CBB_TEST_AUTO_HUB": "off"} {
		if err := os.Setenv(k, v); err != nil {
			_, _ = fmt.Fprintln(os.Stderr, err)
			os.Exit(1)
		}
	}
	leakcheck.Main(m, stopBrowse)
}
