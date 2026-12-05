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
		lang, err := byPlay(l.Locale)
		if err != nil {
			bad("%s: %v", where, err)
			continue
		}
		tooLong(where+"/title.txt", l.Title, playTitle, "Google Play")
		tooLong(where+"/short_description.txt", l.Short, playShort, "Google Play")
		tooLong(where+" description", l.Full, playFull, "Google Play")
		for _, s := range []struct{ file, text string }{{"title.txt", l.Title}, {"short_description.txt", l.Short}, {"description", l.Full}} {
			problems = append(problems, precheck("play", where+"/"+s.file, s.text)...)
			if lang.appgallery != "" {
				problems = append(problems, precheck("appgallery", where+"/"+s.file, s.text)...)
			}
			if lang.rustore {
				problems = append(problems, precheck("rustore", where+"/"+s.file, s.text)...)
			}
		}
		if lang.appgallery != "" {
			tooLong(where+" description as plain text", plainText(l.Full), galleryDesc, "AppGallery")
			tooLong(where+"/title.txt", l.Title, galleryName, "AppGallery")
			tooLong(where+"/short_description.txt", l.Short, galleryBrief, "AppGallery")
		}
		notes, err := releaseNote(root, l.Locale, code)
		if err != nil {
			bad("%v", err)
		}
		// One "What's new" goes to every store that takes the language: it
		// fits the tightest of them.
		limit, takers := playNotes, []string{"Google Play"}
		if lang.appgallery != "" {
			limit, takers = min(limit, galleryNotes), append(takers, "AppGallery")
		}
		if lang.rustore {
			limit, takers = min(limit, rustoreNotes), append(takers, "RuStore")
		}
		if notes == "" {
			bad("%s/changelogs/%d.txt is missing: the release's \"What's new\" in %s, which %s show", where, code, lang.name, strings.Join(takers, ", "))
		}
		tooLong(fmt.Sprintf("%s/changelogs/%d.txt", where, code), notes, limit, strings.Join(takers, ", ")+" (the tightest)")
		if lang.rustore {
			hasRU = true
			tooLong(where+"/title.txt", l.Title, rustoreName, "RuStore")
			tooLong(where+"/short_description.txt", l.Short, rustoreShort, "RuStore")
			tooLong(where+" description as plain text", plainText(l.Full), rustoreFull, "RuStore")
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
	// What concerns the App Store alone fails the check once it is on.
	asc := storeProblems{store: "appstore", title: "the App Store", out: &problems}
	for _, loc := range locales {
		l, err := iosPage(root, loc)
		if err != nil {
			bad("%v", err)
			continue
		}
		where := filepath.Join(iosPages, loc)
		asc.tooLong(where+"/name.txt", l.Name, ascName)
		asc.tooLong(where+"/subtitle.txt", l.Subtitle, ascSubtitle)
		asc.tooLong(where+"/description.txt", l.Description, ascDesc)
		asc.tooLong(where+"/promotional_text.txt", l.Promo, ascPromo)
		if n := len(l.Keywords); n > ascKeywordBytes {
			asc.bad("%s/keywords.txt: %d bytes, the App Store takes %d bytes", where, n, ascKeywordBytes)
		}
		for _, k := range strings.Split(l.Keywords, ",") {
			if k = strings.TrimSpace(k); k != "" && chars(k) <= 2 {
				asc.bad("%s/keywords.txt: %q, the App Store takes keywords of more than two characters", where, k)
			}
		}
		for _, u := range []string{l.SupportURL, l.MarketingURL, l.PrivacyURL} {
			if u != "" && !strings.HasPrefix(u, "https://") {
				asc.bad("%s: %q is not an https address", where, u)
			}
		}
		lang, err := byAppStore(loc)
		if err != nil {
			bad("%s: %v", where, err)
			continue
		}
		for _, t := range []struct{ file, text string }{
			{"name.txt", l.Name}, {"subtitle.txt", l.Subtitle}, {"description.txt", l.Description},
			{"keywords.txt", l.Keywords}, {"promotional_text.txt", l.Promo},
		} {
			problems = append(problems, precheck("appstore", where+"/"+t.file, t.text)...)
		}
		notesFile := fmt.Sprintf("%s/changelogs/%d.txt", where, code)
		notes, err := iosReleaseNote(root, loc, code)
		switch {
		case err != nil:
			bad("%v", err)
		case notes == "":
			asc.bad("%s is missing: the release's \"What's new\" and TestFlight's \"What to Test\" in %s, written for the Apple apps", notesFile, lang.name)
		default:
			asc.tooLong(notesFile, notes, ascNotes)
			problems = append(problems, precheck("appstore", notesFile, notes)...)
		}
		for _, s := range l.Sets {
			if len(s.Files) > 10 {
				asc.bad("%s/%s/%s: %d screenshots, the App Store takes 10", iosShots, loc, s.Name, len(s.Files))
			}
			for _, f := range s.Files {
				if hasAlpha(f) {
					asc.bad("%s: has transparency, which the App Store refuses in a screenshot", rel(root, f))
				}
				if _, _, err := imageSize(f); err != nil {
					bad("%v", err)
				}
			}
		}
	}
	problems = append(problems, checkNotes(root)...)
	problems = append(problems, checkHand(root, code)...)
	return append(problems, checkHarmony(root, code)...)
}

