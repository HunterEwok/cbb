// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import "testing"

func TestCheckClock(t *testing.T) {
	read := []byte("fn f() {\n    let t = std::time::SystemTime::now();\n}\n")
	for _, name := range []string{"member/src/node.rs", "mailbox/src/server.rs"} {
		if got := checkClock(name, read); len(got) != 1 {
			t.Errorf("%s: a wall clock read past the one clock: %q", name, got)
		}
	}
	for _, name := range []string{"member/src/uptime.rs", "mailbox/src/clock.rs", "member/src/service/tests.rs", "core/src/x.rs", "member/src/a.go"} {
		if got := checkClock(name, read); len(got) != 0 {
			t.Errorf("%s: %q", name, got)
		}
	}
	inTest := []byte("fn f() {}\n\n#[cfg(test)]\nmod tests {\n    fn t() { let _ = SystemTime::now(); }\n}\n")
	if got := checkClock("member/src/node.rs", inTest); len(got) != 0 {
		t.Errorf("a read in the tests: %q", got)
	}
}
