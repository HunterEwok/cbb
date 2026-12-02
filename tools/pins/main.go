// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command pins checks the tool versions that the workflows and build
// scripts write out by hand, which Dependabot does not see (it covers the
// actions, Go modules, crates, Gradle, npm and Swift packages): qemu, zig,
// the ESP32 toolchain, z88dk, the cargo tools CI installs, the pinned
// nightly Rust, Xray-core (whose tags are not versions Go modules accept,
// so go.mod pins a tag's commit and names the tag in a comment), the Go
// modules that go.mod pins at a commit and the code copied under
// third_party, whose newer versions Dependabot never proposes, the ESP32
// firmware's esp-hal commit, and so on. For each pin it asks the tool's own registry or
// release page for its latest stable version and prints one line; it
// exits 1 when a pin is behind, when one tool is pinned at two versions,
// when the pinned nightly Rust is older than -nightly-days, when a module or
// copy is more than -lag-days behind a newer version upstream, or when the
// esp-hal commit is older than -esp-days, so that the
// weekly run of the pins workflow fails and mails the maintainer. As
// Dependabot's cooldown, a version counts only once it has been out for
// -cooldown days: a release that turns out bad is mostly withdrawn in its
// first days.
//
// Usage:
//
//	go run ./tools/pins [-cooldown 7] [-nightly-days 60] [-lag-days 30] [-esp-days 90]
//
// GH_TOKEN, when set, is sent to GitHub's API, whose limit without a
// token is 60 requests an hour.
package main

import (
	"context"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"time"
)

// pin is one hand-written version: where it is written and where its
// latest version is published.
type pin struct {
	name string
	// re finds the version in the files; its last group is the version.
	re *regexp.Regexp
	// releases returns the stable versions, written as the pin writes
	// them, each with when it was published.
	releases func(ctx context.Context) ([]release, error)
	// check, when set, makes sure the files pin what the version says
	// (a commit pinned beside the tag it names).
	check func(ctx context.Context, version string, paths []string) error
}

// release is a published version.
type release struct {
	version string
	at      time.Time
}

// files are the files that carry pins.
var files = []string{
	".github/workflows/*.yml",
	"packaging/build.sh",
	"packaging/zig/requirements.txt",
	"apps/ios/xcodegen.sh",
	"packaging/mips.sh",
	"packaging/notices.sh",
	"packaging/fdroid/*.yml",
	"go.mod",
	"esp32/Cargo.toml",
	"internal/third_party/*/README.md",
	"core/src/third_party/*/README.md",
	"member/src/third_party/*/README.md",
}

