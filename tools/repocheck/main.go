// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Command repocheck enforces the repository rules that the Go tools do not
// check:
//
//   - every tracked text file is in English: no Cyrillic letters, except the
//     translations of the apps (String Catalogs, *.xcstrings, Android's
//     res/values-<language>/strings.xml, the tray app's
//     frontend/l10n/<language>.json, the Aurora app's
//     translations/cbb-<language>.ts, their source apps/l10n/<language>.json,
//     the HarmonyOS app's resources/<language>/element/string.json, the
//     command line's
//     member/l10n/<language>.json, the installers' packaging/l10n/<language>.tsv,
//     the server alerts' site/deploy/l10n/<language>.tsv,
//     the localized keys of a .desktop file, such as Comment[ru]=,
//     the website's site/l10n/<language>.json, the apps' termbase
//     apps/l10n/terms.json and the Vale rules made from it,
//     tools/strings/vale/styles/<language>/Terms.yml,
//     and the store texts of the Android and iPhone apps,
//     fastlane/metadata/android/<locale>/, fastlane/stores/<locale>/ and
//     fastlane/metadata/<locale>/, for a language other than English);
//   - every Go and Rust file, except generated Go code, starts with the
//     license header;
//   - code copied from other projects lives in a directory below a
//     third_party directory, with its LICENSE file next to it, and each of
//     its Go and Rust files keeps its own copyright notice instead of the
//     header;
//   - the documentation's links, names and command reference hold (docs.go);
//   - the register of decisions is consistent, and no text outside it and
//     CHANGELOG.md cites a replaced decision (decisions.go);
//   - every reference to a section of docs/protocol.md, and to a heading
//     it quotes, exists, and the protocol's contents list its sections
//     (protocol.go);
//   - no note of work left to do in the code: the work goes into
//     docs/roadmap.md (notes.go);
//   - the Android apps' version is the last release in CHANGELOG.md
//     (version.go);
//   - the apps' translations are what tools/strings makes of apps/l10n
//     (l10n.go);
//   - every job of the release workflows that reads a secret runs in the
//     deployment environment release (secrets.go);
//   - no iPhone bundle holds a keychain access group it does not need
//     (entitlements.go), and every Label of the Aurora OS app shows plain
//     text (plaintext.go);
//   - no compiled program (ELF, Mach-O, PE) and no file over 1 MiB is
//     committed: build output belongs outside the repository, and a large
//     file stays in git's history for good;
//   - every exception to the repository's own checks (a skipped test, a
//     lint turned off, an advisory let through, a dependency held back, a
//     way around a fault) is listed in exceptions.toml with a reason and a review
//     date that has not passed (exceptions.go);
//   - with -tests-since COMMIT, every test function of Go, Rust, Swift and
//     Kotlin that COMMIT has is still there, unless the change lists it in
//     removed-tests.txt with a decision (tests.go).
//
// Run it anywhere inside the repository:
//
//	go run ./tools/repocheck
package main

import (
	"bytes"
	"errors"
	"flag"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"os/exec"
	"regexp"
	"strings"
	"unicode"
)

const spdxLine = "// SPDX-" + "License-Identifier: AGPL-3.0-only"

var copyrightLine = regexp.MustCompile(`^// Copyright \(C\) \d{4}(-\d{4})? HunterEwok$`)

func main() {
	since := flag.String("tests-since", "", "also report the test functions that this commit has and the tree does not")
	draft := flag.Bool("draft-exceptions", false, "print an entry of "+exceptionsFile+" for each exception it does not list yet, and check nothing")
	flag.Parse()
	if *draft {
		contents, err := repoContents()
		if err == nil {
			var out string
			out, err = draftExceptions(contents)
			fmt.Print(out)
		}
		if err != nil {
			fmt.Fprintln(os.Stderr, "repocheck:", err)
			os.Exit(1)
		}
		return
	}
	problems, checked, err := checkRepo(*since)
	if err != nil {
		fmt.Fprintln(os.Stderr, "repocheck:", err)
		os.Exit(1)
	}
	for _, p := range problems {
		fmt.Println(p)
	}
	if len(problems) > 0 {
		fmt.Fprintf(os.Stderr, "repocheck: %d problem(s) in %d file(s) checked\n", len(problems), checked)
		os.Exit(1)
	}
}

