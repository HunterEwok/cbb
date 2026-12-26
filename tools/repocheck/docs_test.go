// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"strings"
	"testing"
)

func TestCheckDocs(t *testing.T) {
	files := map[string][]byte{
		"README.md":          []byte("# Read me\n"),
		"docs/design.md":     []byte("# Design\n\n## The iPhone button\n\n## Sync over the internet (planned)\n\n## Notes\n\n## Notes\n\n```sh\n# not a heading\n```\n"),
		"member/src/main.rs": []byte("fn main() {}\n"),
	}
	tests := []struct {
		name, file, content string
		want                []string
	}{
		{name: "a file", file: "docs/a.md", content: "[d](design.md) [r](../README.md) [l](../member/src/main.rs)\n"},
		{name: "a directory", file: "README.md", content: "[core](member/src/)\n"},
		{name: "web and mail links", file: "README.md", content: "[w](https://example.org/x.md) [m](mailto:a@example.org)\n"},
		{name: "anchors", file: "docs/a.md", content: "[a](design.md#the-iphone-button) [b](design.md#sync-over-the-internet-planned) [c](design.md#notes-1)\n"},
		{name: "an anchor in the same file", file: "docs/design.md", content: "# Design\n\n## Build\n\nSee [build](#build).\n"},
		{
			name: "a missing file", file: "docs/a.md", content: "ok\n[x](missing.md)\n",
			want: []string{"docs/a.md:2: link to missing.md, which is not in the repository"},
		},
		{
			name: "a missing anchor", file: "docs/a.md", content: "[x](design.md#roadmap)\n",
			want: []string{"docs/a.md:1: link to design.md#roadmap: docs/design.md has no heading for #roadmap"},
		},
		{
			name: "a heading inside code", file: "docs/a.md", content: "[x](design.md#not-a-heading)\n",
			want: []string{"has no heading for #not-a-heading"},
		},
		{name: "a translated page keeps its original's links", file: "site/docs/ru/guide/a.md", content: "[x](design.md#roadmap) [y](missing.md)\n"},
		{name: "not Markdown", file: "a.sh", content: "# [x](missing.md)\n"},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			all := map[string][]byte{tt.file: []byte(tt.content)}
			for k, v := range files {
				if _, ok := all[k]; !ok {
					all[k] = v
				}
			}
			got := checkDocs(tt.file, []byte(tt.content), all)
			if len(got) != len(tt.want) {
				t.Fatalf("checkDocs() = %q, want %d problems containing %q", got, len(tt.want), tt.want)
			}
			for i, w := range tt.want {
				if !strings.Contains(got[i], w) {
					t.Errorf("problem %d = %q, want it to contain %q", i, got[i], w)
				}
			}
		})
	}
}

// TestCheckOldName finds the old names in every spelling and in any file,
// the changelog and code included, and leaves the new name alone.
func TestCheckOldName(t *testing.T) {
	short, long := "clip"+"bridge", "Clip"+"board "+"Bridge"
	full := "Copy" + " Beyond Borders"
	for _, c := range []struct {
		file, content string
		want          int
	}{
		{"docs/a.md", "Run " + short + " join.\n", 1},
		{"docs/a.md", "Install " + long + ".\n", 1},
		{"CHANGELOG.md", "x\n" + short + " is gone.\n", 1},
		{"docs/a.md", "```sh\nrm -rf /var/lib/" + strings.ToLower(strings.ReplaceAll(long, " ", "")) + "\n```\n", 1},
		{"a.go", "import \"github.com/HunterEwok/" + strings.ToLower(strings.ReplaceAll(long, " ", "")) + "/x\"\n", 1},
		{"a.swift", "import " + strings.ReplaceAll(long, " ", "") + "Kit\n", 1},
		{"a.kt", strings.ToLower(strings.ReplaceAll(long, " ", "_")) + "\n", 1},
		{"README.md", "# " + full + "\n", 1},
		{"a.swift", "let name = \"" + strings.ReplaceAll(full, " ", "") + "\"\n", 1},
		{"docs/a.md", "Connect Beyond Borders, `cbb`, cbb.local, CBBKit and a clipboard.\n", 0},
	} {
		got := checkOldName(c.file, []byte(c.content))
		if len(got) != c.want {
			t.Errorf("checkOldName(%q, %q) = %q, want %d problems", c.file, c.content, got, c.want)
		}
		for _, p := range got {
			if !strings.Contains(p, "an old name") {
				t.Errorf("problem %q", p)
			}
		}
	}
}

