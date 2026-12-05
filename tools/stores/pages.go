// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bufio"
	"bytes"
	"errors"
	"fmt"
	"html"
	"image"
	_ "image/jpeg" // the stores take JPEG screenshots too
	_ "image/png"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"unicode/utf8"
)

// The store pages in the repository.
const (
	// androidPages is fastlane's layout, which F-Droid reads as it is: per
	// locale title.txt, short_description.txt, full_description.txt,
	// changelogs/<versionCode>.txt and images/.
	androidPages = "apps/android/app/fastlane/metadata/android"
	// storeTexts holds a locale's full_description.txt for the stores other
	// than F-Droid where it differs from F-Droid's (which speaks of F-Droid's
	// own build and key).
	storeTexts = "apps/android/app/fastlane/stores"
	// iosPages holds the App Store's texts per App Store locale (name.txt,
	// subtitle.txt, description.txt, keywords.txt, promotional_text.txt,
	// support_url.txt, marketing_url.txt, privacy_url.txt) and copyright.txt.
	iosPages = "apps/ios/fastlane/metadata"
	// iosShots holds the App Store's screenshots: <locale>/<set>/<n>.png, a
	// set for each kind of device, in the order they show.
	iosShots = "apps/ios/fastlane/screenshots"
	// versionFile is the Android apps' version, whose code names the release notes.
	versionFile = "apps/android/version.properties"
)

// The stores' limits on texts, in characters, from their API references;
// Apple counts the keywords and App Review's notes in bytes ("Platform
// version information" in App Store Connect Help).
const (
	playTitle, playShort, playFull, playNotes = 30, 80, 4000, 500
	rustoreName, rustoreShort, rustoreFull    = 50, 80, 4000
	rustoreNotes, rustoreModerator            = 5000, 180
	galleryName, galleryBrief, galleryDesc    = 64, 80, 8000
	galleryNotes                              = 500
	galleryRemarkMin, galleryRemarkMax        = 10, 300
	ascName, ascSubtitle, ascDesc, ascPromo   = 30, 30, 4000, 170
	ascNotes                                  = 4000
	ascKeywordBytes, ascReviewNoteBytes       = 100, 4000
)

// androidListing is one locale's page of the Android stores.
type androidListing struct {
	Locale, Title, Short string
	// Full is the description the stores other than F-Droid show, with
	// Google Play's HTML; plainText makes it plain for the others.
	Full string
}

// androidLocales lists the locales of the Android pages: the folders with a title.
func androidLocales(root string) ([]string, error) {
	entries, err := os.ReadDir(filepath.Join(root, androidPages))
	if err != nil {
		return nil, err
	}
	var out []string
	for _, e := range entries {
		if e.IsDir() && exists(filepath.Join(root, androidPages, e.Name(), "title.txt")) {
			out = append(out, e.Name())
		}
	}
	if len(out) == 0 {
		return nil, fmt.Errorf("no locale with a title.txt under %s", androidPages)
	}
	return out, nil
}

func androidPage(root, locale string) (androidListing, error) {
	dir := filepath.Join(root, androidPages, locale)
	l := androidListing{Locale: locale}
	var err error
	if l.Title, err = text(filepath.Join(dir, "title.txt")); err != nil {
		return l, err
	}
	if l.Short, err = text(filepath.Join(dir, "short_description.txt")); err != nil {
		return l, err
	}
	full := filepath.Join(root, storeTexts, locale, "full_description.txt")
	if !exists(full) {
		full = filepath.Join(dir, "full_description.txt")
	}
	l.Full, err = text(full)
	return l, err
}

// androidPagesAll reads every locale's page.
func androidPagesAll(root string) ([]androidListing, error) {
	locales, err := androidLocales(root)
	if err != nil {
		return nil, err
	}
	out := make([]androidListing, 0, len(locales))
	for _, loc := range locales {
		l, err := androidPage(root, loc)
		if err != nil {
			return nil, err
		}
		out = append(out, l)
	}
	return out, nil
}