// storeProblems collects what concerns one store only: checkAll makes it a
// problem while the store is on, and a note while it is off.
type storeProblems struct {
	store, title string
	out          *[]string
}

func (s storeProblems) bad(format string, a ...any) {
	*s.out = append(*s.out, prechecked+s.store+" "+fmt.Sprintf(format, a...))
}

func (s storeProblems) tooLong(what, text string, limit int) {
	if n := chars(text); n > limit {
		s.bad("%s: %d characters, %s takes %d", what, n, s.title, limit)
	}
}

// checkNotes checks the notes for each store's reviewers, and RuStore's TV
// texts, which the pages may have.
func checkNotes(root string) []string {
	var problems []string
	for _, n := range []struct {
		file, store string
		min, max    int
		bytes       bool
	}{
		{reviewNotesFile, "App Review", 0, ascReviewNoteBytes, true},
		{filepath.Join(storeTexts, "en-US", "reviewer_notes.txt"), "AppGallery's remark", galleryRemarkMin, galleryRemarkMax, false},
		{filepath.Join(storeTexts, "ru-RU", "moderator_notes.txt"), "RuStore's moderInfo", 0, rustoreModerator, false},
		{filepath.Join(storeTexts, "ru-RU", "tv_short_description.txt"), "RuStore's shortDescriptionTv", 1, rustoreShort, false},
		{filepath.Join(storeTexts, "ru-RU", "tv_full_description.txt"), "RuStore's fullDescriptionTv", 1, rustoreFull, false},
	} {
		p := filepath.Join(root, n.file)
		if !exists(p) {
			continue
		}
		t, err := text(p)
		if err != nil {
			problems = append(problems, err.Error())
			continue
		}
		size, unit := chars(plainText(t)), "characters"
		if n.bytes {
			size, unit = len(t), "bytes"
		}
		if size < n.min || size > n.max {
			problems = append(problems, fmt.Sprintf("%s: %d %s, %s takes %d to %d", n.file, size, unit, n.store, max(n.min, 1), n.max))
		}
	}
	return problems
}

// checkHarmony checks the HarmonyOS page against AppGallery's limits.
func checkHarmony(root string, code int64) []string {
	codes, err := harmonyCodes(root)
	if err != nil {
		return []string{err.Error()}
	}
	var problems []string
	harmony := storeProblems{store: "harmony", title: "AppGallery", out: &problems}
	if len(codes) == 0 {
		harmony.bad("%s: no HarmonyOS page; AppGallery's HarmonyOS app has a page of its own", harmonyPages)
	}
	for _, c := range codes {
		where := filepath.Join(harmonyPages, c)
		l, err := harmonyPage(root, c)
		if err != nil {
			harmony.bad("%v", err)
			continue
		}
		for _, t := range []struct {
			file, text string
			limit      int
		}{{"title.txt", l.Title, galleryName}, {"short_description.txt", l.Short, galleryBrief}, {"full_description.txt", plainText(l.Full), galleryDesc}} {
			harmony.tooLong(where+"/"+t.file, t.text, t.limit)
			problems = append(problems, precheck("harmony", where+"/"+t.file, t.text)...)
		}
		for _, kind := range []string{"icon", "phoneScreenshots", "watchScreenshots"} {
			for _, f := range harmonyImages(root, c, kind) {
				if _, _, err := imageSize(f); err != nil {
					problems = append(problems, err.Error())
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
