// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"fmt"
	"path"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"unicode"
)

// The documentation rules:
//
//   - a relative link in a Markdown file names a file or directory of the
//     repository, and its #anchor, if any, a heading of that file;
//   - the project's old names do not come back, in any file (oldName);
//   - no file outside the history and tunnelFiles names the tunnel of the
//     exchange over the internet (tunnelWord);
//   - no page or text of the website outside the history calls a device a
//     lite or full member (goneWord);
//   - no file outside the history uses the retired words for a device that
//     syncs over the internet or for the local network, in any of the
//     project's languages: the project says the local network and the
//     internet (awayWord, homeWord);
//   - every command of cbb is in docs/reference/cli.md;
//   - every subcommand of the full member that has flags of its own, and each
//     of those flags, is in docs/reference/cli.md, the flags in a line that
//     names the command;
//   - every port the code listens on by default is in the ports table of
//     docs/reference/devices.md;
//   - every environment variable that the code, the installers or the units
//     read (CBB_*) is in docs/reference/config.md, or, for the project's own
//     servers, stores and bench, in a comment of the script that reads it
//     (ownEnv);
//   - every page below docs/ is reached from docs/README.md, the index;
//   - no page outside the changelog calls something "planned for" a version
//     that is released already (the newest version in CHANGELOG.md);
//   - every operation of the control socket (internal/control's Op
//     constants) is named in section 8 of docs/protocol.md or has a row of
//     its own in a table of the protocol, as section 10's do, and every
//     field of its header (internal/control's Header) is named in section 8;
//   - the pages for users and administrators (docs/guide, docs/admin and the
//     READMEs) do not tell the reader something is easy ("simply", "easy",
//     "easily", "obviously", "of course").