func TestSlug(t *testing.T) {
	for heading, want := range map[string]string{
		"Sync over the internet (planned)":    "sync-over-the-internet-planned",
		"9. The phone as the root":            "9-the-phone-as-the-root",
		"The holder of `cbb.local`":           "the-holder-of-cbblocal",
		"Android: the clipboard without taps": "android-the-clipboard-without-taps",
		"Mac → Linux":                         "mac--linux",
	} {
		if got := slug(heading); got != want {
			t.Errorf("slug(%q) = %q, want %q", heading, got, want)
		}
	}
}

// libRs is a stand-in for member/src/lib.rs: the match that runs the
// commands, and the functions two of them call.
const libRs = `fn main() {
            let res = match cmd {
                "pair" if in_group(&g) => admit_cli::pair(&g, rest),
                "copy" => cmd_copy(&g, rest),
                "freeze" | "unfreeze" => cli::freeze(&g, rest, cmd == "freeze"),
                "version" | "-version" => {
                    Ok(())
                }
                "cbb" if !rest.is_empty() => {
                    std::process::exit(2)
                }
            };
}

fn cmd_copy(g: &Global, args: &[String]) -> Result<()> {
    for a in args {
        match flag(a) {
            Some("secret") | Some("x") => {}
            Some("from") if true => {}
            _ => {}
        }
    }
    match args.first().map(String::as_str) {
        Some("words") => {}
        _ => {}
    }
    if word.as_deref() != Some("off") {}
}
`

func TestCheckCommands(t *testing.T) {
	files := map[string][]byte{
		"member/src/lib.rs":     []byte(libRs),
		"docs/reference/cli.md": []byte("`cbb copy` sends. `cbb freeze` freezes.\n\n## Installers\n\n`cbb version` prints.\n"),
	}
	got := checkCommands(files)
	want := []string{"cbb pair", "cbb unfreeze"}
	if len(got) != len(want) {
		t.Fatalf("checkCommands() = %q, want %d problems", got, len(want))
	}
	for i, w := range want {
		if !strings.Contains(got[i], "the command "+w+" ") {
			t.Errorf("problem %d = %q, want it to name %q", i, got[i], w)
		}
	}
}

func TestCheckEnv(t *testing.T) {
	files := map[string][]byte{
		"internal/a.go":                 []byte(`v := os.Getenv("CBB_PORT"); w := os.Getenv("CBB_GONE"); x.atoms["CBB_SELECTION"]`),
		"packaging/get.sh":              []byte(`attestation=${CBB_ATTESTATION:-check}; echo $CBB_SHELL`),
		"packaging/w/get.ps1":           []byte(`if ($env:CBB_VERIFY -eq 'skip') {}`),
		"packaging/x.service":           []byte("Environment=CBB_UNIT=\n"),
		"internal/third_party/lib/x.go": []byte(`os.Getenv("CBB_COPIED")`),
		"docs/reference/config.md":      []byte("`CBB_PORT` and `CBB_ATTESTATION`, `CBB_VERIFY`."),
	}
	got := checkEnv(files)
	want := []string{"CBB_GONE", "CBB_SHELL", "CBB_UNIT"}
	if len(got) != len(want) {
		t.Fatalf("checkEnv() = %q, want %d problems", got, len(want))
	}
	for i, w := range want {
		if !strings.Contains(got[i], "variable "+w+" ") {
			t.Errorf("problem %d = %q, want it to name %s", i, got[i], w)
		}
	}
}