var pins = []pin{
	{name: "qemu", re: regexp.MustCompile(`(?m)^\s+QEMU: "?([0-9][0-9.]*)"?\s*$`), releases: gitlabTag("qemu-project/qemu", "v")},
	{name: "zig (PyPI ziglang)", re: regexp.MustCompile(`ziglang==([0-9][^ \s]*)`), releases: pypi("ziglang")},
	{name: "cargo-zigbuild", re: regexp.MustCompile(`cargo-zigbuild==([0-9][^ \s]*)`), releases: pypi("cargo-zigbuild")},
	{name: "zizmor", re: regexp.MustCompile(`zizmor==([0-9][^ \s]*)`), releases: pypi("zizmor")},
	{name: "reuse", re: regexp.MustCompile(`reuse==([0-9][^ \s]*)`), releases: pypi("reuse")},
	{name: "typos", re: regexp.MustCompile(`typos==([0-9][^ \s]*)`), releases: pypi("typos")},
	{name: "Biome", re: regexp.MustCompile(`@biomejs/biome@([0-9][^ \s"]*)`), releases: npm("@biomejs/biome")},
	{name: "cargo-ndk", re: regexp.MustCompile(`cargo-ndk@([0-9][^ \s]*)`), releases: crate("cargo-ndk")},
	{name: "cargo-llvm-cov", re: regexp.MustCompile(`cargo-llvm-cov@([0-9][^ \s]*)`), releases: crate("cargo-llvm-cov")},
	{name: "cargo-deny", re: regexp.MustCompile(`cargo-deny@([0-9][^ \s]*)`), releases: crate("cargo-deny")},
	{name: "cargo-mutants", re: regexp.MustCompile(`cargo-mutants@([0-9][^ \s]*)`), releases: crate("cargo-mutants")},
	{name: "quint", re: regexp.MustCompile(`@informalsystems/quint@([0-9][^ \s"]*)`), releases: npm("@informalsystems/quint")},
	{name: "Rust for Xtensa (esp-rs/rust-build)", re: regexp.MustCompile(`(?m)^\s+ESP_RUST: "?([0-9][0-9.]*)"?\s*$`), releases: githubRelease("esp-rs/rust-build", "v")},
	{name: "Espressif's QEMU", re: regexp.MustCompile(`(?m)^\s+ESP_QEMU: "?(esp-develop-[0-9.]+-[0-9]+)"?\s*$`), releases: githubRelease("espressif/qemu", "")},
	{name: "espflash", re: regexp.MustCompile(`(?m)^\s+ESPFLASH: "?([0-9][0-9.]*)"?\s*$`), releases: githubRelease("esp-rs/espflash", "v")},
	{name: "z88dk", re: regexp.MustCompile(`(?m)^\s+Z88DK: "?([0-9][0-9.]*)"?\s*$`), releases: githubRelease("z88dk/z88dk", "v")},
	{name: "XcodeGen", re: regexp.MustCompile(`(?m)^xcodegen_version=([0-9][0-9.]*)\s*$`), releases: githubRelease("yonaskolb/XcodeGen", "")},
	{name: "Rust (release builds)", re: regexp.MustCompile(`(?m)^rust=([0-9][0-9.]*)\s*$`), releases: githubRelease("rust-lang/rust", "")},
	{name: "Rust (F-Droid build)", re: regexp.MustCompile(`--default-toolchain ([0-9][0-9.]*)`), releases: githubRelease("rust-lang/rust", "")},
	{name: "Xray-core (go.mod)", re: xrayRe, releases: githubTag(xrayRepo, "v"), check: xrayCommit},
	{name: "rustup (F-Droid build)", re: regexp.MustCompile(`rustup@([0-9][0-9.]*)`), releases: githubTag("rust-lang/rustup", "")},
}

// xrayRepo is Xray-core's repository; xrayRe finds the tag that go.mod
// names beside the commit it pins.
const xrayRepo = "XTLS/Xray-core"

var xrayRe = regexp.MustCompile(`(?m)^\s+github\.com/xtls/xray-core v\S+-([0-9a-f]{12}) // v([0-9][0-9.]*)\s*$`)

// modulePins are Go modules whose pins Dependabot does not follow: the
// direct requirements go.mod pins at a commit (a pseudo-version, as for a
// project with no tagged versions), and the code copied under third_party,
// whose README names the version it came from. The last group of each
// pattern is the version. Go's module proxy gives the latest version and
// when it came out; a pin is behind when that version is newer by more
// than -lag-days and has been out for the cooldown. Only the lag counts,
// not the pin's age: gVisor commits every day, amneziawg-go rarely.
// gVisor's race build on ARM64 kept its network stack from sleeping until
// a fix of August 2026, which a pin from January went without for months.
var modulePins = []struct {
	name, module string
	re           *regexp.Regexp
}{
	{"gVisor (go.mod)", "gvisor.dev/gvisor", regexp.MustCompile(`(?m)^\s+gvisor\.dev/gvisor (v\S+)\s*$`)},
	{"amneziawg-go (go.mod, internal/third_party)", "github.com/amnezia-vpn/amneziawg-go",
		regexp.MustCompile(`(?m)^\s+github\.com/amnezia-vpn/amneziawg-go (v\S+)\s*$|^(v0\.[0-9]+\.[0-9]+-0\.[0-9]{14}-[0-9a-f]{12}) \(module checksum`)},
	{"go-libpcsclite (member/src/third_party)", "github.com/gballet/go-libpcsclite", regexp.MustCompile(`go-libpcsclite at (v\S+?)\.\s`)},
	{"mote, for CPace (core/src/third_party)", "rsc.io/cmd/mote", regexp.MustCompile(`rsc\.io/cmd/mote\) (v[0-9.]*[0-9])`)},
}