// checkRepo checks the repository that contains the current directory and
// returns the problems and the number of files checked.
func checkRepo(testsSince string) (problems []string, checked int, err error) {
	top, err := git("rev-parse", "--show-toplevel")
	if err != nil {
		return nil, 0, err
	}
	if err := os.Chdir(strings.TrimSpace(top)); err != nil {
		return nil, 0, err
	}
	// Tracked files and new files that are not ignored, so a local run also
	// checks files that are not committed yet.
	out, err := git("ls-files", "-z", "--cached", "--others", "--exclude-standard", "--deduplicate")
	if err != nil {
		return nil, 0, err
	}
	type file struct {
		name string
		data []byte
	}
	var files []file
	listed := make(map[string]bool)
	for _, name := range strings.Split(out, "\x00") {
		if name == "" {
			continue
		}
		data, ok, err := readEntry(name)
		if err != nil {
			problems = append(problems, fmt.Sprintf("%s: %v", name, err))
			continue
		}
		if ok {
			files = append(files, file{name, data})
			listed[name] = true
		}
	}
	contents := make(map[string][]byte, len(files))
	for _, f := range files {
		contents[f.name] = f.data
	}
	for _, f := range files {
		problems = append(problems, check(f.name, f.data, listed)...)
		problems = append(problems, checkDocs(f.name, f.data, contents)...)
		problems = append(problems, checkOldName(f.name, f.data)...)
		problems = append(problems, checkGoneName(f.name, f.data)...)
		problems = append(problems, checkGoneWord(f.name, f.data)...)
		problems = append(problems, checkWorkNotes(f.name, f.data)...)
		problems = append(problems, checkClock(f.name, f.data)...)
		problems = append(problems, checkLogLines(f.name, f.data)...)
	}
	problems = append(problems, checkCommands(contents)...)
	problems = append(problems, checkFlags(contents)...)
	problems = append(problems, checkPorts(contents)...)
	problems = append(problems, checkOps(contents)...)
	problems = append(problems, checkStyle(contents)...)
	problems = append(problems, checkEnv(contents)...)
	problems = append(problems, checkIndex(contents)...)
	problems = append(problems, checkDecisions(contents)...)
	problems = append(problems, checkReplacedCites(contents)...)
	problems = append(problems, checkProtocolRefs(contents)...)
	problems = append(problems, checkPlanned(contents)...)
	problems = append(problems, checkAndroidVersion(contents)...)
	problems = append(problems, checkSpecVersions(contents)...)
	problems = append(problems, checkHarmonyVersion(contents)...)
	problems = append(problems, checkRustPins(contents)...)
	problems = append(problems, checkReleaseSecrets(contents)...)
	problems = append(problems, checkAppTranslations(contents)...)
	problems = append(problems, checkInstallerL10n(contents)...)
	problems = append(problems, checkAppStrings(contents)...)
	problems = append(problems, checkEntitlements(contents)...)
	problems = append(problems, checkPlainLabels(contents)...)
	problems = append(problems, checkExceptions(contents)...)
	if testsSince != "" {
		lost, err := checkTestsKept(testsSince, contents)
		if err != nil {
			return nil, 0, err
		}
		problems = append(problems, lost...)
	}
	return problems, len(files), nil
}

// repoContents returns the files that repocheck checks, by name, from the top
// of the repository that contains the current directory.
func repoContents() (map[string][]byte, error) {
	top, err := git("rev-parse", "--show-toplevel")
	if err != nil {
		return nil, err
	}
	if err := os.Chdir(strings.TrimSpace(top)); err != nil {
		return nil, err
	}
	out, err := git("ls-files", "-z", "--cached", "--others", "--exclude-standard", "--deduplicate")
	if err != nil {
		return nil, err
	}
	contents := map[string][]byte{}
	for _, name := range strings.Split(out, "\x00") {
		if name == "" {
			continue
		}
		if data, ok, err := readEntry(name); err == nil && ok {
			contents[name] = data
		}
	}
	return contents, nil
}

// readEntry returns the content to check for one listed path: the file, or
// the target path of a symbolic link. It reports false for entries that have
// no content of their own: a deletion not committed yet, a submodule or a
// directory.
func readEntry(name string) ([]byte, bool, error) {
	fi, err := os.Lstat(name)
	if errors.Is(err, fs.ErrNotExist) {
		return nil, false, nil
	}
	if err != nil {
		return nil, false, err
	}
	switch {
	case fi.Mode()&fs.ModeSymlink != 0:
		target, err := os.Readlink(name)
		return []byte(target), err == nil, err
	case !fi.Mode().IsRegular():
		return nil, false, nil
	}
	data, err := os.ReadFile(name)
	return data, err == nil, err
}