// TestCheckOwnEnv keeps a variable of ownEnv described in a comment of its
// file, off the page, and read by something.
func TestCheckOwnEnv(t *testing.T) {
	const script = "site/deploy/cbb-traffic.sh"
	described := "# CBB_TRAFFIC_IFACE is the interface, CBB_TRAFFIC_OUT the file.\n"
	read := "IFACE=${CBB_TRAFFIC_IFACE:-eth0}\nOUT=${CBB_TRAFFIC_OUT:-/x}\n"
	for _, c := range []struct {
		name, script, page string
		want               []string
	}{
		{"described", described + read, "", nil},
		{"no comment", "# CBB_TRAFFIC_IFACE is the interface.\n" + read, "", []string{"no comment describes the environment variable CBB_TRAFFIC_OUT"}},
		{"on the page too", described + read, "`CBB_TRAFFIC_OUT`", []string{"CBB_TRAFFIC_OUT is described here and is in ownEnv too"}},
		{"not read", described + "IFACE=${CBB_TRAFFIC_IFACE:-eth0}\n", "", []string{"nothing reads the environment variable CBB_TRAFFIC_OUT any more"}},
		{"in no list", described + read + "echo $CBB_TRAFFIC_NEW\n", "", []string{"CBB_TRAFFIC_NEW (site/deploy/cbb-traffic.sh) is not described"}},
	} {
		got := checkEnv(map[string][]byte{script: []byte(c.script), configRef: []byte(c.page)})
		if len(got) != len(c.want) {
			t.Errorf("%s: checkEnv() = %q, want %q", c.name, got, c.want)
			continue
		}
		for i, w := range c.want {
			if !strings.Contains(got[i], w) {
				t.Errorf("%s: problem %d = %q, want it to contain %q", c.name, i, got[i], w)
			}
		}
	}
}

func TestCheckIndex(t *testing.T) {
	files := map[string][]byte{
		"docs/README.md":       []byte("[a](guide/a.md) [d](admin/README.md#top)"),
		"docs/guide/a.md":      []byte("[b](b.md)"),
		"docs/guide/b.md":      nil,
		"docs/admin/README.md": []byte("[1](x.md)"),
		"docs/admin/x.md":      nil,
		"docs/images/x.svg":    nil,
	}
	got := checkIndex(files)
	if len(got) != 1 || !strings.HasPrefix(got[0], "docs/guide/b.md:1:") {
		t.Fatalf("checkIndex() = %q, want only docs/guide/b.md", got)
	}
}

func TestCheckPlanned(t *testing.T) {
	files := map[string][]byte{
		"CHANGELOG.md":    []byte("## [Unreleased]\n\nplanned for 0.4\n\n## [0.5.0] - 2026-10-26\n"),
		"docs/planned.md": []byte("1. **Planned for 0.5.** x\n2. planned for 0.6\n3. planned for 0.10\n4. Planned for 0.4.\n"),
	}
	got := checkPlanned(files)
	if len(got) != 2 || !strings.HasPrefix(got[0], "docs/planned.md:1:") || !strings.HasPrefix(got[1], "docs/planned.md:4:") {
		t.Fatalf("checkPlanned() = %q, want lines 1 and 4 of docs/planned.md", got)
	}
}

func TestCheckFlags(t *testing.T) {
	files := map[string][]byte{
		"member/src/lib.rs":       []byte(libRs),
		"member/src/admit_cli.rs": []byte("pub fn pair(g: &Global, args: &[String]) -> Result<()> {\n    match flag(&args[0]) {\n        Some(\"admin\") => {}\n        _ => {}\n    }\n}\n"),
		"docs/reference/cli.md":   []byte("| `cbb copy [-secret]` | from a file with `-from` |\n| `cbb pair` | |\n\nAlso -admin, but not about the command.\n"),
	}
	got := checkFlags(files)
	want := []string{"the flag -admin of cbb pair ", "the flag -x of cbb copy "}
	if len(got) != len(want) {
		t.Fatalf("checkFlags() = %q, want %d problems", got, len(want))
	}
	for i, w := range want {
		if !strings.Contains(got[i], w) {
			t.Errorf("problem %d = %q, want it to name %q", i, got[i], w)
		}
	}
}

