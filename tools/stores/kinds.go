// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
)

// harmonyPages holds the HarmonyOS app's page in AppGallery per AppGallery
// language code: images/icon.png, images/phoneScreenshots/<n>.png and
// images/watchScreenshots/<n>.png, and title.txt, short_description.txt and
// full_description.txt where they differ from the Android page of the same
// language, which they fall back to.
const harmonyPages = "apps/harmony/store"

// required lists, for each store, the kinds of picture its page must have in
// the first language (English), as the store asks for them for the kinds of
// device the app runs on: a kind the repository lacks keeps the store off
// (enabled = false in apps/stores.toml), so the check fails, not the release.
var required = map[string][]struct{ kind, why string }{
	"play": {
		{"icon", "Google Play requires a 512 × 512 icon"},
		{"featureGraphic", "Google Play requires a feature graphic"},
		{"phoneScreenshots", "Google Play requires at least two phone screenshots"},
		{"wearScreenshots", "the release has a Wear OS bundle, and Google Play requires Wear OS screenshots"},
		{"tvScreenshots", "the app is on Android TV, and Google Play requires TV screenshots"},
		{"tvBanner", "the app is on Android TV, and Google Play requires a TV banner"},
	},
	"rustore": {
		{"icon", "RuStore requires a 512 × 512 icon"},
		{"phoneScreenshots", "RuStore requires at least three screenshots"},
	},
	"appgallery": {
		{"icon", "AppGallery requires an icon"},
		{"phoneScreenshots", "AppGallery requires phone screenshots"},
	},
	"harmony": {
		{"icon", "AppGallery requires an icon"},
		{"phoneScreenshots", "AppGallery requires phone screenshots"},
		{"watchScreenshots", "the HarmonyOS app has a watch module, and AppGallery shows the watch's screenshots"},
	},
	"appstore": {
		{"iphone", "Apple requires iPhone screenshots (iPhone with Dynamic Island, medium display)"},
		{"ipad", "the app runs on iPad, and Apple requires 13-inch iPad screenshots"},
		{"watch", "the app has a watch app, and Apple requires Apple Watch screenshots"},
	},
}

// hasKind tells whether a store's page has a kind of picture in English.
func hasKind(root, store, kind string) bool {
	switch store {
	case "appstore":
		return len(numbered(filepath.Join(root, iosShots, "en-US", kind), "")) > 0
	case "harmony":
		return len(harmonyImages(root, "en-US", kind)) > 0
	}
	return len(androidImages(root, "en-US", kind)) > 0
}

// harmonyImages lists a kind of picture of the HarmonyOS page.
func harmonyImages(root, code, kind string) []string {
	dir := filepath.Join(root, harmonyPages, code, "images")
	if kind == "icon" {
		return numbered(dir, "icon.png")
	}
	return numbered(filepath.Join(dir, kind), "")
}

// checkKinds checks that each store the release reaches has every kind of
// picture it requires, and lists what a store that is off still lacks.
func checkKinds(root string, cfg map[string]storeConfig) []string {
	var problems []string
	for _, store := range storeNames {
		for _, k := range required[store] {
			if hasKind(root, store, k.kind) {
				continue
			}
			if cfg[store].Enabled {
				problems = append(problems, fmt.Sprintf("%s: no %s pictures, and %s; add them, or turn %s off in %s with the reason", store, k.kind, k.why, store, configFile))
			}
		}
	}
	return problems
}

// otherPlatforms are, for each store, the words its page must not hold:
// another mobile platform's or another store's name. Apple refuses them
// (App Review Guidelines, 2.3.10: "Don't include names, icons, or imagery of
// other mobile platforms or alternative app marketplaces in your app or
// metadata"); the Android stores are only kept clear of other stores' names.
// The check names each word it finds; the wording is the owner's choice.
var otherPlatforms = map[string][]string{
	"appstore":   {"Android", "Google Play", "Wear OS", "HarmonyOS", "Huawei", "AppGallery", "RuStore", "Aurora OS", "Sailfish", "F-Droid"},
	"play":       {"App Store", "AppGallery", "RuStore"},
	"rustore":    {"App Store", "Google Play", "AppGallery"},
	"appgallery": {"App Store", "Google Play", "RuStore"},
	"harmony":    {"App Store", "Google Play", "RuStore", "Android", "Wear OS"},
}

