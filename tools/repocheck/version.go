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
	"unicode/utf8"
)

// androidVersion is the file with the Android apps' version, which their
// builds and F-Droid read (docs/apps.md, "F-Droid").
const androidVersion = "apps/android/version.properties"

// releaseNotes is where F-Droid and every store (tools/stores) read a
// release's notes, one file per version code.
const releaseNotes = "apps/android/app/fastlane/metadata/android/en-US/changelogs/"

// released matches a release's heading in CHANGELOG.md.
var released = regexp.MustCompile(`(?m)^## \[(\d+)\.(\d+)\.(\d+)\] - `)

// lastRelease returns the last release in CHANGELOG.md, as X.Y.Z, or "".
func lastRelease(changelog []byte) string {
	m := released.FindSubmatch(changelog)
	if m == nil {
		return ""
	}
	return fmt.Sprintf("%s.%s.%s", m[1], m[2], m[3])
}

// specVersion matches an RPM spec's Version line.
var specVersion = regexp.MustCompile(`(?m)^Version:\s*(\S+)\s*$`)

// checkSpecVersions checks that the Aurora and Sailfish app's RPM specs
// (apps/silica/packaging/TARGET/*.spec) carry the last release in
// CHANGELOG.md, like the Android apps' version: the release pull request
// moves them on, and every build before it is the last release.
func checkSpecVersions(files map[string][]byte) []string {
	var specs []string
	for name := range files {
		if ok, _ := path.Match("apps/silica/packaging/*/*.spec", name); ok {
			specs = append(specs, name)
		}
	}
	if len(specs) == 0 {
		return nil
	}
	sort.Strings(specs)
	want := lastRelease(files["CHANGELOG.md"])
	if want == "" {
		return []string{"CHANGELOG.md: no released version for the RPM specs to follow"}
	}
	var problems []string
	for _, name := range specs {
		m := specVersion.FindSubmatch(files[name])
		if m == nil {
			problems = append(problems, name+": no Version line")
		} else if string(m[1]) != want {
			problems = append(problems, fmt.Sprintf("%s: Version is %q, the last release in CHANGELOG.md is %s", name, m[1], want))
		}
	}
	return problems
}

// harmonyApp is the HarmonyOS app's version, which AppGallery reads from
// its package: the release step names a version by its version code in
// every store.
const harmonyApp = "apps/harmony/AppScope/app.json5"

var (
	harmonyCode = regexp.MustCompile(`"versionCode":\s*(\d+)`)
	harmonyName = regexp.MustCompile(`"versionName":\s*"([^"]*)"`)
)

// checkHarmonyVersion checks that the HarmonyOS app carries the last release
// in CHANGELOG.md, its versionCode X*10000 + Y*100 + Z like the Android
// apps', so that one version code names the release in every store.
func checkHarmonyVersion(files map[string][]byte) []string {
	data, ok := files[harmonyApp]
	if !ok {
		return nil
	}
	m := released.FindSubmatch(files["CHANGELOG.md"])
	if m == nil {
		return []string{"CHANGELOG.md: no released version for " + harmonyApp + " to follow"}
	}
	var n [3]int
	for i := range n {
		n[i], _ = strconv.Atoi(string(m[i+1]))
	}
	var problems []string
	want := fmt.Sprintf("%d.%d.%d", n[0], n[1], n[2])
	if name := harmonyName.FindSubmatch(data); name == nil || string(name[1]) != want {
		problems = append(problems, fmt.Sprintf("%s: versionName is not %q, the last release in CHANGELOG.md", harmonyApp, want))
	}
	if code := harmonyCode.FindSubmatch(data); code == nil || string(code[1]) != strconv.Itoa(n[0]*10000+n[1]*100+n[2]) {
		problems = append(problems, fmt.Sprintf("%s: versionCode is not %d, the last release's (X*10000 + Y*100 + Z)", harmonyApp, n[0]*10000+n[1]*100+n[2]))
	}
	return problems
}

// linuxAbout is the Linux app's description for the stores (AppStream), which
// names its releases, the newest first.
const linuxAbout = "packaging/linux/tools.cbb.CBB.metainfo.xml"

var (
	aboutRelease    = regexp.MustCompile(`<release version="([^"]*)" date="([^"]*)"`)
	releasedHeading = regexp.MustCompile(`(?m)^## \[(\d+\.\d+\.\d+)\] - (\S+)`)
)

// checkLinuxAbout checks that the newest release in the Linux app's
// description is the last one in CHANGELOG.md, with its day: a build in a
// sandbox takes its version from there.
func checkLinuxAbout(files map[string][]byte) []string {
	data, ok := files[linuxAbout]
	if !ok {
		return nil
	}
	last := releasedHeading.FindSubmatch(files["CHANGELOG.md"])
	if last == nil {
		return []string{"CHANGELOG.md: no released version for " + linuxAbout + " to follow"}
	}
	want := fmt.Sprintf(`<release version="%s" date="%s"`, last[1], last[2])
	if got := aboutRelease.Find(data); string(got) != want {
		return []string{fmt.Sprintf("%s: the first release is %q, want %q, the last one in CHANGELOG.md", linuxAbout, got, want)}
	}
	return nil
}

// checkAndroidVersion checks that the Android apps' version is the last
// release in CHANGELOG.md and that its versionCode is X*10000 + Y*100 + Z,
// so that the pull request that moves the changes under a new version also
// moves the apps on, and the tag's build is that version.
func checkAndroidVersion(files map[string][]byte) []string {
	data, ok := files[androidVersion]
	if !ok {
		return nil
	}
	props := make(map[string]string)
	for _, line := range strings.Split(string(data), "\n") {
		line = strings.TrimSpace(line)
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		if k, v, ok := strings.Cut(line, "="); ok {
			props[strings.TrimSpace(k)] = strings.TrimSpace(v)
		}
	}
	m := released.FindSubmatch(files["CHANGELOG.md"])
	if m == nil {
		return []string{"CHANGELOG.md: no released version for " + androidVersion + " to follow"}
	}
	var problems []string
	if want := fmt.Sprintf("%s.%s.%s", m[1], m[2], m[3]); props["versionName"] != want {
		problems = append(problems, fmt.Sprintf("%s: versionName is %q, the last release in CHANGELOG.md is %s", androidVersion, props["versionName"], want))
	}
	var n [3]int
	for i := range n {
		n[i], _ = strconv.Atoi(string(m[i+1]))
	}
	if want := strconv.Itoa(n[0]*10000 + n[1]*100 + n[2]); props["versionCode"] != want {
		problems = append(problems, fmt.Sprintf("%s: versionCode is %q, want %s for the last release", androidVersion, props["versionCode"], want))
	}
	return append(problems, checkReleaseNotes(files, props["versionCode"])...)
}

// checkReleaseNotes checks that the release pull request wrote the
// release's notes for F-Droid and Google Play, within their 500 characters,
// once the repository keeps such notes at all.
func checkReleaseNotes(files map[string][]byte, code string) []string {
	kept := false
	for name := range files {
		if strings.HasPrefix(name, releaseNotes) {
			kept = true
			break
		}
	}
	if !kept || code == "" {
		return nil
	}
	name := releaseNotes + code + ".txt"
	notes, ok := files[name]
	if !ok {
		return []string{name + ": missing; the release's notes for F-Droid and Google Play"}
	}
	if n := utf8.RuneCount(bytes.TrimSpace(notes)); n > 500 {
		return []string{fmt.Sprintf("%s: %d characters, F-Droid and Google Play take at most 500", name, n)}
	} else if n == 0 {
		return []string{name + ": empty"}
	}
	return nil
}