func TestCheckPorts(t *testing.T) {
	files := map[string][]byte{
		"internal/mdns/mdns.go":       []byte("const Port = 5353\n"),
		"internal/service/service.go": []byte("const (\n\tMemberPort = 8764\n\tbacklog = 32\n)\n"),
		"cmd/cbb-helper/main.go":      []byte(`v := fs.String("listen", ":443", "")`),
		"member/src/tunnel.rs":        []byte("const MEMBER_PORT: u16 = 8765;\n"),
		"internal/third_party/x/x.go": []byte("const Port = 9999\n"),
		"internal/service/x_test.go":  []byte("const testPort = 1234\n"),
		"docs/reference/devices.md":   []byte("# Devices\n\n## Ports\n\n| TCP 8764 | | UDP 5353 |\n\n## Files\n\n443\n"),
	}
	got := checkPorts(files)
	want := []string{"the port 443 ", "the port 8765 "}
	if len(got) != len(want) {
		t.Fatalf("checkPorts() = %q, want %d problems", got, len(want))
	}
	for i, w := range want {
		if !strings.Contains(got[i], w) {
			t.Errorf("problem %d = %q, want it to name %q", i, got[i], w)
		}
	}
}

func TestCheckOps(t *testing.T) {
	files := map[string][]byte{
		"internal/control/control.go": []byte("const (\n\tOpCopy       = \"copy\" // a copy\n\tOpPasteOn = \"paste_on\"\n\tOpNew = \"new\"\n\tOpThaw = \"thaw\"\n\tOpPart = \"part\"\n)\n"),
		"docs/protocol.md":            []byte("# P\n\n## 7. Before\n\n`new`\n\n## 8. Local control socket\n\nparts as `part` messages\n\n## 9. After\n\n| `new` | |\n"),
		"docs/core-api.md":            []byte("# C\n\n## The control socket's operations\n\n| `op` | `args` |\n|---|---|\n| `copy` | none |\n| `paste_on` | none |\n| `thaw` | none |\n\n## Operations\n\n| `new` | |\n"),
	}
	got := checkOps(files)
	if len(got) != 1 || !strings.Contains(got[0], "operation new ") {
		t.Fatalf("checkOps() = %q, want one problem naming new", got)
	}
}

func TestCheckStyle(t *testing.T) {
	files := map[string][]byte{
		"docs/guide/a.md": []byte("Simply run it.\n`cbb simply` and [setup](easy.md) and \"easy\"\n```\neasy\n```\nIt is easy.\nSee https://example.com/easy and /usr/share/easy.\nIn `a\neasy b` too.\n"),
		"docs/design.md":  []byte("It cannot simply go inside it.\n"),
	}
	got := checkStyle(files)
	want := []string{"docs/guide/a.md:1: \"Simply\"", "docs/guide/a.md:6: \"easy\"", "docs/guide/a.md:7: \"easy\""}
	if len(got) != len(want) {
		t.Fatalf("checkStyle() = %q, want %d problems", got, len(want))
	}
	for i, w := range want {
		if !strings.HasPrefix(got[i], w) {
			t.Errorf("problem %d = %q, want it to start with %q", i, got[i], w)
		}
	}
}