var (
	mdLink    = regexp.MustCompile(`\]\(([^)\s]+)\)`)
	mdHeading = regexp.MustCompile(`^#{1,6}\s+(.+?)\s*#*\s*$`)
	// oldName matches the project's old names in every spelling, written
	// in pieces so that this file does not hold them either.
	oldName = regexp.MustCompile(`(?i)clip(?:` + `board)?[ _.-]?` + `bridge|\bcopy[ _.-]?` + `beyond[ _.-]?borders`)
	// goneName matches the names of what the project removed for good: the
	// Rust core as WebAssembly in the Go programs and its build tags
	// and the phones' tunnel in Go, written in pieces too, and the Go
	// packages whose work the Rust cbb took over.
	goneName = regexp.MustCompile(`\b(?:cbb` + `wasm|cbb` + `core|wa` + `zero|go` + `mobile|cbb` + `tun)\b|` +
		`\binternal/(?:` + `core|update|piv|tmuxpaste|consolepaste|sysinfo|uptime|steamos)\b`)
	// tunnelWord matches the names of the tunnel that carried the exchange
	// over the internet, of its disguise and of what the app API said about
	// both: a server with mailboxes carries what the bus sealed over TLS.
	tunnelWord = regexp.MustCompile(`(?i:wire` + `guard|amne` + `zia|gota` + `tun|strict_` + `networks|tunnel_` + `blocked|obfuscate_` + `(?:on|off)\b|renew_server_` + `keys)|\bawg[*0-9]*(?:\W|$)|\binternal/` + `tunnel\b`)
	// goneWord matches the words for a device that ran a program of its
	// own before cbb became one program: every computer and
	// small device runs cbb, with or without cbb-helper beside it.
	goneWord = regexp.MustCompile(`(?i)\b(?:lite|full)[ -](?:members?|devices?|core)\b`)
	// awayWord matches the retired words for a device outside the home
	// network in the eight languages, across a line break too, written in
	// pieces and escapes so that this file does not hold them.
	awayWord = regexp.MustCompile("(?i)\\baway[\\s-]+" + "from[\\s-]+home\\b|\u0432\u043d\u0435\\s+" + "\u0434\u043e\u043c\u0430(?:[^\\p{L}]|$)|fuera\\s+de\\s+" + "casa|\u79bb" + "\u5bb6|\u062e\u0627\u0631\u062c\\s+" + "\u0627\u0644\u0645\u0646\u0632\u0644|mbali\\s+na\\s+" + "nyumbani|\u05de\u05d7\u05d5\u05e5\\s+" + "\u05dc\u05d1\u05d9\u05ea|\u0918\u0930\\s+\u0938\u0947\\s+" + "\u092c\u093e\u0939\u0930")
	// homeWord matches the retired words for the local network in the
	// eight languages: the apps and the pages say local network and
	// internet, never home. It is written in pieces and escapes so that this
	// file does not hold them.
	homeWord = regexp.MustCompile("(?i)\\bhome[\\s-]+" + "networks?\\b|\u0434\u043e\u043c\u0430\u0448\u043d\\p{L}*\\s+" + "\u0441\u0435\u0442\\p{L}*|\\bred(?:es)?\\s+de\\s+" + "casa\\b|\\bred(?:es)?\\s+" + "dom[e\u00e9]stica|\u5bb6\u5ead" + "\u7f51\u7edc|\u0627\u0644\u0634\u0628\u0643\u0629\\s+" + "\u0627\u0644\u0645\u0646\u0632\u0644\u064a\u0629|\\bmtandao\\s+wa\\s+" + "nyumbani\\b|\u05e8\u05e9\u05ea\\s+" + "\u05d4?\u05d1\u05d9\u05ea\u05d9\u05ea|\u0918\u0930\\s+\u0915\u0947\\s+" + "\u0928\u0947\u091f\u0935\u0930\u094d\u0915|\u0918\u0930\u0947\u0932\u0942\\s+" + "\u0928\u0947\u091f\u0935\u0930\u094d\u0915")
	// rsArm is an arm of cbb's commands in member/src/lib.rs: the names it
	// takes and, when it calls one, the function that runs the command.
	rsArm  = regexp.MustCompile(`(?m)^\s*((?:"[a-z][a-z-]*"(?: \| )?)+)(?: if [^=]+)? => (?:std::process::exit\()?([\w:]+\()?`)
	rsName = regexp.MustCompile(`"([a-z][a-z-]*)"`)
	// rsFlag is an arm of a match on a flag (flag(arg)) in a command's
	// function, rsMatch the start of the match it is in.
	rsFlag  = regexp.MustCompile(`\bSome\("[a-z][\w-]*"\)(?: \| Some\("[a-z][\w-]*"\))*\s*(?:if [^=]*)?=>`)
	rsSome  = regexp.MustCompile(`Some\("([a-z][\w-]*)"\)`)
	rsMatch = regexp.MustCompile(`\bmatch ([^{]*)\{`)
	// envQuoted is a variable's name as a string in Go, Rust, Swift and
	// Kotlin; envShell is one that a shell script, a systemd unit or
	// PowerShell reads.
	envQuoted = regexp.MustCompile(`"(CBB_[A-Z0-9_]+)"`)
	envShell  = regexp.MustCompile(`(?:\$\{?|\$env:|Environment=)(CBB_[A-Z0-9_]+)`)
	mdPageRef = regexp.MustCompile(`\]\(([^)#\s]+\.md)(?:#[^)]*)?\)`)
	// goPort and rsPort are a port constant, listenPort a default listen
	// address of a flag.
	goPort     = regexp.MustCompile(`(?m)^\s*(?:const\s+)?\w*Port\s*=\s*(\d{2,5})\s*$`)
	rsPort     = regexp.MustCompile(`const \w*PORT: u16 = (\d{2,5});`)
	listenPort = regexp.MustCompile(`\.String\("[\w-]*listen", "[\w.]*:(\d{2,5})"`)
	plannedFor = regexp.MustCompile(`(?i)\bplanned for (\d+)\.(\d+)\b`)
	// easyWord is a word that tells the reader something is easy; notProse
	// what a line holds besides prose: code, a link's target, a URL, a quote.
	easyWord = regexp.MustCompile(`(?i)\b(simply|easy|easily|obviously|of course)\b`)
	notProse = regexp.MustCompile("`[^`]*`|\\]\\([^)]*\\)|<[^>]*>|https?://\\S+|\"[^\"]*\"")
)

// notEnv are the CBB_ names in the code that are not environment variables.
var notEnv = map[string]bool{
	"CBB_SELECTION": true, // the X11 property the desktop connector reads a selection into
}

// configRef is the reference page of the environment variables.
const configRef = "docs/reference/config.md"

