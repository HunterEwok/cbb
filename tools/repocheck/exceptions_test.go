// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"os"
	"os/exec"
	"strings"
	"testing"
	"time"
	_ "time/tzdata" // The zones of TestCheckExceptionsElsewhere, on Windows too.
)

// withToday moves the date the review dates are checked against.
func withToday(t *testing.T, day string) {
	t.Helper()
	d, err := time.Parse("2006-01-02", day)
	if err != nil {
		t.Fatal(err)
	}
	old := today
	today = func() time.Time { return d }
	t.Cleanup(func() { today = old })
}

// longPage is a page one line longer than a documentation page may be.
var longPage = []byte(strings.Repeat("a\n", docPageLines+1))

func TestScanExceptions(t *testing.T) {
	files := map[string][]byte{
		"a/x_test.go": []byte("package a\n\nfunc TestOne(t *testing.T) {\n\tif x {\n\t\tt.Skip(\"no x\")\n\t}\n\tt.Skipf(\"%s\", y)\n}\n" +
			"\nfunc bench(r *runner) { r.Skip(\"a bench case, not a test\") }\n"),
		"a/lib.rs": []byte("#[test]\n#[ignore = \"slow\"]\nfn slow_one() {}\n" +
			"#[cfg_attr(miri, ignore = \"slow [there]\")]\nfn slow_there() {}\n#[cfg_attr(miri, doc = \"a, ignore\")]\nfn runs() {}\n" +
			"#[allow(clippy::too_many_arguments, reason = \"one act\")]\nfn f() {}\n#![allow(dead_code, clippy::panic)]\n"),
		"a/s.sh":             []byte("# shellcheck disable=SC2086 # words\necho $x\n# a work" + "around for the old shell\n"),
		"a/leak.go":          []byte("var o = []goleak.Option{\n\tgoleak.IgnoreAnyFunction(\"x.y.func1\"),\n\tgoleak.IgnoreTopFunction( \"x.z\"),\n}\n"),
		"a/A.kt":             []byte("@Suppress(\"DEPRECATION\")\nfun f() {}\n"),
		"a/src/test/T.kt":    []byte("class T {\n    @Before fun setUp() { assumeTrue(\"set\", ok) }\n    @Ignore @Test fun later() {}\n}\n"),
		"a/gen.pb.swift":     []byte("// DO NOT EDIT.\n// swiftlint:disable all\n"),
		"third_party/x/y.go": []byte("package y\n\nfunc TestY(t *testing.T) { t.Skip(\"theirs\") }\n"),
		"docs/a.md":          []byte("t.Skip( in a page, a work" + "around\n"),
		".github/dependabot.yml": []byte("updates:\n  - package-ecosystem: cargo\n    ignore:\n      # why\n      - dependency-name: \"libc\"\n" +
			"        versions: [\"0.2.190\"]\n    groups:\n      all:\n        patterns: [\"*\"]\n  - package-ecosystem: npm\n    allow:\n      - dependency-name: \"left\"\n"),
		"osv-scanner.toml":        []byte("[[IgnoredVulns]]\nid = \"RUSTSEC-1\"\nreason = \"r\"\n"),
		"deny.toml":               []byte("[sources]\nallow-git = [\"https://example.org/x\"]\n"),
		".github/workflows/w.yml": []byte("jobs:\n  a:\n    continue-on-error: true\n  b:\n    continue-on-error: false\n"),
		"docs/long.md":            longPage,
		"docs/short.md":           longPage[:docPageLines*2],
		"README.md":               longPage,
		"CHANGELOG.md":            longPage,
		"site/docs/ru/long.md":    longPage,
		"tools/x/README.md":       longPage,
	}
	got, err := scanExceptions(files)
	if err != nil {
		t.Fatal(err)
	}
	want := map[exceptionKey]int{
		{"go-skip", "a/x_test.go", "TestOne"}:                           2,
		{"rust-ignore", "a/lib.rs", "slow_one"}:                         1,
		{"rust-ignore", "a/lib.rs", "slow_there"}:                       1,
		{"rust-allow", "a/lib.rs", "clippy::too_many_arguments"}:        1,
		{"rust-allow", "a/lib.rs", "dead_code"}:                         1,
		{"rust-allow", "a/lib.rs", "clippy::panic"}:                     1,
		{"lint", "a/s.sh", "shellcheck SC2086"}:                         1,
		{"workaround", "a/s.sh", "work" + "around"}:                     1,
		{"lint", "a/A.kt", "Suppress DEPRECATION"}:                      1,
		{"goleak", "a/leak.go", "x.y.func1"}:                            1,
		{"goleak", "a/leak.go", "x.z"}:                                  1,
		{"kotlin-skip", "a/src/test/T.kt", "setUp"}:                     1,
		{"kotlin-skip", "a/src/test/T.kt", "later"}:                     1,
		{"dependabot", ".github/dependabot.yml", "libc"}:                1,
		{"osv", "osv-scanner.toml", "RUSTSEC-1"}:                        1,
		{"deny-git", "deny.toml", "https://example.org/x"}:              1,
		{"ci-continue", ".github/workflows/w.yml", "continue-on-error"}: 1,
		{"long-page", "docs/long.md", "lines"}:                          1,
		{"long-page", "README.md", "lines"}:                             1,
	}
	for k, n := range want {
		if got[k] != n {
			t.Errorf("%s: %d, want %d", k, got[k], n)
		}
	}
	for k, n := range got {
		if _, ok := want[k]; !ok {
			t.Errorf("unexpected %s: %d", k, n)
		}
	}
}