func TestCheckOpsHeader(t *testing.T) {
	files := map[string][]byte{
		"internal/control/control.go": []byte("type Header struct {\n\tOp string `json:\"op\"`\n\tLen int `json:\"len,omitempty\"` // the length\n\tRelayKey string `json:\"relay_key,omitempty\"`\n}\n\ntype Other struct {\n\tX int `json:\"x\"`\n}\n"),
		"docs/protocol.md":            []byte("# P\n\n## 8. Local control socket\n\n| `op` | string |\n\n## 9. After\n\n`len`\n"),
		"docs/core-api.md":            []byte("# C\n\n## The control socket's operations\n\n| `away` | `relay`, `relay_key` | |\n\n## After\n\n`len`\n"),
	}
	got := checkOps(files)
	if len(got) != 1 || !strings.Contains(got[0], "header field len ") {
		t.Fatalf("checkOps() = %q, want one problem naming len", got)
	}
}

// TestCheckGoneName finds the names of what the project removed, outside
// the files that tell its history, and leaves today's names alone.
func TestCheckGoneName(t *testing.T) {
	tag, tunnel, dir := "cbb"+"wasm", "go"+"mobile", "internal/"+"core"
	for _, c := range []struct {
		file, content string
		want          int
	}{
		{"a.go", "//go:build " + tag + "\n", 1},
		{"docs/a.md", "The phones bind Go with " + tunnel + ".\n", 1},
		{"a.go", "import \"github.com/HunterEwok/cbb/" + dir + "\"\n", 1},
		{"CHANGELOG.md", dir + " is gone.\n", 0},
		{"tools/repocheck/removed-tests.txt", "a_test.go TestA: Phones bind Go with " + tunnel + ".\n", 0},
		{"a.swift", "import CCbbCore\n", 0},
		{"a.go", "the Rust core in " + dir + "s and internal/coreapi\n", 0},
	} {
		got := checkGoneName(c.file, []byte(c.content))
		if len(got) != c.want {
			t.Errorf("checkGoneName(%q, %q) = %q, want %d problems", c.file, c.content, got, c.want)
		}
	}
}

// TestCheckTunnelWord finds the names of the tunnel outside the history
// and the files that may name it, and leaves alone a person's VPN, the
// tunnels of other programs and letters that only look like a name.
func TestCheckTunnelWord(t *testing.T) {
	wg, hidden := "Wire"+"Guard", "Amne"+"zia"+"WG"
	for _, c := range []struct {
		file, content string
		want          int
	}{
		{"docs/bus.md", "Over " + wg + ".\n", 1},
		{"README.md", "a\n" + hidden + "\nb\n" + strings.ToLower(wg) + "\n", 2},
		{"engine/src/a.rs", "s(\"strict_" + "networks\")\n", 1},
		{"engine/src/a.rs", "a.obfuscate_" + "on || a.obfuscate_" + "off\n", 1},
		{"member/src/a.rs", "\"tunnel_" + "blocked\" => x\n", 1},
		{"member/src/a.rs", "// as internal/" + "tunnel does\n", 1},
		{"member/src/a.rs", "mod a" + "wg;\n", 1},
		{"a.toml", "gota" + "tun = \"1\"\n", 1},
		{"docs/guide/privacy.md", wg + "\n", 1},
		{"site/docs/ru/guide/privacy.md", wg + "\n", 0},
		{"site/docsbook.md", wg + "\n", 1},
		{"docs/admin/routers.md", wg + "\n", 0},
		{"packaging/openwrt/cbb.init", "a" + "wg*\n", 0},
		{"api/proto/cbb/api/v1/away.proto", "reserved \"obfuscate_" + "on\";\n", 0},
		{"core/src/vless.rs", wg + "'s port\n", 0},
		{"CHANGELOG.md", wg + " is gone.\n", 0},
		{"tools/repocheck/removed-tests.txt", "a.rs a: " + wg + " is gone\n", 0},
		{"a.png", "\x00" + wg, 0},
		{"docs/bus.md", "neither a tunnel nor the mobile one; an SSH tunnel; obfuscated code\n", 0},
		{"a.txt", "drawgirl awgx AWG=\n", 0},
	} {
		got := checkTunnelWord(c.file, []byte(c.content))
		if len(got) != c.want {
			t.Errorf("checkTunnelWord(%q, %q) = %q, want %d problems", c.file, c.content, got, c.want)
		}
	}
}