// git runs a git command and returns its standard output.
func git(args ...string) (string, error) {
	cmd := exec.Command("git", args...)
	var stderr bytes.Buffer
	cmd.Stderr = &stderr
	out, err := cmd.Output()
	if err != nil {
		return "", fmt.Errorf("git %s: %w: %s", args[0], err, strings.TrimSpace(stderr.String()))
	}
	return string(out), nil
}

// androidTranslation matches the strings of a language other than the
// default one in an Android project.
var androidTranslation = regexp.MustCompile(`(^|/)res/values-[a-z]{2,3}(-r[A-Z]{2})?/strings\.xml$`)

// desktopTranslation matches the texts of a language other than English
// in the tray app.
var desktopTranslation = regexp.MustCompile(`^apps/desktop/frontend/l10n/[a-z]{2,3}\.json$`)

// siteTranslation matches the texts of a language other than English on
// the website.
var siteTranslation = regexp.MustCompile(`^site/l10n/[a-z]{2,3}\.json$`)

// docTranslation matches a translated page of the guide on the website
// (site/docs/<language>/guide/), a translated picture of the documentation
// (docs/images/<language>/) and a language's texts for the pictures
// (tools/diagrams/l10n).
var docTranslation = regexp.MustCompile(`^(site/docs/[a-z]{2,3}/.+\.md|docs/images/[a-z]{2,3}/[^/]+\.svg|tools/diagrams/l10n/[a-z]{2,3}\.json)$`)

// silicaTranslation matches the texts of a language other than English in
// the app for Aurora OS and Sailfish OS (Qt's .ts files).
var silicaTranslation = regexp.MustCompile(`^apps/silica/translations/cbb-[a-z]{2,3}\.ts$`)

// harmonyTranslation matches the strings of a language other than the
// default one (resources/base) in the HarmonyOS app.
var harmonyTranslation = regexp.MustCompile(`^apps/harmony/(entry/src/main|wearable/src/main|AppScope)/resources/[a-z]{2,3}(_[A-Za-z]+)?/element/string\.json$`)

// appsTranslation matches the apps' strings of a language other than
// English (tools/strings).
var appsTranslation = regexp.MustCompile(`^apps/l10n/[a-z]{2,3}\.json$`)

// cliTranslation matches the texts of a language other than English of the
// command line, the Rust cbb (member/src/l10n.rs), and of cbb-helper
// (cmd/cbb-helper/l10n.go).
var cliTranslation = regexp.MustCompile(`^(member|cmd/cbb-helper)/l10n/[a-z]{2,3}\.json$`)

// alertTranslation matches the texts of a language other than English of
// the alerts about cbb.tools (site/deploy/cbb-alert.sh).
var alertTranslation = regexp.MustCompile(`^site/deploy/l10n/[a-z]{2,3}\.tsv$`)

// termRules are the Vale rules tools/strings makes from the apps' termbase,
// apps/l10n/terms.json, which names each language's words in that language.
var termRules = regexp.MustCompile(`^tools/strings/vale/styles/[a-z]{2,3}/Terms\.yml$`)

// desktopEntryTranslation matches a localized key of a .desktop file, the
// Desktop Entry Specification's way to translate it (Comment[ru]=...).
var desktopEntryTranslation = regexp.MustCompile(`^(Name|GenericName|Comment|Keywords)\[[A-Za-z_@]+\]=`)

// storeTranslation matches the store texts of a locale (tools/stores):
// fastlane/metadata/android/<locale>/ of an Android project (F-Droid's
// layout), fastlane/stores/<locale>/ beside it, and fastlane/metadata/<locale>/
// of the iPhone app; the second group is its language.
var storeTranslation = regexp.MustCompile(`(^|/)fastlane/(metadata/android|stores|metadata)/([a-z]{2,3})(-[A-Za-z0-9]+)?/`)

// harmonyStoreTranslation matches the HarmonyOS app's page in AppGallery
// of a locale, by AppGallery's code (apps/harmony/store/<code>/), and the
// Silica app's pages in the stores without an API
// (apps/silica/store/<store>/<locale>/); the group is its language.
var harmonyStoreTranslation = regexp.MustCompile(`^apps/(?:harmony/store|silica/store/[a-z]+)/([a-z]{2,3})([-_][A-Za-z0-9]+)?/`)

