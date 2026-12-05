// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

// The stores without a publishing API get a set to upload by hand, made by
// the release (published.yml) and kept as a workflow artifact: everything a
// store's form asks for, checked against its limits, with the steps in the
// store's own words.
//
//   - RuStore's Aurora OS card: the two RPMs, 32-bit and 64-bit, signed with
//     the developer key; the ru-RU name (50 characters), short description
//     (80), full description (4000), "What's new", the icon (512 × 512) and
//     phone screenshots (9:16), all under 3 MB (RuStore's "Publishing Aurora
//     OS apps").
//   - Jolla Harbour, OpenRepos and Chum: the Sailfish OS RPMs, armv7hl and
//     aarch64, which the release's Harbour validator passed, with the en-US
//     texts and screenshots.
//
// The pages are apps/silica/store/<store>/<locale>/: title.txt,
// short_description.txt, full_description.txt, changelogs/<versionCode>.txt
// and images/ (icon.png, phoneScreenshots/<n>.png).

import (
	"bytes"
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"
)

// handPages holds the pages of the stores without an API.
const handPages = "apps/silica/store"

// The limits of RuStore's Aurora OS card ("Publishing Aurora OS apps").
const (
	auroraName, auroraShort, auroraFull = 50, 80, 4000
	auroraPicture                       = 3 << 20
)

// handStore is one store without an API: its RPMs by the release's names,
// and the steps of its form.
type handStore struct {
	title string
	rpms  []string // the release's file names, with X.Y.Z for the version
	steps []string
}

var handSets = map[string]handStore{
	"aurora": {
		title: "RuStore's Aurora OS card",
		rpms:  []string{"cbb-rustore-aurora-X.Y.Z-32bit.rpm", "cbb-rustore-aurora-X.Y.Z-64bit.rpm"},
		steps: []string{
			"RuStore Console > Applications > Aurora > CBB: Connect Beyond Borders > Upload the version.",
			"Upload both RPMs of rpm/: the 32-bit one and the 64-bit one.",
			"What's new: whats_new.txt. App information: title.txt (name), short_description.txt, full_description.txt.",
			"Media: icon.png as the icon, screenshots/ in their order (phones only).",
			"Publication: manual, then Submit for Moderation; once it passes, publish it when the other stores release.",
		},
	},
	"sailfish": {
		title: "Jolla Harbour, OpenRepos and Chum",
		rpms:  []string{"cbb-sailfish-X.Y.Z-armv7hl.rpm", "cbb-sailfish-X.Y.Z-aarch64.rpm"},
		steps: []string{
			"Jolla Harbour (harbour.jolla.com) > the app > Upload new version: both RPMs of rpm/; Jolla checks the version and signs what it publishes.",
			"Release notes: whats_new.txt. Description: full_description.txt; summary: short_description.txt.",
			"OpenRepos (openrepos.net) > the app > Edit: upload both RPMs as the new version, with whats_new.txt and screenshots/.",
			"Chum: the same RPMs, as Chum's own guide takes them.",
		},
	},
}

// handPage is a hand store's page in one language.
type handPage struct {
	title, short, full, notes string
	icon                      string
	shots                     []string
}

func handImages(root, store, lang, kind string) []string {
	dir := filepath.Join(root, handPages, store, lang, "images")
	if kind == "icon" {
		return numbered(filepath.Join(dir, "icon"), filepath.Join(dir, "icon.png"))
	}
	return numbered(filepath.Join(dir, kind), "")
}

// readHandPage reads a hand store's page in its default language.
func readHandPage(root, store string, code int64) (handPage, error) {
	lang := defaultLanguage[store]
	dir := filepath.Join(root, handPages, store, lang)
	var p handPage
	for _, f := range []struct {
		name string
		to   *string
	}{
		{"title.txt", &p.title}, {"short_description.txt", &p.short}, {"full_description.txt", &p.full},
		{filepath.Join("changelogs", fmt.Sprintf("%d.txt", code)), &p.notes},
	} {
		path := filepath.Join(dir, f.name)
		if !exists(path) {
			return p, fmt.Errorf("%s is missing: %s takes it", filepath.Join(handPages, store, lang, f.name), handSets[store].title)
		}
		t, err := text(path)
		if err != nil {
			return p, err
		}
		*f.to = t
	}
	if icon := handImages(root, store, lang, "icon"); len(icon) == 1 {
		p.icon = icon[0]
	}
	p.shots = handImages(root, store, lang, "phoneScreenshots")
	return p, nil
}