// releaseNote returns the locale's notes for the version code, "" when it has none.
func releaseNote(root, locale string, code int64) (string, error) {
	p := filepath.Join(root, androidPages, locale, "changelogs", fmt.Sprintf("%d.txt", code))
	if !exists(p) {
		return "", nil
	}
	return text(p)
}

// iosReleaseNote returns the App Store locale's own notes for the version
// code, "" when it has none. They are written for the iPhone, iPad, Mac and
// Apple Watch apps and never borrowed from the Android notes, which name
// Android and Wear OS.
func iosReleaseNote(root, locale string, code int64) (string, error) {
	p := filepath.Join(root, iosPages, locale, "changelogs", fmt.Sprintf("%d.txt", code))
	if !exists(p) {
		return "", nil
	}
	return text(p)
}

// androidImages returns a locale's pictures of one kind: the numbered files
// of images/<kind>/ in their order, or images/<kind>.png alone.
func androidImages(root, locale, kind string) []string {
	return numbered(filepath.Join(root, androidPages, locale, "images", kind), filepath.Join(root, androidPages, locale, "images", kind+".png"))
}

// numbered returns dir's pictures sorted by their number, or single when
// dir has none and single exists.
func numbered(dir, single string) []string {
	entries, err := os.ReadDir(dir)
	if err != nil {
		if single != "" && exists(single) {
			return []string{single}
		}
		return nil
	}
	type pic struct {
		n    int
		path string
	}
	var pics []pic
	for _, e := range entries {
		ext := strings.ToLower(filepath.Ext(e.Name()))
		if e.IsDir() || (ext != ".png" && ext != ".jpg" && ext != ".jpeg") {
			continue
		}
		n, err := strconv.Atoi(strings.TrimSuffix(e.Name(), filepath.Ext(e.Name())))
		if err != nil {
			n = 1 << 30
		}
		pics = append(pics, pic{n, filepath.Join(dir, e.Name())})
	}
	sort.Slice(pics, func(i, j int) bool {
		if pics[i].n != pics[j].n {
			return pics[i].n < pics[j].n
		}
		return pics[i].path < pics[j].path
	})
	out := make([]string, len(pics))
	for i, p := range pics {
		out[i] = p.path
	}
	return out
}

// version returns the Android apps' version name and code.
func version(root string) (string, int64, error) {
	data, err := os.ReadFile(filepath.Join(root, versionFile))
	if err != nil {
		return "", 0, err
	}
	var name string
	var code int64
	sc := bufio.NewScanner(bytes.NewReader(data))
	for sc.Scan() {
		k, v, ok := strings.Cut(sc.Text(), "=")
		switch {
		case !ok:
		case k == "versionName":
			name = v
		case k == "versionCode":
			code, _ = strconv.ParseInt(v, 10, 64)
		}
	}
	if name == "" || code == 0 {
		return "", 0, fmt.Errorf("%s names no versionName and versionCode", versionFile)
	}
	return name, code, nil
}

// iosListing is one App Store locale's page.
type iosListing struct {
	Locale                                       string
	Name, Subtitle, Description, Keywords, Promo string
	SupportURL, MarketingURL, PrivacyURL         string
	Sets                                         []iosSet
}

// iosSet is the screenshots of one kind of device, in order.
type iosSet struct {
	Name  string // the folder's name; a placement group's id when it is one
	Files []string
}

func iosLocales(root string) ([]string, error) {
	entries, err := os.ReadDir(filepath.Join(root, iosPages))
	if err != nil {
		return nil, err
	}
	var out []string
	for _, e := range entries {
		if e.IsDir() {
			out = append(out, e.Name())
		}
	}
	if len(out) == 0 {
		return nil, fmt.Errorf("no locale under %s", iosPages)
	}
	return out, nil
}