// isTranslation reports whether a file holds the apps' translations, which
// are the one place for other languages.
func isTranslation(name string) bool {
	if m := storeTranslation.FindStringSubmatch(name); m != nil && m[3] != "en" {
		return true
	}
	if m := harmonyStoreTranslation.FindStringSubmatch(name); m != nil && m[1] != "en" {
		return true
	}
	return strings.HasSuffix(name, ".xcstrings") || androidTranslation.MatchString(name) || desktopTranslation.MatchString(name) || siteTranslation.MatchString(name) || docTranslation.MatchString(name) || silicaTranslation.MatchString(name) || (appsTranslation.MatchString(name) && name != "apps/l10n/en.json") || harmonyTranslation.MatchString(name) || cliTranslation.MatchString(name) || installerTranslation.MatchString(name) || (alertTranslation.MatchString(name) && name != "site/deploy/l10n/en.tsv") || name == "apps/l10n/terms.json" || termRules.MatchString(name)
}

// check returns the rule violations in one file; listed holds the paths of
// all files checked, which exist in the working tree.
func check(name string, data []byte, listed map[string]bool) []string {
	if kind := programKind(data); kind != "" {
		return []string{fmt.Sprintf("%s:1: a compiled program (%s); build output must not be committed, build into a directory outside the repository or one .gitignore lists", name, kind)}
	}
	if len(data) > maxFileSize {
		return []string{fmt.Sprintf("%s:1: %d bytes, over the limit of %d; large files stay in git's history for good", name, len(data), maxFileSize)}
	}
	if bytes.IndexByte(data, 0) >= 0 {
		return nil // a binary file
	}
	var problems []string
	for i, line := range strings.Split(string(data), "\n") {
		if isTranslation(name) {
			break
		}
		if strings.HasSuffix(name, ".desktop") && desktopEntryTranslation.MatchString(line) {
			continue
		}
		if r, ok := firstCyrillic(line); ok {
			problems = append(problems, fmt.Sprintf("%s:%d: Cyrillic letter %q; the repository is in English only", name, i+1, r))
		}
	}
	if !strings.HasSuffix(name, ".go") && !strings.HasSuffix(name, ".rs") {
		return problems
	}
	generated := strings.HasSuffix(name, ".go") && isGenerated(data)
	if dir := thirdPartyDir(name); dir != "" {
		if !listed[dir+"/LICENSE"] {
			problems = append(problems, fmt.Sprintf("%s:1: copied code without %s/LICENSE", name, dir))
		}
		if !listed[dir+"/README.md"] {
			problems = append(problems, fmt.Sprintf("%s:1: copied code without %s/README.md, which names its source, version and changes", name, dir))
		}
		if !generated && !hasCopiedNotice(data) {
			problems = append(problems, fmt.Sprintf("%s:1: copied code must keep its copyright notice on the first line", name))
		}
		return problems
	}
	if !generated && !hasHeader(data) {
		problems = append(problems, fmt.Sprintf("%s:1: missing license header; start the file with\n\t%s\n\t// Copyright (C) <year> HunterEwok", name, spdxLine))
	}
	return append(problems, testHookProblems(name, data)...)
}

// The tests' hooks (CBB_TEST_*, and the update's CBB_RELEASE_DIR and
// CBB_RELEASE_ROOTS) are read only through the guards that keep
// them out of a release (docs/maintainers/maintaining.md, "Test builds"): Rust's
// member/src/testbuild.rs and Go's internal/testhook, or a Go file built only
// for the bench (the tag benchtime).
var (
	rustHookRead = regexp.MustCompile(`env::var(_os)?\(\s*"CBB_(TEST_|RELEASE_DIR"|RELEASE_ROOTS")`)
	goHookRead   = regexp.MustCompile(`os\.(Getenv|LookupEnv)\(\s*"CBB_(TEST_|RELEASE_DIR"|RELEASE_ROOTS")`)
	benchOnly    = regexp.MustCompile(`(?m)^//go:build .*\bbenchtime\b`)
	// Rust's test-only files, and the attribute that opens a test module,
	// which by custom ends the file.
	rustTestFile = regexp.MustCompile(`(^|/)(tests?|nettest)(/|\.rs$)|_tests?\.rs$`)
	rustTestMod  = regexp.MustCompile(`^#\[cfg\(.*\btest\b.*\)\]$`)
	// The module it opens, which other test modules may use (pub(crate)).
	rustModLine = regexp.MustCompile(`^(pub(\([a-z]+\))? )?mod `)
)

