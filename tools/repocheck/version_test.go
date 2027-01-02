// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"strings"
	"testing"
)

func TestCheckAndroidVersion(t *testing.T) {
	const changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.12.3] - 2026-12-01\n\n## [0.5.0] - 2026-10-26\n"
	tests := []struct {
		name       string
		properties string
		changelog  string
		want       []string
	}{
		{name: "the last release", properties: "# comment\nversionName=0.12.3\nversionCode=1203\n", changelog: changelog},
		{name: "an older release", properties: "versionName=0.5.0\nversionCode=500\n", changelog: changelog, want: []string{`versionName is "0.5.0", the last release in CHANGELOG.md is 0.12.3`, `versionCode is "500", want 1203`}},
		{name: "a wrong code", properties: "versionName=0.12.3\nversionCode=123\n", changelog: changelog, want: []string{`versionCode is "123", want 1203`}},
		{name: "no release yet", properties: "versionName=0.1.0\nversionCode=100\n", changelog: "# Changelog\n\n## [Unreleased]\n", want: []string{"no released version"}},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := checkAndroidVersion(map[string][]byte{androidVersion: []byte(tt.properties), "CHANGELOG.md": []byte(tt.changelog)})
			if len(got) != len(tt.want) {
				t.Fatalf("got %q, want %d problem(s)", got, len(tt.want))
			}
			for i, w := range tt.want {
				if !strings.Contains(got[i], w) {
					t.Errorf("problem %d = %q, want it to contain %q", i, got[i], w)
				}
			}
		})
	}
	if got := checkAndroidVersion(map[string][]byte{"CHANGELOG.md": []byte(changelog)}); got != nil {
		t.Errorf("without the file: %q", got)
	}
}

func TestCheckReleaseNotes(t *testing.T) {
	const changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.12.3] - 2026-12-01\n"
	files := func(notes map[string]string) map[string][]byte {
		f := map[string][]byte{androidVersion: []byte("versionName=0.12.3\nversionCode=1203\n"), "CHANGELOG.md": []byte(changelog)}
		for code, text := range notes {
			f[releaseNotes+code+".txt"] = []byte(text)
		}
		return f
	}
	tests := []struct {
		name  string
		notes map[string]string
		want  string
	}{
		{name: "this release's notes", notes: map[string]string{"1202": "Old.", "1203": "New.\n"}},
		{name: "no notes kept at all", notes: nil},
		{name: "forgotten", notes: map[string]string{"1202": "Old."}, want: "1203.txt: missing"},
		{name: "empty", notes: map[string]string{"1203": "\n"}, want: "1203.txt: empty"},
		{name: "too long", notes: map[string]string{"1203": strings.Repeat("\u044f", 501)}, want: "501 characters"},
		{name: "at the limit", notes: map[string]string{"1203": strings.Repeat("\u044f", 500)}},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := checkAndroidVersion(files(tt.notes))
			if tt.want == "" {
				if got != nil {
					t.Fatalf("got %q", got)
				}
				return
			}
			if len(got) != 1 || !strings.Contains(got[0], tt.want) {
				t.Fatalf("got %q, want %q", got, tt.want)
			}
		})
	}
}

func TestCheckSpecVersions(t *testing.T) {
	const changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.12.3] - 2026-12-01\n"
	const spec = "apps/silica/packaging/aurora5/tools.cbb.aurora.spec"
	tests := []struct {
		name string
		spec string
		want string
	}{
		{name: "the last release", spec: "Name: x\nVersion:    0.12.3\nRelease: 1\n"},
		{name: "the next release", spec: "Version: 0.13.0\n", want: `Version is "0.13.0", the last release in CHANGELOG.md is 0.12.3`},
		{name: "no version", spec: "Name: x\n", want: "no Version line"},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := checkSpecVersions(map[string][]byte{spec: []byte(tt.spec), "CHANGELOG.md": []byte(changelog)})
			if tt.want == "" {
				if got != nil {
					t.Fatalf("got %q", got)
				}
				return
			}
			if len(got) != 1 || !strings.Contains(got[0], tt.want) {
				t.Fatalf("got %q, want one problem containing %q", got, tt.want)
			}
		})
	}
	if got := checkSpecVersions(map[string][]byte{"CHANGELOG.md": []byte(changelog)}); got != nil {
		t.Errorf("without a spec: %q", got)
	}
}

func TestHarmonyVersion(t *testing.T) {
	const changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.12.3] - 2026-12-01\n"
	tests := []struct {
		name, app string
		want      []string
	}{
		{name: "the last release", app: `{"app": {"versionCode": 1203, "versionName": "0.12.3"}}`},
		{name: "an old version", app: `{"app": {"versionCode": 1, "versionName": "0.6.0"}}`, want: []string{`versionName is not "0.12.3"`, "versionCode is not 1203"}},
		{name: "no version", app: `{"app": {}}`, want: []string{"versionName", "versionCode"}},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := checkHarmonyVersion(map[string][]byte{harmonyApp: []byte(tt.app), "CHANGELOG.md": []byte(changelog)})
			if len(got) != len(tt.want) {
				t.Fatalf("got %q, want %d problems", got, len(tt.want))
			}
			for i, w := range tt.want {
				if !strings.Contains(got[i], w) {
					t.Errorf("problem %d: %q, want %q", i, got[i], w)
				}
			}
		})
	}
	if got := checkHarmonyVersion(map[string][]byte{"CHANGELOG.md": []byte(changelog)}); got != nil {
		t.Errorf("without the app: %q", got)
	}
	if got := checkHarmonyVersion(map[string][]byte{harmonyApp: []byte("{}")}); len(got) != 1 {
		t.Errorf("without a release: %q", got)
	}
}

func TestLinuxAbout(t *testing.T) {
	const changelog = "# Changelog\n\n## [Unreleased]\n\n## [0.12.3] - 2026-12-01\n\n## [0.5.0] - 2026-10-26\n"
	tests := []struct {
		name, about, changelog, want string
	}{
		{name: "the last release", about: `<release version="0.12.3" date="2026-12-01"/><release version="0.5.0" date="2026-10-26"/>`, changelog: changelog},
		{name: "an older release", about: `<release version="0.5.0" date="2026-10-26"/>`, changelog: changelog, want: `want "<release version=\"0.12.3\"`},
		{name: "another day", about: `<release version="0.12.3" date="2026-12-02"/>`, changelog: changelog, want: "2026-12-02"},
		{name: "no release in it", about: "<component/>", changelog: changelog, want: `the first release is ""`},
		{name: "no release yet", about: "<component/>", changelog: "## [Unreleased]\n", want: "no released version"},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := strings.Join(checkLinuxAbout(map[string][]byte{linuxAbout: []byte(tt.about), "CHANGELOG.md": []byte(tt.changelog)}), "\n")
			if (tt.want == "") != (got == "") || !strings.Contains(got, tt.want) {
				t.Fatalf("got %q, want %q", got, tt.want)
			}
		})
	}
	if got := checkLinuxAbout(map[string][]byte{"CHANGELOG.md": []byte(changelog)}); got != nil {
		t.Errorf("without the description: %q", got)
	}
}