// espRe finds the esp-hal commit the firmware builds; its age is the
// reminder, since Dependabot leaves esp-hal alone on purpose.
var espRe = regexp.MustCompile(`git = "https://github\.com/esp-rs/esp-hal", rev = "([0-9a-f]{40})"`)

// nightlyRe finds a pinned nightly Rust.
var nightlyRe = regexp.MustCompile(`nightly-(\d{4}-\d{2}-\d{2})`)

// found is a pin's versions in the files, each with where it is written.
type found map[string][]string

func scan(re *regexp.Regexp, paths []string) (found, error) {
	f := found{}
	for _, p := range paths {
		b, err := os.ReadFile(p)
		if err != nil {
			return nil, err
		}
		for _, m := range re.FindAllSubmatchIndex(b, -1) {
			v := string(b[m[len(m)-2]:m[len(m)-1]])
			line := 1 + strings.Count(string(b[:m[0]]), "\n")
			f[v] = append(f[v], fmt.Sprintf("%s:%d", p, line))
		}
	}
	return f, nil
}

func main() {
	nightlyDays := flag.Int("nightly-days", 60, "the oldest a pinned nightly Rust may be, in days")
	cooldown := flag.Int("cooldown", 7, "the days a new version waits before a pin counts as behind")
	lagDays := flag.Int("lag-days", 30, "the most a module or copy may be behind its newest version, in days")
	espDays := flag.Int("esp-days", 90, "the oldest the firmware's esp-hal commit may be, in days")
	flag.Parse()
	var paths []string
	for _, g := range files {
		m, err := filepath.Glob(g)
		if err != nil {
			fmt.Fprintln(os.Stderr, "pins:", err)
			os.Exit(2)
		}
		paths = append(paths, m...)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 2*time.Minute)
	defer cancel()
	bad := false
	for _, p := range pins {
		f, err := scan(p.re, paths)
		if err != nil {
			fmt.Fprintln(os.Stderr, "pins:", err)
			os.Exit(2)
		}
		if len(f) == 0 {
			fmt.Printf("FAIL %s: no pin found; the pattern no longer matches the files\n", p.name)
			bad = true
			continue
		}
		rels, err := p.releases(ctx)
		if err == nil && len(rels) == 0 {
			err = errors.New("the registry gave no stable version")
		}
		if err != nil {
			fmt.Printf("FAIL %s: the latest version: %v\n", p.name, err)
			bad = true
			continue
		}
		if p.check != nil {
			for _, v := range sortedKeys(f) {
				if err := p.check(ctx, v, paths); err != nil {
					fmt.Printf("FAIL %s: %v\n", p.name, err)
					bad = true
				}
			}
		}
		due, newest := choose(rels, time.Now().Add(-time.Duration(*cooldown)*24*time.Hour))
		latest := newest.version
		for _, v := range sortedKeys(f) {
			where := strings.Join(f[v], ", ")
			switch {
			case len(f) > 1:
				fmt.Printf("FAIL %s: pinned at %d versions; %s at %s (latest %s)\n", p.name, len(f), v, where, latest)
				bad = true
			case due.version != "" && newer(due.version, v):
				fmt.Printf("FAIL %s: %s, behind %s of %s (newest %s; %s)\n", p.name, v, due.version, due.at.Format("2006-01-02"), latest, where)
				bad = true
			case newer(latest, v):
				fmt.Printf("ok   %s: %s; %s came out %s and waits out the cooldown\n", p.name, v, latest, newest.at.Format("2006-01-02"))
			default:
				fmt.Printf("ok   %s: %s, the latest\n", p.name, v)
			}
		}
	}
	f, err := scan(nightlyRe, paths)
	if err != nil {
		fmt.Fprintln(os.Stderr, "pins:", err)
		os.Exit(2)
	}
	for _, v := range sortedKeys(f) {
		d, err := time.Parse("2006-01-02", v)
		if err != nil {
			continue
		}
		age := int(time.Since(d).Hours() / 24)
		if len(f) > 1 || age > *nightlyDays {
			fmt.Printf("FAIL nightly Rust: nightly-%s is %d days old, of %d pinned (%s)\n", v, age, len(f), strings.Join(f[v], ", "))
			bad = true
		} else {
			fmt.Printf("ok   nightly Rust: nightly-%s, %d days old\n", v, age)
		}
	}
	cutoff := time.Now().Add(-time.Duration(*cooldown) * 24 * time.Hour)
	for _, m := range modulePins {
		f, err := scanAny(m.re, paths)
		if err != nil {
			fmt.Fprintln(os.Stderr, "pins:", err)
			os.Exit(2)
		}
		if len(f) == 0 {
			fmt.Printf("FAIL %s: no pin found; the pattern no longer matches the files\n", m.name)
			bad = true
			continue
		}
		latest, err := proxyInfo(ctx, m.module, "@latest")
		if err != nil {
			fmt.Printf("FAIL %s: the latest version: %v\n", m.name, err)
			bad = true
			continue
		}
		for _, v := range sortedKeys(f) {
			where := strings.Join(f[v], ", ")
			pinned, err := proxyInfo(ctx, m.module, "@v/"+v+".info")
			if err != nil {
				fmt.Printf("FAIL %s: %s (%s): %v\n", m.name, v, where, err)
				bad = true
				continue
			}
			if behind, lag := lagging(pinned, latest, cutoff, *lagDays); len(f) > 1 || behind {
				fmt.Printf("FAIL %s: %s of %s, %d days behind %s of %s, of %d pinned (%s)\n", m.name, v,
					pinned.Time.Format("2006-01-02"), lag, latest.Version, latest.Time.Format("2006-01-02"), len(f), where)
				bad = true
			} else {
				fmt.Printf("ok   %s: %s of %s; newest %s of %s\n", m.name, v, pinned.Time.Format("2006-01-02"), latest.Version, latest.Time.Format("2006-01-02"))
			}
		}
	}
	f, err = scan(espRe, paths)
	if err != nil {
		fmt.Fprintln(os.Stderr, "pins:", err)
		os.Exit(2)
	}
	for _, rev := range sortedKeys(f) {
		var c struct {
			Commit struct {
				Committer struct {
					Date time.Time `json:"date"`
				} `json:"committer"`
			} `json:"commit"`
		}
		if err := getJSON(ctx, "https://api.github.com/repos/esp-rs/esp-hal/commits/"+rev, &c); err != nil {
			fmt.Printf("FAIL esp-hal: the commit %s: %v\n", rev, err)
			bad = true
			continue
		}
		age := int(time.Since(c.Commit.Committer.Date).Hours() / 24)
		if len(f) > 1 || age > *espDays {
			fmt.Printf("FAIL esp-hal: the commit %.12s is %d days old, of %d pinned; see whether a release carries what it waits for\n", rev, age, len(f))
			bad = true
		} else {
			fmt.Printf("ok   esp-hal: the commit %.12s, %d days old\n", rev, age)
		}
	}
	if bad {
		os.Exit(1)
	}
}