func iosPage(root, locale string) (iosListing, error) {
	dir := filepath.Join(root, iosPages, locale)
	l := iosListing{Locale: locale}
	for _, f := range []struct {
		name     string
		to       *string
		optional bool
	}{
		{"name.txt", &l.Name, false},
		{"subtitle.txt", &l.Subtitle, true},
		{"description.txt", &l.Description, false},
		{"keywords.txt", &l.Keywords, false},
		{"promotional_text.txt", &l.Promo, true},
		{"support_url.txt", &l.SupportURL, false},
		{"marketing_url.txt", &l.MarketingURL, true},
		{"privacy_url.txt", &l.PrivacyURL, false},
	} {
		p := filepath.Join(dir, f.name)
		if f.optional && !exists(p) {
			continue
		}
		v, err := text(p)
		if err != nil {
			return l, err
		}
		*f.to = v
	}
	shots := filepath.Join(root, iosShots, locale)
	entries, err := os.ReadDir(shots)
	if err != nil && !errors.Is(err, os.ErrNotExist) {
		return l, err
	}
	for _, e := range entries {
		if e.IsDir() {
			if files := numbered(filepath.Join(shots, e.Name()), ""); len(files) > 0 {
				l.Sets = append(l.Sets, iosSet{e.Name(), files})
			}
		}
	}
	return l, nil
}

// text reads a page's text file, without the spaces at its ends.
func text(path string) (string, error) {
	b, err := os.ReadFile(path)
	if err != nil {
		return "", err
	}
	if !utf8.Valid(b) {
		return "", fmt.Errorf("%s is not UTF-8", path)
	}
	return strings.TrimSpace(string(b)), nil
}

func exists(path string) bool {
	_, err := os.Stat(path)
	return err == nil
}

var (
	listItem  = regexp.MustCompile(`(?i)\s*<li>\s*`)
	breakTag  = regexp.MustCompile(`(?i)<br\s*/?>|</p>|<p>`)
	anyTag    = regexp.MustCompile(`<[^>]*>`)
	manyBlank = regexp.MustCompile(`\n{3,}`)
)

// plainText turns the description's HTML, which Google Play and F-Droid
// show, into the plain text RuStore and AppGallery take: a list item becomes
// a "• " line and the other tags go.
func plainText(s string) string {
	// A line of tags alone (<ul>, </ul>) goes whole, leaving no blank line.
	var kept []string
	for _, l := range strings.Split(s, "\n") {
		if strings.TrimSpace(l) == "" || strings.TrimSpace(anyTag.ReplaceAllString(l, "")) != "" {
			kept = append(kept, l)
		}
	}
	s = strings.Join(kept, "\n")
	s = listItem.ReplaceAllString(s, "\n• ")
	s = breakTag.ReplaceAllString(s, "\n")
	s = anyTag.ReplaceAllString(s, "")
	s = html.UnescapeString(s)
	lines := strings.Split(s, "\n")
	for i, l := range lines {
		lines[i] = strings.TrimSpace(l)
	}
	s = strings.Join(lines, "\n")
	return strings.TrimSpace(manyBlank.ReplaceAllString(s, "\n\n"))
}

func chars(s string) int { return utf8.RuneCountInString(s) }

// imageSize returns a picture's width and height, from its header.
func imageSize(path string) (int, int, error) {
	f, err := os.Open(path)
	if err != nil {
		return 0, 0, err
	}
	defer func() { _ = f.Close() }()
	c, _, err := image.DecodeConfig(f)
	if err != nil {
		return 0, 0, fmt.Errorf("%s: %w", path, err)
	}
	return c.Width, c.Height, nil
}

// hasAlpha tells whether a PNG's colour type carries transparency, which
// the App Store refuses in screenshots and RuStore in an icon.
func hasAlpha(path string) bool {
	b, err := os.ReadFile(path)
	if err != nil || len(b) < 26 || string(b[1:4]) != "PNG" {
		return false
	}
	// IHDR comes first: width, height, bit depth, then the colour type.
	ct := b[25]
	return ct == 4 || ct == 6 || bytes.Contains(b[:min(len(b), 1<<16)], []byte("tRNS"))
}
