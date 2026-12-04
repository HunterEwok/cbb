// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"os"
	"testing"
)

// TestMain has the cbb the tests start speak English, whose texts they
// read, whatever the language of this computer (internal/l10n).
func TestMain(m *testing.M) {
	if err := os.Setenv("CBB_LANG", "en"); err != nil {
		panic(err)
	}
	os.Exit(m.Run())
}