// ownEnv are the variables that only the project's own servers, store
// pictures and bench read, which the reference page leaves out: each with the
// file whose comments describe it.
var ownEnv = map[string]string{
	"CBB_ALERT_CHAT":                "site/deploy/cbb-alert.sh",
	"CBB_ALERT_DEBUG":               "site/deploy/cbb-alert.sh",
	"CBB_ALERT_ENV":                 "site/deploy/cbb-alert.sh",
	"CBB_ALERT_L10N":                "site/deploy/cbb-alert.sh",
	"CBB_ALERT_LANG":                "site/deploy/cbb-alert.sh",
	"CBB_ALERT_TOKEN":               "site/deploy/cbb-alert.sh",
	"CBB_ALERT_WWW":                 "site/deploy/cbb-alert-bot.sh",
	"CBB_BACKUP_ALERT":              "site/deploy/cbb-backup-pull.sh",
	"CBB_BACKUP_DIR":                "site/deploy/cbb-backup-pull.sh",
	"CBB_BACKUP_ENV":                "site/deploy/cbb-backup-pull.sh",
	"CBB_BACKUP_KEY":                "site/deploy/cbb-backup-pull.sh",
	"CBB_BACKUP_MOUNT":              "site/deploy/cbb-backup-pull.sh",
	"CBB_BACKUP_PORT":               "site/deploy/cbb-backup-pull.sh",
	"CBB_BACKUP_SERVER":             "site/deploy/cbb-backup-pull.sh",
	"CBB_DIGEST_FLAGS":              "packaging/linux/cbb-digest.service",
	"CBB_DIGEST_TOKEN":              "member/src/digestd/machines.rs",
	"CBB_HARMONY_KEYSTORE_PASSWORD": "apps/harmony/sign.sh",
	"CBB_HARMONY_KEY_ALIAS":         "apps/harmony/sign.sh",
	"CBB_HARMONY_KEY_PASSWORD":      "apps/harmony/sign.sh",
	"CBB_IPAD":                      "apps/ios/screenshots.sh",
	"CBB_IPHONE":                    "apps/ios/screenshots.sh",
	"CBB_LONG_DIR":                  "tools/bench/long.sh",
	"CBB_STORE_SCREENSHOTS":         "apps/android/app/src/test/kotlin/tools/cbb/StoreScreenshotsTest.kt",
	"CBB_TRAFFIC_IFACE":             "site/deploy/cbb-traffic.sh",
	"CBB_TRAFFIC_OUT":               "site/deploy/cbb-traffic.sh",
	"CBB_WATCH":                     "apps/ios/screenshots.sh",
	"CBB_WEEKLY_SCENARIO":           "tools/bench/weekly.sh",
}

// checkDocs checks the rules above in one file; files maps every checked
// path to its content.

// historyFiles tell what the project once had, and may name what is gone.
var historyFiles = map[string]bool{
	"CHANGELOG.md":                      true,
	"tools/repocheck/removed-tests.txt": true,
}

// isHistory tells whether a file tells what the project once had.
func isHistory(name string) bool {
	return historyFiles[name]
}

// checkGoneName reports each line of a file outside the history that names
// something the project removed for good: no legacy, aliases or "formerly".
func checkGoneName(name string, data []byte) []string {
	if isHistory(name) {
		return nil
	}
	var problems []string
	for i, line := range strings.Split(string(data), "\n") {
		if m := goneName.FindString(line); m != "" {
			problems = append(problems, fmt.Sprintf("%s:%d: %s is gone from the project; name what replaced it", name, i+1, m))
		}
	}
	return problems
}

// tunnelFiles are the files and folders (with a slash at the end) that may
// name the tunnel (tunnelWord).
var tunnelFiles = []string{
	// A person's own VPN is not a local network.
	"docs/admin/routers.md",
	"packaging/openwrt/",
	// The schema reserves the names of its removed fields, which the Swift
	// types name too.
	"api/proto/",
	"apps/ios/CBBKit/Sources/CBBAPI/",
	// The guides and pictures of release 0.6.3 and their index, until those of
	// the next release take their place.
	"docs/README.md",
	"docs/admin/",
	"docs/design.md",
	"docs/guide/",
	"docs/images/",
	"docs/relay-budget.md",
	"site/docs/",
	"site/l10n/",
	"tools/diagrams/",
	// VLESS as the tunnel had it, until it carries a TCP connection.
	"core/src/vless.rs",
	// The bench's cases of the tunnel.
	"tools/bench/",
	// Certificates and signatures in base64.
	"internal/release/roots/",
	"testdata/interop/",
}