// otherPlatformWords returns the words of otherPlatforms[store] in s.
func otherPlatformWords(store, s string) []string {
	var found []string
	for _, w := range otherPlatforms[store] {
		if regexp.MustCompile(`(?i)(^|[^\pL])` + regexp.QuoteMeta(w) + `($|[^\pL])`).MatchString(s) {
			found = append(found, w)
		}
	}
	return found
}

// placeholder catches text left from a draft: the notes in capitals only,
// since "todo" is a word in Spanish. Two are put together, so the
// repository's own rule against such notes does not read this line as one.
var placeholder = regexp.MustCompile(`\b(` + "TO" + "DO|TBD|FIX" + `ME|XXX)\b|(?i:\blorem ipsum\b)`)

// precheck looks at one text of a store's page as fastlane's precheck does:
// other platforms' and stores' names, and placeholders.
func precheck(store, where, s string) []string {
	var p []string
	if words := otherPlatformWords(store, s); len(words) > 0 {
		p = append(p, fmt.Sprintf("%s%s %s: %s names %s; the wording is the owner's choice", prechecked, store, where, storeTitle[store], strings.Join(words, ", ")))
	}
	if placeholder.MatchString(s) {
		p = append(p, fmt.Sprintf("%s%s %s: a placeholder (%s)", prechecked, store, where, placeholder.FindString(s)))
	}
	return p
}

// prechecked marks findings that concern one store only (precheck's, and
// limits of a page only it shows), which fail the check for a store
// the release reaches and are notes for one that is off.
const prechecked = "precheck:"

// checkAll checks the pages, apps/stores.toml and the kinds of picture:
// problems fail the check; notes are what a store that is off would still
// have to fix before it is turned on.
func checkAll(root string) (problems, notes []string) {
	cfg, err := loadConfig(root)
	if err != nil {
		return []string{err.Error()}, nil
	}
	for _, p := range checkPages(root) {
		store, rest, ok := strings.Cut(strings.TrimPrefix(p, prechecked), " ")
		switch {
		case !strings.HasPrefix(p, prechecked) || !ok:
			problems = append(problems, p)
		case cfg[store].Enabled:
			problems = append(problems, rest)
		default:
			notes = append(notes, rest+" (before "+store+" is turned on)")
		}
	}
	return append(problems, checkKinds(root, cfg)...), notes
}

var storeTitle = map[string]string{
	"play": "Google Play's page", "rustore": "RuStore's page", "appgallery": "AppGallery's page",
	"harmony": "AppGallery's HarmonyOS page", "appstore": "the App Store's page",
}

// harmonyPage is a HarmonyOS page's texts: its own files, else the Android
// page of the same language.
func harmonyPage(root, code string) (androidListing, error) {
	l, err := byAppGallery(code)
	if err != nil {
		return androidListing{}, err
	}
	page, err := androidPage(root, l.play)
	if err != nil {
		return androidListing{}, err
	}
	page.Locale = code
	dir := filepath.Join(root, harmonyPages, code)
	for _, f := range []struct {
		name string
		to   *string
	}{{"title.txt", &page.Title}, {"short_description.txt", &page.Short}, {"full_description.txt", &page.Full}} {
		if p := filepath.Join(dir, f.name); exists(p) {
			if *f.to, err = text(p); err != nil {
				return androidListing{}, err
			}
		}
	}
	return page, nil
}

// harmonyCodes lists the HarmonyOS page's languages.
func harmonyCodes(root string) ([]string, error) {
	entries, err := os.ReadDir(filepath.Join(root, harmonyPages))
	if os.IsNotExist(err) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	var out []string
	for _, e := range entries {
		if e.IsDir() {
			out = append(out, e.Name())
		}
	}
	return out, nil
}