// modInfo is what Go's module proxy says of a version.
type modInfo struct {
	Version string
	Time    time.Time
}

func proxyInfo(ctx context.Context, module, what string) (modInfo, error) {
	var i modInfo
	err := getJSON(ctx, "https://proxy.golang.org/"+escapeModule(module)+"/"+what, &i)
	return i, err
}

// escapeModule writes a module path as the proxy wants it: an upper-case
// letter as ! and the lower-case one.
func escapeModule(m string) string {
	var b strings.Builder
	for _, r := range m {
		if 'A' <= r && r <= 'Z' {
			b.WriteByte('!')
			r += 'a' - 'A'
		}
		b.WriteRune(r)
	}
	return b.String()
}

// lagging reports whether the latest version is newer than the pinned one
// by more than days and came out by cutoff, and by how many days it is
// newer.
func lagging(pinned, latest modInfo, cutoff time.Time, days int) (bool, int) {
	lag := int(latest.Time.Sub(pinned.Time).Hours() / 24)
	return latest.Version != pinned.Version && lag > days && !latest.Time.After(cutoff), lag
}

// scanAny is scan for a pattern with alternatives: the version is the last
// group that matched.
func scanAny(re *regexp.Regexp, paths []string) (found, error) {
	f := found{}
	for _, p := range paths {
		b, err := os.ReadFile(p)
		if err != nil {
			return nil, err
		}
		for _, m := range re.FindAllSubmatchIndex(b, -1) {
			for g := len(m)/2 - 1; g > 0; g-- {
				if m[2*g] >= 0 {
					line := 1 + strings.Count(string(b[:m[0]]), "\n")
					v := string(b[m[2*g]:m[2*g+1]])
					f[v] = append(f[v], fmt.Sprintf("%s:%d", p, line))
					break
				}
			}
		}
	}
	return f, nil
}