// checkTunnelWord reports each line of a file outside the history and
// tunnelFiles that names the tunnel.
func checkTunnelWord(name string, data []byte) []string {
	if isHistory(name) || bytes.IndexByte(data, 0) >= 0 {
		return nil
	}
	for _, f := range tunnelFiles {
		if name == f || strings.HasSuffix(f, "/") && strings.HasPrefix(name, f) {
			return nil
		}
	}
	var problems []string
	for i, line := range strings.Split(string(data), "\n") {
		if m := tunnelWord.FindString(line); m != "" {
			problems = append(problems, fmt.Sprintf("%s:%d: %q: the tunnel is gone from the project; name what replaced it", name, i+1, m))
		}
	}
	return problems
}

// checkGoneWord reports each line of a page or a text of the website
// outside the history that calls a device a lite or full member: cbb is
// one program, so a page says "a computer", "a small device" or "cbb
// without its helper".
func checkGoneWord(name string, data []byte) []string {
	text := strings.HasSuffix(name, ".md") || (path.Dir(name) == "site/l10n" || path.Dir(name) == "member/l10n") && strings.HasSuffix(name, ".json")
	if isHistory(name) || !text {
		return nil
	}
	var problems []string
	for i, line := range strings.Split(string(data), "\n") {
		if m := goneWord.FindString(line); m != "" {
			problems = append(problems, fmt.Sprintf("%s:%d: %q: cbb is one program; say a computer, a small device or cbb without its helper", name, i+1, m))
		}
	}
	return problems
}

// checkAwayWord reports each place in a file outside the history that uses
// the retired words (awayWord), in English or in a translation: a device
// syncs on the local network or over the internet, and the switch that
// allows the second is Internet; nor does it call the local network home
// (homeWord).
func checkAwayWord(name string, data []byte) []string {
	if isHistory(name) {
		return nil
	}
	var problems []string
	text := string(data)
	for _, m := range awayWord.FindAllStringIndex(text, -1) {
		line := strings.Count(text[:m[0]], "\n") + 1
		problems = append(problems, fmt.Sprintf("%s:%d: %q: say the local network or the internet (over the internet, Internet)", name, line, strings.Join(strings.Fields(text[m[0]:m[1]]), " ")))
	}
	for _, m := range homeWord.FindAllStringIndex(text, -1) {
		line := strings.Count(text[:m[0]], "\n") + 1
		problems = append(problems, fmt.Sprintf("%s:%d: %q: say the local network, not home", name, line, strings.Join(strings.Fields(text[m[0]:m[1]]), " ")))
	}
	return problems
}

// checkOldName reports each line of a file that holds one of the
// project's old names: the project is Connect Beyond Borders (CBB), and its
// command and every technical name are cbb, in code, docs and the
// changelog alike.
func checkOldName(name string, data []byte) []string {
	var problems []string
	for i, line := range strings.Split(string(data), "\n") {
		if oldName.MatchString(line) {
			problems = append(problems, fmt.Sprintf("%s:%d: an old name; the project is Connect Beyond Borders (CBB) and every technical name cbb", name, i+1))
		}
	}
	return problems
}

func checkDocs(name string, data []byte, files map[string][]byte) []string {
	// A translated page keeps the links of its English original, which
	// the website resolves from the original's place; tools/site checks
	// that it does.
	if !strings.HasSuffix(name, ".md") || docTranslation.MatchString(name) {
		return nil
	}
	var problems []string
	inCode := false
	for i, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(strings.TrimSpace(line), "```") {
			inCode = !inCode
			continue
		}
		if inCode {
			continue
		}
		for _, m := range mdLink.FindAllStringSubmatch(line, -1) {
			if p := checkLink(name, m[1], files); p != "" {
				problems = append(problems, fmt.Sprintf("%s:%d: %s", name, i+1, p))
			}
		}
	}
	return problems
}