// testHookProblems reports a program's own code that reads a test hook
// around those guards; tests, test data and tools may read them as they like.
func testHookProblems(name string, data []byte) []string {
	var re *regexp.Regexp
	switch {
	case strings.HasSuffix(name, ".rs") && (strings.HasPrefix(name, "member/src/") || strings.HasPrefix(name, "core/src/") || strings.HasPrefix(name, "ffi/src/")):
		if name == "member/src/testbuild.rs" || rustTestFile.MatchString(name) {
			return nil
		}
		re = rustHookRead
	case strings.HasSuffix(name, ".go") && !strings.HasSuffix(name, "_test.go") && (strings.HasPrefix(name, "cmd/") || strings.HasPrefix(name, "internal/")):
		if strings.HasPrefix(name, "internal/testhook/") || strings.Contains(name, "/testdata/") || benchOnly.Match(data) {
			return nil
		}
		re = goHookRead
	default:
		return nil
	}
	var problems []string
	lines := strings.Split(string(data), "\n")
	for i, line := range lines {
		if re == rustHookRead && rustTestMod.MatchString(line) && i+1 < len(lines) && rustModLine.MatchString(lines[i+1]) {
			break // the tests at the end of the file
		}
		if re.MatchString(line) {
			problems = append(problems, fmt.Sprintf("%s:%d: reads a test hook directly; read it through the guard (member/src/testbuild.rs's env, internal/testhook), which a release build ignores", name, i+1))
		}
	}
	return problems
}

// maxFileSize is the largest file the repository takes; the largest ones
// today are the app icons, under half of it.
const maxFileSize = 1 << 20

// programKind names the executable format that data starts with, or returns
// "" for any other file.
func programKind(data []byte) string {
	switch {
	case bytes.HasPrefix(data, []byte("\x7fELF")):
		return "ELF"
	case bytes.HasPrefix(data, []byte{0xcf, 0xfa, 0xed, 0xfe}), bytes.HasPrefix(data, []byte{0xce, 0xfa, 0xed, 0xfe}),
		bytes.HasPrefix(data, []byte{0xca, 0xfe, 0xba, 0xbe}) && len(data) >= 8 && data[4] == 0 && data[5] == 0 && data[6] == 0 && data[7] < 0x20:
		// Mach-O, 64 and 32 bits, and a universal binary, whose header
		// counts its architectures where a Java class has its version.
		return "Mach-O"
	case bytes.HasPrefix(data, []byte("MZ")) && len(data) >= 0x40 && isPE(data):
		return "PE"
	case bytes.HasPrefix(data, []byte("\x00asm\x01\x00\x00\x00")):
		// A WebAssembly module.
		return "WebAssembly"
	}
	return ""
}

// isPE reports whether an MZ file carries a PE header where its DOS header
// points.
func isPE(data []byte) bool {
	off := int(data[0x3c]) | int(data[0x3d])<<8 | int(data[0x3e])<<16 | int(data[0x3f])<<24
	return off >= 0x40 && off+4 <= len(data) && string(data[off:off+4]) == "PE\x00\x00"
}

// thirdPartyDir returns the directory of the copied package that the file
// name belongs to: the directory right below a third_party directory, such
// as core/src/third_party/cpace. It returns "" for the project's own files.
func thirdPartyDir(name string) string {
	parts := strings.Split(name, "/")
	for i, p := range parts {
		if p == "third_party" && i+2 < len(parts) {
			return strings.Join(parts[:i+2], "/")
		}
	}
	return ""
}

func firstCyrillic(s string) (rune, bool) {
	for _, r := range s {
		if unicode.Is(unicode.Cyrillic, r) {
			return r, true
		}
	}
	return 0, false
}

// isGenerated reports whether a Go file carries the generated-code marker
// before its package clause, as https://go.dev/s/generatedcode defines it.
func isGenerated(data []byte) bool {
	f, err := parser.ParseFile(token.NewFileSet(), "", data, parser.PackageClauseOnly|parser.ParseComments)
	return err == nil && ast.IsGenerated(f)
}

func hasHeader(data []byte) bool {
	lines := strings.SplitN(string(data), "\n", 3)
	if len(lines) < 2 {
		return false
	}
	return strings.TrimSuffix(lines[0], "\r") == spdxLine &&
		copyrightLine.MatchString(strings.TrimSuffix(lines[1], "\r"))
}

// mplNotice is the first line of the notice the Mozilla Public License 2.0
// (Exhibit A) puts at the top of each file in place of a copyright line.
const mplNotice = "// This Source Code Form is subject to the terms of the Mozilla Public\n"

// hasCopiedNotice reports whether copied code starts with its project's
// notice: a copyright line, or the MPL 2.0's own notice.
func hasCopiedNotice(data []byte) bool {
	return strings.HasPrefix(string(data), "// Copyright ") || strings.HasPrefix(string(data), mplNotice)
}