// choose picks due, the newest release published by cutoff, and the
// newest of all.
func choose(rels []release, cutoff time.Time) (due, newest release) {
	for _, r := range rels {
		if newest.version == "" || newer(r.version, newest.version) {
			newest = r
		}
		if !r.at.After(cutoff) && (due.version == "" || newer(r.version, due.version)) {
			due = r
		}
	}
	return due, newest
}

func sortedKeys(f found) []string {
	k := make([]string, 0, len(f))
	for v := range f {
		k = append(k, v)
	}
	sort.Strings(k)
	return k
}

// newer reports whether version a is newer than b: dotted numbers compare
// part by part; anything else is newer when it differs.
func newer(a, b string) bool {
	pa, oka := parts(a)
	pb, okb := parts(b)
	if !oka || !okb {
		return a != b
	}
	for i := 0; i < len(pa) || i < len(pb); i++ {
		var x, y int
		if i < len(pa) {
			x = pa[i]
		}
		if i < len(pb) {
			y = pb[i]
		}
		if x != y {
			return x > y
		}
	}
	return false
}

func parts(v string) ([]int, bool) {
	var out []int
	for s := range strings.SplitSeq(v, ".") {
		n, err := strconv.Atoi(s)
		if err != nil {
			return nil, false
		}
		out = append(out, n)
	}
	return out, true
}

var stable = regexp.MustCompile(`^[0-9]+(\.[0-9]+)*$`)

func getJSON(ctx context.Context, url string, v any) error {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return err
	}
	req.Header.Set("User-Agent", "cbb-pins")
	if strings.HasPrefix(url, "https://api.github.com/") {
		req.Header.Set("Accept", "application/vnd.github+json")
		if t := os.Getenv("GH_TOKEN"); t != "" {
			req.Header.Set("Authorization", "Bearer "+t)
		}
	}
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()
	if resp.StatusCode != http.StatusOK {
		b, _ := io.ReadAll(io.LimitReader(resp.Body, 300))
		return fmt.Errorf("%s: %s: %s", url, resp.Status, strings.TrimSpace(string(b)))
	}
	return json.NewDecoder(io.LimitReader(resp.Body, 16<<20)).Decode(v)
}

func pypi(name string) func(context.Context) ([]release, error) {
	return func(ctx context.Context) ([]release, error) {
		var r struct {
			Releases map[string][]struct {
				Uploaded time.Time `json:"upload_time_iso_8601"`
				Yanked   bool      `json:"yanked"`
			} `json:"releases"`
		}
		if err := getJSON(ctx, "https://pypi.org/pypi/"+name+"/json", &r); err != nil {
			return nil, err
		}
		var out []release
		for v, files := range r.Releases {
			if !stable.MatchString(v) || len(files) == 0 || files[0].Yanked {
				continue
			}
			rel := release{version: v, at: files[0].Uploaded}
			for _, f := range files {
				if f.Uploaded.Before(rel.at) {
					rel.at = f.Uploaded
				}
			}
			out = append(out, rel)
		}
		return out, nil
	}
}

func crate(name string) func(context.Context) ([]release, error) {
	return func(ctx context.Context) ([]release, error) {
		var r struct {
			Versions []struct {
				Num     string    `json:"num"`
				Created time.Time `json:"created_at"`
				Yanked  bool      `json:"yanked"`
			} `json:"versions"`
		}
		if err := getJSON(ctx, "https://crates.io/api/v1/crates/"+name, &r); err != nil {
			return nil, err
		}
		var out []release
		for _, v := range r.Versions {
			if stable.MatchString(v.Num) && !v.Yanked {
				out = append(out, release{version: v.Num, at: v.Created})
			}
		}
		return out, nil
	}
}