// checkLink returns what is wrong with one link target in the file name, or
// "" when it is fine or not a relative link.
func checkLink(name, target string, files map[string][]byte) string {
	if strings.Contains(target, "://") || strings.HasPrefix(target, "mailto:") {
		return ""
	}
	file, anchor, _ := strings.Cut(target, "#")
	if file == "" {
		file = name
	} else {
		file = path.Clean(path.Join(path.Dir(name), file))
	}
	data, ok := files[file]
	if !ok {
		if !isDir(file, files) {
			return fmt.Sprintf("link to %s, which is not in the repository", target)
		}
		return ""
	}
	if anchor == "" || !strings.HasSuffix(file, ".md") {
		return ""
	}
	if !anchors(data)[anchor] {
		return fmt.Sprintf("link to %s: %s has no heading for #%s", target, file, anchor)
	}
	return ""
}

// isDir reports whether some checked file lies below dir.
func isDir(dir string, files map[string][]byte) bool {
	for f := range files {
		if strings.HasPrefix(f, dir+"/") {
			return true
		}
	}
	return false
}

// anchors returns the anchors GitHub makes for the headings of a Markdown
// file: lower case, spaces as hyphens, punctuation dropped, and -1, -2 for
// repeated headings.
func anchors(data []byte) map[string]bool {
	seen := make(map[string]int)
	out := make(map[string]bool)
	inCode := false
	for _, line := range strings.Split(string(data), "\n") {
		if strings.HasPrefix(strings.TrimSpace(line), "```") {
			inCode = !inCode
			continue
		}
		m := mdHeading.FindStringSubmatch(line)
		if inCode || m == nil {
			continue
		}
		a := slug(m[1])
		if n := seen[a]; n > 0 {
			out[fmt.Sprintf("%s-%d", a, n)] = true
		} else {
			out[a] = true
		}
		seen[a]++
	}
	return out
}

// slug turns a heading into its GitHub anchor.
func slug(heading string) string {
	var b strings.Builder
	for _, r := range strings.ToLower(heading) {
		switch {
		case r == ' ':
			b.WriteRune('-')
		case r == '-' || r == '_' || unicode.IsLetter(r) || unicode.IsDigit(r):
			b.WriteRune(r)
		}
	}
	return b.String()
}

// rsCommands are cbb's commands, from the match that runs them in
// member/src/lib.rs (between "let res = match cmd {" and its end), each with
// the function it calls ("" for one that runs in place).
func rsCommands(files map[string][]byte) [][2]string {
	src := string(files["member/src/lib.rs"])
	_, block, ok := strings.Cut(src, "let res = match cmd {")
	if !ok {
		return nil
	}
	block, _, _ = strings.Cut(block, "\n            };")
	var out [][2]string
	for _, m := range rsArm.FindAllStringSubmatch(block, -1) {
		fn := strings.TrimSuffix(m[2], "(")
		for _, n := range rsName.FindAllStringSubmatch(m[1], -1) {
			// cbb cbb: the program's name typed twice, which cbb explains.
			if n[1] != "cbb" {
				out = append(out, [2]string{n[1], fn})
			}
		}
	}
	return out
}

// checkCommands reports the commands of cbb that docs/reference/cli.md does
// not name.
func checkCommands(files map[string][]byte) []string {
	ref, ok := files[cliRef]
	if !ok {
		return nil
	}
	var problems []string
	for _, c := range rsCommands(files) {
		if !strings.Contains(string(ref), "`cbb "+c[0]) {
			problems = append(problems, fmt.Sprintf("%s:1: the command cbb %s (member/src/lib.rs) is not described", cliRef, c[0]))
		}
	}
	return problems
}

