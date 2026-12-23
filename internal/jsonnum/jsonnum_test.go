// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package jsonnum

import "testing"

// Integer takes an integer in its one form and says where it ends.
func TestInteger(t *testing.T) {
	for s, end := range map[string]int{
		"0": 1, "-1": 2, "12,": 2, "9223372036854775807]": 19, "-9223372036854775808": 20,
		"-0": 0, "1.0": 0, "1e3": 0, "1E3": 0, "01": 0, "-": 0, "": 0, "x": 0, "9223372036854775808": 0,
	} {
		if got, err := Integer([]byte(s), 0); got != end || (err == nil) != (end > 0) {
			t.Errorf("Integer(%q) = %d, %v; want %d", s, got, err, end)
		}
	}
}