func npm(name string) func(context.Context) ([]release, error) {
	return func(ctx context.Context) ([]release, error) {
		var r struct {
			Time map[string]time.Time `json:"time"`
		}
		if err := getJSON(ctx, "https://registry.npmjs.org/"+name, &r); err != nil {
			return nil, err
		}
		var out []release
		for v, at := range r.Time {
			if stable.MatchString(v) {
				out = append(out, release{version: v, at: at})
			}
		}
		return out, nil
	}
}

func githubRelease(repo, prefix string) func(context.Context) ([]release, error) {
	return func(ctx context.Context) ([]release, error) {
		var rs []struct {
			Tag        string    `json:"tag_name"`
			Published  time.Time `json:"published_at"`
			Draft      bool      `json:"draft"`
			Prerelease bool      `json:"prerelease"`
		}
		if err := getJSON(ctx, "https://api.github.com/repos/"+repo+"/releases?per_page=30", &rs); err != nil {
			return nil, err
		}
		var out []release
		for _, r := range rs {
			v, ok := strings.CutPrefix(r.Tag, prefix)
			if ok && !r.Draft && !r.Prerelease {
				out = append(out, release{version: v, at: r.Published})
			}
		}
		return out, nil
	}
}

// githubTag reads the stable versions among a repository's tags, for
// projects that publish no GitHub releases; a tag's date is its commit's,
// fetched for the newest few only.
func githubTag(repo, prefix string) func(context.Context) ([]release, error) {
	return func(ctx context.Context) ([]release, error) {
		var tags []struct {
			Name   string `json:"name"`
			Commit struct {
				SHA string `json:"sha"`
			} `json:"commit"`
		}
		if err := getJSON(ctx, "https://api.github.com/repos/"+repo+"/tags?per_page=100", &tags); err != nil {
			return nil, err
		}
		var out []release
		sha := map[string]string{}
		for _, t := range tags {
			if v, ok := strings.CutPrefix(t.Name, prefix); ok && stable.MatchString(v) {
				out = append(out, release{version: v})
				sha[v] = t.Commit.SHA
			}
		}
		sort.Slice(out, func(i, j int) bool { return newer(out[i].version, out[j].version) })
		out = out[:min(len(out), 3)]
		for i := range out {
			var c struct {
				Commit struct {
					Committer struct {
						Date time.Time `json:"date"`
					} `json:"committer"`
				} `json:"commit"`
			}
			if err := getJSON(ctx, "https://api.github.com/repos/"+repo+"/commits/"+sha[out[i].version], &c); err != nil {
				return nil, err
			}
			out[i].at = c.Commit.Committer.Date
		}
		return out, nil
	}
}

func gitlabTag(project, prefix string) func(context.Context) ([]release, error) {
	return func(ctx context.Context) ([]release, error) {
		var tags []struct {
			Name   string `json:"name"`
			Commit struct {
				Committed time.Time `json:"committed_date"`
			} `json:"commit"`
		}
		url := "https://gitlab.com/api/v4/projects/" + strings.ReplaceAll(project, "/", "%2F") + "/repository/tags?per_page=100"
		if err := getJSON(ctx, url, &tags); err != nil {
			return nil, err
		}
		var out []release
		for _, t := range tags {
			if v, ok := strings.CutPrefix(t.Name, prefix); ok && stable.MatchString(v) {
				out = append(out, release{version: v, at: t.Commit.Committed})
			}
		}
		return out, nil
	}
}

// xrayCommit checks that the commit go.mod pins for Xray-core is the one
// of the tag its comment names, so that the comment cannot drift from the
// pin it describes.
func xrayCommit(ctx context.Context, version string, paths []string) error {
	var c struct {
		SHA string `json:"sha"`
	}
	if err := getJSON(ctx, "https://api.github.com/repos/"+xrayRepo+"/commits/v"+version, &c); err != nil {
		return err
	}
	for _, p := range paths {
		b, err := os.ReadFile(p)
		if err != nil {
			return err
		}
		for _, m := range xrayRe.FindAllSubmatch(b, -1) {
			if string(m[2]) == version && !strings.HasPrefix(c.SHA, string(m[1])) {
				return fmt.Errorf("%s pins commit %s, but v%s is %s", p, m[1], version, c.SHA)
			}
		}
	}
	return nil
}