// TestCheckAwayWord finds the retired words (awayWord, homeWord) and
// their translations outside the history, across a line break too, and
// leaves the local network, the internet and the code's away and home
// names alone.
func TestCheckAwayWord(t *testing.T) {
	away, ru, zh := "away from "+"home", "\u0432\u043d\u0435 "+"\u0434\u043e\u043c\u0430", "\u79bb"+"\u5bb6"
	for _, c := range []struct {
		file, content string
		want          int
	}{
		{"docs/guide/a.md", "Sync " + away + ".\n", 1},
		{"apps/l10n/en.json", "  \"Away from\nhome\": \"x\",\n", 1},
		{"member/src/a.rs", "tr!(\"sync away-from-" + "home\")\n", 1},
		{"site/docs/ru/guide/a.md", "\u0421\u0438\u043d\u0445\u0440\u043e\u043d\u0438\u0437\u0430\u0446\u0438\u044f " + ru + ".\n", 1},
		{"site/docs/ru/guide/a.md", "\u0423\u0441\u0442\u0440\u043e\u0439\u0441\u0442\u0432\u0430 " + ru + "\n\u0438 \u0434\u043e\u043c\u0430.\n", 1},
		{"site/docs/zh/guide/a.md", zh + "\u540c\u6b65\n", 1},
		{"site/docs/ru/guide/a.md", "\u0423\u0441\u0442\u0440\u043e\u0439\u0441\u0442\u0432\u0430 \u0432\u043d\u0435 \u0434\u043e\u043c\u0430\u0448\u043d\u0435\u0439 \u0441\u0435\u0442\u0438.\n", 1},
		{"docs/guide/a.md", "Sync on the " + "home\nnetwork.\n", 1},
		{"apps/l10n/es.json", "  \"x\": \"en la red de " + "casa\",\n", 1},
		{"site/docs/zh/guide/a.md", "\u5bb6\u5ead" + "\u7f51\u7edc\n", 1},
		{"docs/guide/a.md", "Sync on the local network, over the internet, with --home-cgnat.\n", 0},
		{"member/src/a.rs", "Network::Home; // the home window\n", 0},
		{"member/src/a.rs", "use crate::away::Away; // max-copy-away\n", 0},
		{"CHANGELOG.md", "Sync " + away + ".\n", 0},
		{"tools/repocheck/removed-tests.txt", "a_test.go TestA: Sync " + away + ".\n", 0},
	} {
		got := checkAwayWord(c.file, []byte(c.content))
		if len(got) != c.want {
			t.Errorf("checkAwayWord(%q, %q) = %q, want %d problems", c.file, c.content, got, c.want)
		}
	}
}

// TestCheckGoneWord finds a lite or full member in the pages and the
// website's texts, but not in the history or the code.
func TestCheckGoneWord(t *testing.T) {
	for _, c := range []struct {
		file, content string
		want          int
	}{
		{"docs/guide/a.md", "A lite member joins the same way.\n", 1},
		{"README.md", "on a Full member and\n", 1},
		{"docs/a.md", "the lite-device list\n", 1},
		{"site/l10n/ru.json", "  \"Lite member\": \"x\",\n", 1},
		{"member/l10n/es.json", "  \"run cbb pair on a full member\": \"x\",\n", 1},
		{"CHANGELOG.md", "The lite member syncs.\n", 0},
		{"tools/repocheck/removed-tests.txt", "a_test.go TestA: The lite member syncs.\n", 0},
		{"member/src/a.rs", "// as a full member does\n", 0},
		{"docs/a.md", "a small device, the full memberships\n", 0},
	} {
		got := checkGoneWord(c.file, []byte(c.content))
		if len(got) != c.want {
			t.Errorf("checkGoneWord(%q, %q) = %q, want %d problems", c.file, c.content, got, c.want)
		}
	}
}