// sortedKeys returns the keys of m in order.
func sortedKeys[V any](m map[string]V) []string {
	keys := make([]string, 0, len(m))
	for k := range m {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	return keys
}

// envFile reports how a file names environment variables: as strings in
// code, or as a shell script, a systemd unit or PowerShell reads them; nil
// for other files.
func envFile(name string) *regexp.Regexp {
	switch path.Ext(name) {
	case ".go", ".rs", ".swift", ".kt":
		return envQuoted
	case ".sh", ".ps1", ".service":
		return envShell
	}
	return nil
}

// envVars returns the CBB_ environment variables that the files read, each
// with the first file that reads it.
func envVars(files map[string][]byte) map[string]string {
	vars := make(map[string]string)
	for _, name := range sortedKeys(files) {
		re := envFile(name)
		// repocheck's own tests name variables that do not exist.
		if re == nil || thirdPartyDir(name) != "" || strings.HasPrefix(name, "tools/repocheck/") {
			continue
		}
		for _, m := range re.FindAllStringSubmatch(string(files[name]), -1) {
			if _, ok := vars[m[1]]; !ok && !notEnv[m[1]] {
				vars[m[1]] = name
			}
		}
	}
	return vars
}

// envComment matches a comment line that names the variable name, in a shell
// script, a systemd unit, Rust or Kotlin.
func envComment(name string) *regexp.Regexp {
	return regexp.MustCompile(`(?m)^\s*(?:#|//|\*).*\b` + regexp.QuoteMeta(name) + `\b`)
}

// checkEnv reports the environment variables that neither
// docs/reference/config.md nor, for those of ownEnv, a comment of their file
// describes, and the entries of ownEnv that nothing reads or the page
// describes too.
func checkEnv(files map[string][]byte) []string {
	ref, ok := files[configRef]
	if !ok {
		return nil
	}
	vars := envVars(files)
	var problems []string
	for _, v := range sortedKeys(vars) {
		described := strings.Contains(string(ref), "`"+v+"`")
		file, own := ownEnv[v]
		switch {
		case own && described:
			problems = append(problems, fmt.Sprintf("%s:1: the environment variable %s is described here and is in ownEnv too (tools/repocheck/docs.go)", configRef, v))
		case own && !envComment(v).Match(files[file]):
			problems = append(problems, fmt.Sprintf("%s:1: no comment describes the environment variable %s", file, v))
		case !own && !described:
			problems = append(problems, fmt.Sprintf("%s:1: the environment variable %s (%s) is not described", configRef, v, vars[v]))
		}
	}
	for _, v := range sortedKeys(ownEnv) {
		if _, ok := files[ownEnv[v]]; ok && vars[v] == "" {
			problems = append(problems, fmt.Sprintf("%s:1: nothing reads the environment variable %s any more; take it out of ownEnv (tools/repocheck/docs.go)", ownEnv[v], v))
		}
	}
	return problems
}

// checkIndex reports the pages below docs/ that docs/README.md does not
// reach: by a link of its own, or by a link of the index page of a
// directory it links to.
func checkIndex(files map[string][]byte) []string {
	if _, ok := files["docs/README.md"]; !ok {
		return nil
	}
	reached := map[string]bool{"docs/README.md": true}
	queue := []string{"docs/README.md"}
	for len(queue) > 0 {
		from := queue[0]
		queue = queue[1:]
		for _, m := range mdPageRef.FindAllStringSubmatch(string(files[from]), -1) {
			to := path.Clean(path.Join(path.Dir(from), m[1]))
			if reached[to] || !strings.HasPrefix(to, "docs/") {
				continue
			}
			reached[to] = true
			if path.Base(to) == "README.md" {
				queue = append(queue, to)
			}
		}
	}
	var problems []string
	for _, name := range sortedKeys(files) {
		if strings.HasPrefix(name, "docs/") && strings.HasSuffix(name, ".md") && !reached[name] {
			problems = append(problems, fmt.Sprintf("%s:1: not reached from docs/README.md, the index", name))
		}
	}
	return problems
}

// newestRelease returns the major and minor version of the newest release
// in CHANGELOG.md, or false when it names none.
func newestRelease(files map[string][]byte) (major, minor int, ok bool) {
	m := released.FindSubmatch(files["CHANGELOG.md"])
	if m == nil {
		return 0, 0, false
	}
	major, _ = strconv.Atoi(string(m[1]))
	minor, _ = strconv.Atoi(string(m[2]))
	return major, minor, true
}

// checkPlanned reports the Markdown lines that call something planned for a
// version that is out already: it is built, moved to a later version, or
// dropped, and the line should say which.
func checkPlanned(files map[string][]byte) []string {
	major, minor, ok := newestRelease(files)
	if !ok {
		return nil
	}
	var problems []string
	for _, name := range sortedKeys(files) {
		if !strings.HasSuffix(name, ".md") || name == "CHANGELOG.md" {
			continue
		}
		for i, line := range strings.Split(string(files[name]), "\n") {
			for _, m := range plannedFor.FindAllStringSubmatch(line, -1) {
				ma, _ := strconv.Atoi(m[1])
				mi, _ := strconv.Atoi(m[2])
				if ma < major || ma == major && mi <= minor {
					problems = append(problems, fmt.Sprintf("%s:%d: %q, but %d.%d is released; say whether it is built, moved or dropped", name, i+1, m[0], ma, mi))
				}
			}
		}
	}
	return problems
}

// cliRef is the reference page of the commands.
const cliRef = "docs/reference/cli.md"

// rsFunction returns the body of the function a command calls, such as
// cmd_copy in member/src/lib.rs or cli::remove in member/src/cli.rs, and the
// file it is in.
func rsFunction(files map[string][]byte, fn string) (string, string) {
	file, name := "member/src/lib.rs", fn
	if mod, n, ok := strings.Cut(fn, "::"); ok {
		file, name = "member/src/"+mod+".rs", n
	}
	src := string(files[file])
	k := strings.Index(src, "fn "+name+"(")
	if k < 0 {
		return "", file
	}
	body := src[k:]
	if e := strings.Index(body, "\n}\n"); e >= 0 {
		body = body[:e]
	}
	return body, file
}

// checkFlags reports the flags of cbb's commands, as the functions that run
// them take them, that docs/reference/cli.md does not name in a line about
// their command.
func checkFlags(files map[string][]byte) []string {
	ref, ok := files[cliRef]
	if !ok {
		return nil
	}
	lines := strings.Split(string(ref), "\n")
	var problems []string
	for _, c := range rsCommands(files) {
		if c[1] == "" {
			continue
		}
		body, file := rsFunction(files, c[1])
		var about []string
		for _, l := range lines {
			if strings.Contains(l, "`cbb "+c[0]) {
				about = append(about, l)
			}
		}
		seen := map[string]bool{}
		matches := rsMatch.FindAllStringSubmatchIndex(body, -1)
		for _, f := range rsFlag.FindAllStringIndex(body, -1) {
			// Only the arms of a match on flag(...): another matches
			// subcommands or words.
			var on string
			for _, m := range matches {
				if m[0] < f[0] {
					on = body[m[2]:m[3]]
				}
			}
			if !strings.Contains(on, "flag(") {
				continue
			}
			for _, n := range rsSome.FindAllStringSubmatch(body[f[0]:f[1]], -1) {
				if seen[n[1]] {
					continue
				}
				seen[n[1]] = true
				if !anyContains(about, "-"+n[1]) {
					problems = append(problems, fmt.Sprintf("%s:1: the flag -%s of cbb %s (%s) is not described", cliRef, n[1], c[0], file))
				}
			}
		}
	}
	return problems
}

// anyContains reports whether any of lines contains s.
func anyContains(lines []string, s string) bool {
	for _, l := range lines {
		if strings.Contains(l, s) {
			return true
		}
	}
	return false
}

// devicesRef is the reference page with the ports table.
const devicesRef = "docs/reference/devices.md"

// checkPorts reports the ports that the code listens on by default and the
// ports table of docs/reference/devices.md does not name.
func checkPorts(files map[string][]byte) []string {
	ref, ok := files[devicesRef]
	if !ok {
		return nil
	}
	_, table, _ := strings.Cut(string(ref), "\n## Ports\n")
	table, _, _ = strings.Cut(table, "\n## ")
	ports := make(map[string]string)
	for _, name := range sortedKeys(files) {
		var res []*regexp.Regexp
		switch {
		case thirdPartyDir(name) != "" || strings.HasSuffix(name, "_test.go") || strings.HasPrefix(name, "tools/"):
			continue
		case strings.HasSuffix(name, ".go"):
			res = []*regexp.Regexp{goPort, listenPort}
		case strings.HasSuffix(name, ".rs"):
			res = []*regexp.Regexp{rsPort}
		}
		for _, re := range res {
			for _, m := range re.FindAllStringSubmatch(string(files[name]), -1) {
				if _, ok := ports[m[1]]; !ok {
					ports[m[1]] = name
				}
			}
		}
	}
	var problems []string
	for _, p := range sortedKeys(ports) {
		if !regexp.MustCompile(`\b` + p + `\b`).MatchString(table) {
			problems = append(problems, fmt.Sprintf("%s:1: the port %s (%s) is not in the ports table", devicesRef, p, ports[p]))
		}
	}
	return problems
}

// controlOp is an operation of the control socket in internal/control.
var controlOp = regexp.MustCompile(`(?m)^\tOp\w+\s+= "([a-z_-]+)"`)

// checkOps reports the operations of the control socket that no row of
// the list in docs/core-api.md, "The control socket's operations", starts
// with, and the header fields that neither that list
// nor section 8 of docs/protocol.md, "Local control socket", names.
func checkOps(files map[string][]byte) []string {
	const src, ref, list = "internal/control/control.go", "docs/protocol.md", "docs/core-api.md"
	code, ok1 := files[src]
	doc, ok2 := files[ref]
	api, ok3 := files[list]
	if !ok1 || !ok2 || !ok3 {
		return nil
	}
	section := string(doc)
	start := strings.Index(section, "\n## 8. ")
	if start < 0 {
		return []string{ref + ":1: section 8, the control socket, is missing"}
	}
	section = section[start+1:]
	if end := strings.Index(section, "\n## "); end >= 0 {
		section = section[:end]
	}
	ops := string(api)
	start = strings.Index(ops, "\n## The control socket's operations\n")
	if start < 0 {
		return []string{list + ":1: the control socket's operations are missing"}
	}
	ops = ops[start+1:]
	if end := strings.Index(ops, "\n#"); end >= 0 {
		ops = ops[:end]
	}
	var problems []string
	for _, f := range headerFields(string(code)) {
		if !strings.Contains(section, "`"+f+"`") && !strings.Contains(ops, "`"+f+"`") {
			problems = append(problems, fmt.Sprintf("%s:1: the control header field %s (%s) is described neither in section 8 nor in %s", ref, f, src, list))
		}
	}
	for _, m := range controlOp.FindAllSubmatch(code, -1) {
		op := string(m[1])
		if !strings.Contains(ops, "\n| `"+op+"` |") && !strings.Contains(section, "`"+op+"`") {
			problems = append(problems, fmt.Sprintf("%s:1: the control operation %s (%s) is not in the control socket's operations", list, op, src))
		}
	}
	return problems
}

// styled reports whether a Markdown file is a page for users or
// administrators, which the style rules cover.
func styled(name string) bool {
	return strings.HasPrefix(name, "docs/guide/") || strings.HasPrefix(name, "docs/admin/") ||
		name == "README.md" || name == "member/README.md" || name == "esp32/README.md" ||
		name == "packaging/docker/README.md"
}

// checkStyle reports the lines of the pages for users and administrators
// that tell the reader something is easy, or name the product in lowercase
// outside code, links and quotes.
func checkStyle(files map[string][]byte) []string {
	var problems []string
	for _, name := range sortedKeys(files) {
		if !styled(name) {
			continue
		}
		// code is inside a fenced block, span inside a code span that
		// goes on from an earlier line.
		code, span := false, false
		for i, line := range strings.Split(string(files[name]), "\n") {
			if strings.HasPrefix(strings.TrimSpace(line), "```") {
				code = !code
				continue
			}
			if code {
				continue
			}
			if span {
				line = "`" + line
			}
			if span = strings.Count(line, "`")%2 == 1; span {
				line += "`"
			}
			prose := notProse.ReplaceAllString(line, "")
			if m := easyWord.FindString(prose); m != "" {
				problems = append(problems, fmt.Sprintf("%s:%d: %q tells the reader it is easy; say what to do instead", name, i+1, m))
			}
		}
	}
	return problems
}

// jsonTag is a field's name in its JSON struct tag, headerStruct the start
// of internal/control's Header.
var (
	jsonTag      = regexp.MustCompile("`json:\"([a-z_]+)[,\"]")
	headerStruct = regexp.MustCompile(`(?m)^type Header struct \{`)
)

// headerFields returns the JSON names of the fields of internal/control's
// Header, the header of every message on the control socket.
func headerFields(code string) []string {
	loc := headerStruct.FindStringIndex(code)
	if loc == nil {
		return nil
	}
	body := code[loc[0]:]
	if end := strings.Index(body, "\n}"); end >= 0 {
		body = body[:end]
	}
	var fields []string
	for _, m := range jsonTag.FindAllStringSubmatch(body, -1) {
		fields = append(fields, m[1])
	}
	return fields
}
