// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
)

// The kinds of picture of the Android pages, as Google Play's API names
// them, with what Google Play, RuStore and AppGallery take of each.
var androidKinds = []struct {
	kind     string
	min, max int // how many; 0, 0 for a single picture
	w, h     int // its exact size, when it has one
}{
	{"icon", 0, 0, 512, 512},
	{"featureGraphic", 0, 0, 1024, 500},
	{"tvBanner", 0, 0, 1280, 720},
	{"phoneScreenshots", 2, 8, 0, 0},
	{"sevenInchScreenshots", 0, 8, 0, 0},
	{"tenInchScreenshots", 0, 8, 0, 0},
	{"tvScreenshots", 0, 8, 0, 0},
	{"wearScreenshots", 0, 8, 0, 0},
}

// checkPages checks the store pages against every store's limits, without
// a network, and returns what does not fit.
func checkPages(root string) []string {
	var problems []string
	bad := func(format string, a ...any) { problems = append(problems, fmt.Sprintf(format, a...)) }
	tooLong := func(what, s string, limit int, store string) {
		if n := chars(s); n > limit {
			bad("%s: %d characters, %s takes %d", what, n, store, limit)
		}
	}
	_, code, err := version(root)
	if err != nil {
		return []string{err.Error()}
	}

	pages, err := androidPagesAll(root)
	if err != nil {
		return []string{err.Error()}
	}
	hasRU := false
	for _, l := range pages {
		where := filepath.Join(androidPages, l.Locale)
		tooLong(where+"/title.txt", l.Title, playTitle, "Google Play")
		tooLong(where+"/short_description.txt", l.Short, playShort, "Google Play")
		tooLong(where+" description", l.Full, playFull, "Google Play")
		tooLong(where+" description as plain text", plainText(l.Full), galleryDesc, "AppGallery")
		tooLong(where+"/title.txt", l.Title, galleryName, "AppGallery")
		tooLong(where+"/short_description.txt", l.Short, galleryBrief, "AppGallery")
		notes, err := releaseNote(root, l.Locale, code)
		if err != nil {
			bad("%v", err)
		}
		tooLong(fmt.Sprintf("%s/changelogs/%d.txt", where, code), notes, min(playNotes, galleryNotes), "Google Play and AppGallery")
		if l.Locale == "ru-RU" {
			hasRU = true
			tooLong(where+"/title.txt", l.Title, rustoreName, "RuStore")
			tooLong(where+"/short_description.txt", l.Short, rustoreShort, "RuStore")
			tooLong(where+" description as plain text", plainText(l.Full), rustoreFull, "RuStore")
			if notes == "" {
				bad("%s/changelogs/%d.txt is missing: RuStore's \"What's new\"", where, code)
			}
		}
		for _, k := range androidKinds {
			files := androidImages(root, l.Locale, k.kind)
			if len(files) == 0 {
				continue
			}
			if k.max > 0 && (len(files) < k.min || len(files) > k.max) {
				bad("%s/images/%s: %d pictures, Google Play takes %d to %d", where, k.kind, len(files), max(k.min, 1), k.max)
			}
			for _, f := range files {
				w, h, err := imageSize(f)
				if err != nil {
					bad("%v", err)
					continue
				}
				if k.w > 0 && (w != k.w || h != k.h) {
					bad("%s: %d×%d, the stores take %d×%d", rel(root, f), w, h, k.w, k.h)
				}
				if min(w, h) < 320 || max(w, h) > 3840 {
					bad("%s: %d×%d, the stores take sides of 320 to 3840", rel(root, f), w, h)
				}
				if st, err := os.Stat(f); err == nil && st.Size() > 5<<20 {
					bad("%s: %d bytes, RuStore takes 5 MB", rel(root, f), st.Size())
				}
				if k.kind == "icon" && hasAlpha(f) {
					bad("%s: has transparency, RuStore and AppGallery take an opaque icon", rel(root, f))
				}
			}
		}
	}
	if !hasRU {
		bad("%s/ru-RU is missing: RuStore's page", androidPages)
	} else if n := len(androidImages(root, "ru-RU", "phoneScreenshots")); n < 3 {
		bad("%s/ru-RU/images/phoneScreenshots: %d pictures, RuStore takes 3 or more", androidPages, n)
	}

	locales, err := iosLocales(root)
	if err != nil {
		return append(problems, err.Error())
	}
	if _, err := text(filepath.Join(root, iosPages, "copyright.txt")); err != nil {
		bad("%v", err)
	}
	for _, loc := range locales {
		l, err := iosPage(root, loc)
		if err != nil {
			bad("%v", err)
			continue
		}
		where := filepath.Join(iosPages, loc)
		tooLong(where+"/name.txt", l.Name, ascName, "the App Store")
		tooLong(where+"/subtitle.txt", l.Subtitle, ascSubtitle, "the App Store")
		tooLong(where+"/description.txt", l.Description, ascDesc, "the App Store")
		tooLong(where+"/promotional_text.txt", l.Promo, ascPromo, "the App Store")
		tooLong(where+"/keywords.txt", l.Keywords, ascKW, "the App Store")
		for _, u := range []string{l.SupportURL, l.MarketingURL, l.PrivacyURL} {
			if u != "" && !strings.HasPrefix(u, "https://") {
				bad("%s: %q is not an https address", where, u)
			}
		}
		android, ok := appStoreNotes[loc]
		if !ok {
			bad("%s: no Android locale gives its \"What's new\" (appStoreNotes in tools/stores)", where)
		} else if notes, _ := releaseNote(root, android, code); notes != "" {
			tooLong(fmt.Sprintf("%s/%s/changelogs/%d.txt", androidPages, android, code), notes, ascNotes, "the App Store")
		}
		for _, s := range l.Sets {
			if len(s.Files) > 10 {
				bad("%s/%s/%s: %d screenshots, the App Store takes 10", iosShots, loc, s.Name, len(s.Files))
			}
			for _, f := range s.Files {
				if hasAlpha(f) {
					bad("%s: has transparency, which the App Store refuses in a screenshot", rel(root, f))
				}
				if _, _, err := imageSize(f); err != nil {
					bad("%v", err)
				}
			}
		}
	}
	return problems
}

func rel(root, path string) string {
	if r, err := filepath.Rel(root, path); err == nil {
		return r
	}
	return path
}