// checkHand checks the hand stores' pages: a store's own findings are
// marked for it, so they fail the check only while the store is on.
func checkHand(root string, code int64) []string {
	var problems []string
	for _, store := range handStores {
		if !exists(filepath.Join(root, handPages, store)) {
			problems = append(problems, fmt.Sprintf("%s%s %s: no page; %s needs one", prechecked, store, filepath.Join(handPages, store), handSets[store].title))
			continue
		}
		p, err := readHandPage(root, store, code)
		if err != nil {
			problems = append(problems, fmt.Sprintf("%s%s %v", prechecked, store, err))
			continue
		}
		where := filepath.Join(handPages, store, defaultLanguage[store])
		over := func(file, s string, limit int) {
			if n := chars(s); n > limit {
				problems = append(problems, fmt.Sprintf("%s%s %s/%s: %d characters, %s takes %d", prechecked, store, where, file, n, handSets[store].title, limit))
			}
		}
		if store == "aurora" {
			over("title.txt", p.title, auroraName)
			over("short_description.txt", p.short, auroraShort)
			over("full_description.txt", p.full, auroraFull)
		}
		for _, t := range []struct{ file, s string }{{"title.txt", p.title}, {"short_description.txt", p.short}, {"full_description.txt", p.full}, {"whats_new", p.notes}} {
			problems = append(problems, precheck(store, where+"/"+t.file, t.s)...)
		}
		pictures := p.shots
		if p.icon != "" {
			pictures = append([]string{p.icon}, pictures...)
		}
		for _, f := range pictures {
			w, h, err := imageSize(f)
			if err != nil {
				problems = append(problems, err.Error())
				continue
			}
			info, _ := os.Stat(f)
			switch {
			case store == "aurora" && f == p.icon && (w != 512 || h != 512):
				problems = append(problems, fmt.Sprintf("%s%s %s: %d × %d, the icon is 512 × 512", prechecked, store, rel(root, f), w, h))
			case store == "aurora" && f != p.icon && w*16 != h*9:
				problems = append(problems, fmt.Sprintf("%s%s %s: %d × %d, RuStore asks for 9:16", prechecked, store, rel(root, f), w, h))
			case store == "aurora" && info.Size() > auroraPicture:
				problems = append(problems, fmt.Sprintf("%s%s %s: over 3 MB", prechecked, store, rel(root, f)))
			}
		}
	}
	return problems
}

// rpmMagic opens every RPM file (the lead's magic number).
var rpmMagic = []byte{0xed, 0xab, 0xee, 0xdb}

func handCommand(store string) func([]string) error {
	return func(args []string) error {
		fs := flags(store)
		root := fs.String("root", ".", "the repository, with the store pages")
		out := fs.String("out", "", "the folder to make the set in (it must not exist)")
		if err := parse(fs, args); err != nil {
			return err
		}
		set := handSets[store]
		if *out == "" || fs.NArg() != len(set.rpms) {
			return usageError(fmt.Sprintf("%s takes -out DIR and the release's RPMs: %s", store, strings.Join(set.rpms, " ")))
		}
		cfg, err := storeSetting(*root, store)
		if err != nil {
			return err
		}
		if leftOut(cfg, store, "") {
			return nil
		}
		name, code, err := version(*root)
		if err != nil {
			return err
		}
		for i, want := range set.rpms {
			want = strings.ReplaceAll(want, "X.Y.Z", name)
			if filepath.Base(fs.Arg(i)) != want {
				return fmt.Errorf("RPM %d is %s, not the release's %s", i+1, filepath.Base(fs.Arg(i)), want)
			}
			head := make([]byte, 4)
			f, err := os.Open(fs.Arg(i))
			if err != nil {
				return err
			}
			_, err = io.ReadFull(f, head)
			_ = f.Close()
			if err != nil || !bytes.Equal(head, rpmMagic) {
				return fmt.Errorf("%s is not an RPM", fs.Arg(i))
			}
		}
		for _, p := range checkHand(*root, code) {
			if s, rest, ok := strings.Cut(strings.TrimPrefix(p, prechecked), " "); ok && s == store {
				return errors.New(rest)
			} else if !strings.HasPrefix(p, prechecked) {
				return errors.New(p)
			}
		}
		p, err := readHandPage(*root, store, code)
		if err != nil {
			return err
		}
		if _, err := os.Stat(*out); err == nil {
			return fmt.Errorf("%s exists: the set goes into a new folder", *out)
		}
		files := map[string]string{
			"title.txt": p.title, "short_description.txt": p.short, "full_description.txt": p.full, "whats_new.txt": p.notes,
		}
		steps := fmt.Sprintf("%s, version %s (version code %d), by hand:\n", set.title, name, code)
		for i, s := range set.steps {
			steps += fmt.Sprintf("%d. %s\n", i+1, s)
		}
		files["STEPS.txt"] = steps
		for f, t := range files {
			if err := writeFile(filepath.Join(*out, f), []byte(t+"\n")); err != nil {
				return err
			}
		}
		for i := range set.rpms {
			if err := copyFile(fs.Arg(i), filepath.Join(*out, "rpm", filepath.Base(fs.Arg(i)))); err != nil {
				return err
			}
		}
		if p.icon != "" {
			if err := copyFile(p.icon, filepath.Join(*out, "icon.png")); err != nil {
				return err
			}
		}
		for i, s := range p.shots {
			if err := copyFile(s, filepath.Join(*out, "screenshots", fmt.Sprintf("%d%s", i+1, filepath.Ext(s)))); err != nil {
				return err
			}
		}
		fmt.Printf("%s: the set for %s is in %s\n%s", store, set.title, *out, steps)
		return nil
	}
}

func writeFile(path string, data []byte) error {
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		return err
	}
	return os.WriteFile(path, data, 0o644)
}

func copyFile(from, to string) error {
	data, err := os.ReadFile(from)
	if err != nil {
		return err
	}
	return writeFile(to, data)
}
