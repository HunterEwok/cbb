// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import "testing"

func TestCheckLogLines(t *testing.T) {
	for _, src := range []string{
		"    log(&format!(\"cbb: cannot reach {who}\"));\n",
		"    (self.log)(&format!(\"x {}\", a));\n",
		"    node.logf(&format!(\"x\"));\n",
		"    events.log( &format!(\"x\"));\n",
		"    log_line(&format!(\"x\"));\n",
		"    log(\n        &format!(\"x\"),\n    );\n",
	} {
		if got := checkLogLines("member/src/node.rs", []byte(src)); len(got) != 1 {
			t.Errorf("%q: %q", src, got)
		}
	}
	for _, src := range []string{
		"    log(&cbb_core::said!(\"cbb: cannot reach {who}\"));\n",
		"    let s = format!(\"x {}\", a);\n",
		"    catalog(&format!(\"x\"));\n",
	} {
		if got := checkLogLines("member/src/node.rs", []byte(src)); len(got) != 0 {
			t.Errorf("%q: %q", src, got)
		}
	}
	bad := []byte("    log(&format!(\"x\"));\n")
	if got := checkLogLines("mailbox/src/server.rs", bad); len(got) != 1 {
		t.Errorf("the server: %q", got)
	}
	for _, name := range []string{"core/src/x.rs", "member/src/a.go", "tools/x.rs"} {
		if got := checkLogLines(name, bad); len(got) != 0 {
			t.Errorf("%s: %q", name, got)
		}
	}
	inTest := []byte("fn f() {}\n\n#[cfg(test)]\nmod tests {\n    fn t() { log(&format!(\"x\")); }\n}\n")
	if got := checkLogLines("member/src/node.rs", inTest); len(got) != 0 {
		t.Errorf("a line in the tests: %q", got)
	}
}