// TestCheckExceptionsElsewhere runs TestCheckExceptions where the day begins
// before UTC's and after it: the day of a review is the same everywhere. The
// decoder of the file takes the time zone at the start of the program.
func TestCheckExceptionsElsewhere(t *testing.T) {
	for _, zone := range []string{"Etc/GMT-14", "Etc/GMT+12"} {
		cmd := exec.Command(os.Args[0], "-test.run=^TestCheckExceptions$")
		cmd.Env = append(os.Environ(), "TZ="+zone)
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Errorf("%s: %v\n%s", zone, err, out)
		}
	}
}

func TestCheckExceptions(t *testing.T) {
	withToday(t, "2027-01-10")
	code := []byte("package a\n\nfunc TestOne(t *testing.T) { t.Skip(\"no x\") }\n\nfunc TestTwo(t *testing.T) { t.Skip(\"no y\") }\n")
	list := func(entries string) map[string][]byte {
		return map[string][]byte{"a/x_test.go": code, exceptionsFile: []byte(entries)}
	}
	ok := `[[exception]]
kind = "go-skip"
file = "a/x_test.go"
what = "TestOne"
reason = "needs x"
runs = "CI job x"
review = 2027-01-10

[[exception]]
kind = "go-skip"
file = "a/x_test.go"
what = "TestTwo"
reason = "needs y"
runs = "CI job y"
review = 2027-06-01
`
	if got := checkExceptions(list(ok)); len(got) != 0 {
		t.Fatalf("checkExceptions = %q, want nothing", got)
	}
	// A MobSF finding is found in CI, not in the files: its entry stands
	// with no place, but still needs its reason and date.
	mobsf := "\n[[exception]]\nkind = \"mobsf\"\nfile = \"apps/android/app\"\nwhat = \"code r f\"\nreason = \"r\"\nreview = 2027-06-01\n"
	if got := checkExceptions(list(ok + mobsf)); len(got) != 0 {
		t.Errorf("a MobSF finding: %q", got)
	}
	if got := strings.Join(checkExceptions(list(ok+strings.Replace(mobsf, `reason = "r"`, "", 1))), "\n"); !strings.Contains(got, "no reason") {
		t.Errorf("a MobSF finding without a reason: %q", got)
	}
	cases := []struct {
		name, entries, want string
	}{
		{"unlisted", strings.SplitN(ok, "\n\n", 2)[0], "a/x_test.go: go-skip TestTwo: 1 not in exceptions.toml"},
		{"no reason", strings.Replace(ok, `reason = "needs x"`, `reason = ""`, 1), "TestOne): no reason"},
		{"no runs", strings.Replace(ok, `runs = "CI job x"`, ``, 1), "TestOne): no runs"},
		{"passed", strings.Replace(ok, "2027-01-10", "2027-01-09", 1), "review date 2027-01-09 has passed"},
		{"no date", strings.Replace(ok, "review = 2027-01-10", "", 1), "TestOne): no review date"},
		{"count", strings.Replace(ok, `what = "TestOne"`, "what = \"TestOne\"\ncount = 2", 1), "TestOne): lists 2, the file has 1"},
		{"gone", ok + "\n[[exception]]\nkind = \"go-skip\"\nfile = \"a/x_test.go\"\nwhat = \"TestThree\"\nreason = \"r\"\nruns = \"r\"\nreview = 2027-06-01\n", "TestThree): lists 1, the file has 0"},
		{"twice", ok + "\n[[exception]]\nkind = \"go-skip\"\nfile = \"a/x_test.go\"\nwhat = \"TestOne\"\nreason = \"r\"\nruns = \"r\"\nreview = 2027-06-01\n", "TestOne): listed twice"},
		{"kind", ok + "\n[[exception]]\nkind = \"maybe\"\nfile = \"a\"\nwhat = \"b\"\nreason = \"r\"\nreview = 2027-06-01\n", "(a: maybe b): unknown kind"},
		{"field", strings.Replace(ok, `reason = "needs x"`, "reason = \"needs x\"\nwhy = \"x\"", 1), "unknown fields"},
	}
	for _, c := range cases {
		got := strings.Join(checkExceptions(list(c.entries)), "\n")
		if !strings.Contains(got, c.want) {
			t.Errorf("%s: checkExceptions = %q, want %q", c.name, got, c.want)
		}
	}
	if got := checkExceptions(map[string][]byte{}); len(got) != 1 || !strings.Contains(got[0], "missing") {
		t.Errorf("without the file: %q", got)
	}
}

func TestDraftExceptions(t *testing.T) {
	files := map[string][]byte{
		"a/x_test.go":  []byte("package a\n\nfunc TestOne(t *testing.T) { t.Skip(\"a\"); t.Skip(\"b\") }\n"),
		"a/lib.rs":     []byte("#[allow(dead_code)]\nfn f() {}\n"),
		exceptionsFile: []byte("[[exception]]\nkind = \"rust-allow\"\nfile = \"a/lib.rs\"\nwhat = \"dead_code\"\nreason = \"r\"\nreview = 2027-06-01\n"),
	}
	got, err := draftExceptions(files)
	if err != nil {
		t.Fatal(err)
	}
	want := "[[exception]]\nkind = \"go-skip\"\nfile = \"a/x_test.go\"\nwhat = \"TestOne\"\ncount = 2\nreason = \"\"\nruns = \"\"\nreview = 0000-00-00\n\n"
	if got != want {
		t.Errorf("draftExceptions =\n%s\nwant\n%s", got, want)
	}
}
