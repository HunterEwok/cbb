// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"crypto/rand"
	"crypto/rsa"
	"image"
	"image/color"
	"image/png"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"
)

// testKey is one RSA key the stand-ins' tests share: making a key for each
// of hundreds of runs would take a minute.
var testKey = sync.OnceValue(func() *rsa.PrivateKey {
	k, err := rsa.GenerateKey(rand.Reader, 2048)
	if err != nil {
		panic(err)
	}
	return k
})

// pngFile writes an opaque PNG of the size; each size gives other bytes.
func pngFile(t *testing.T, path string, w, h int) string {
	t.Helper()
	img := image.NewRGBA(image.Rect(0, 0, w, h))
	for i := range img.Pix {
		img.Pix[i] = 0xff
	}
	var seed uint8
	for _, c := range []byte(path) {
		seed += c
	}
	img.Set(0, 0, color.RGBA{seed, 0x80, 0x40, 0xff})
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	f, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = f.Close() }()
	// Opaque, so written as RGB without transparency.
	if err := png.Encode(f, opaque{img}); err != nil {
		t.Fatal(err)
	}
	return path
}

// opaque tells the encoder the image has no transparency.
type opaque struct{ *image.RGBA }

func (opaque) Opaque() bool { return true }

func sha(t *testing.T, path string) string {
	t.Helper()
	s, err := fileSHA256(path)
	if err != nil {
		t.Fatal(err)
	}
	return s
}

// noWaiting makes the waits between two looks at a store return at once:
// the fakes move on by the number of looks, not by time.
func noWaiting(t *testing.T) *[]time.Duration {
	t.Helper()
	var waited []time.Duration
	old := sleep
	sleep = func(d time.Duration) { waited = append(waited, d) }
	t.Cleanup(func() { sleep = old })
	return &waited
}

// repoPages gives each test its own copy of a small repository with store
// pages for every store, written once: encoding its pictures for each of
// hundreds of runs would take a minute.
func repoPages(t *testing.T) string {
	t.Helper()
	pagesOnce.Do(func() {
		dir, err := os.MkdirTemp("", "stores-pages-")
		if err != nil {
			panic(err)
		}
		pagesTemplate = dir
		writePages(t, dir)
	})
	root := t.TempDir()
	err := filepath.WalkDir(pagesTemplate, func(p string, d os.DirEntry, err error) error {
		if err != nil {
			return err
		}
		rel, _ := filepath.Rel(pagesTemplate, p)
		if d.IsDir() {
			return os.MkdirAll(filepath.Join(root, rel), 0o755)
		}
		b, err := os.ReadFile(p)
		if err != nil {
			return err
		}
		return os.WriteFile(filepath.Join(root, rel), b, 0o644)
	})
	if err != nil {
		t.Fatal(err)
	}
	return root
}

var (
	pagesOnce     sync.Once
	pagesTemplate string
)

// TestMain removes the pages' template when the tests end.
func TestMain(m *testing.M) {
	code := m.Run()
	if pagesTemplate != "" {
		_ = os.RemoveAll(pagesTemplate)
	}
	os.Exit(code)
}

// writePages writes the repository repoPages copies.
func writePages(t *testing.T, root string) {
	t.Helper()
	write(t, filepath.Join(root, versionFile), "versionName=0.6.4\nversionCode=604\n")
	for _, loc := range []string{"en-US", "ru-RU"} {
		dir := filepath.Join(root, androidPages, loc)
		write(t, filepath.Join(dir, "title.txt"), "CBB: Connect Beyond Borders\n")
		write(t, filepath.Join(dir, "short_description.txt"), "One clipboard "+loc+"\n")
		write(t, filepath.Join(dir, "full_description.txt"), "<b>How</b>\n<ul>\n<li>One &amp; two.</li>\n</ul>\n\nF-Droid's own words.\n")
		write(t, filepath.Join(root, storeTexts, loc, "full_description.txt"), "<b>How</b>\n<ul>\n<li>One &amp; two.</li>\n</ul>\n")
		write(t, filepath.Join(dir, "changelogs", "604.txt"), "0.6.4 in "+loc+".\n")
		for i, n := range []string{"1", "2", "3"} {
			pngFile(t, filepath.Join(dir, "images", "phoneScreenshots", n+".png"), 360+i, 640)
		}
		pngFile(t, filepath.Join(dir, "images", "tenInchScreenshots", "1.png"), 1280, 720)
	}
	pngFile(t, filepath.Join(root, androidPages, "en-US", "images", "icon.png"), 512, 512)
	write(t, filepath.Join(root, iosPages, "copyright.txt"), "2026 HunterEwok\n")
	for _, loc := range []string{"en-US", "ru"} {
		dir := filepath.Join(root, iosPages, loc)
		write(t, filepath.Join(dir, "name.txt"), "CBB: Connect Beyond Borders\n")
		write(t, filepath.Join(dir, "subtitle.txt"), "One clipboard\n")
		write(t, filepath.Join(dir, "description.txt"), "Copy here, paste there.\n")
		write(t, filepath.Join(dir, "keywords.txt"), "copy,paste\n")
		write(t, filepath.Join(dir, "support_url.txt"), "https://cbb.tools/en/docs/guide/troubleshooting.html\n")
		write(t, filepath.Join(dir, "privacy_url.txt"), "https://cbb.tools/en/privacy.html\n")
		write(t, filepath.Join(dir, "changelogs", "604.txt"), "0.6.4 for Apple in "+loc+".\n")
		pngFile(t, filepath.Join(root, iosShots, loc, "iphone", "1.png"), 603, 1311)
		pngFile(t, filepath.Join(root, iosShots, loc, "iphone", "2.png"), 603, 1311)
	}
	write(t, filepath.Join(root, harmonyPages, "en-US", "title.txt"), "CBB: Connect Beyond Borders\n")
	write(t, filepath.Join(root, harmonyPages, "en-US", "short_description.txt"), "One clipboard for phone and watch\n")
	write(t, filepath.Join(root, harmonyPages, "en-US", "full_description.txt"), "Copy on the phone, see it on the watch.\n")
	pngFile(t, filepath.Join(root, harmonyPages, "en-US", "images", "icon.png"), 216, 216)
	pngFile(t, filepath.Join(root, harmonyPages, "en-US", "images", "phoneScreenshots", "1.png"), 450, 800)
	pngFile(t, filepath.Join(root, harmonyPages, "en-US", "images", "watchScreenshots", "1.png"), 466, 466)
	for _, h := range []struct{ store, loc string }{{"aurora", "ru-RU"}, {"sailfish", "en-US"}} {
		dir := filepath.Join(root, handPages, h.store, h.loc)
		write(t, filepath.Join(dir, "title.txt"), "CBB: Connect Beyond Borders\n")
		write(t, filepath.Join(dir, "short_description.txt"), "One clipboard on "+h.store+"\n")
		write(t, filepath.Join(dir, "full_description.txt"), "Copy on the phone, paste on a computer.\n")
		write(t, filepath.Join(dir, "changelogs", "604.txt"), "0.6.4 on "+h.store+".\n")
		pngFile(t, filepath.Join(dir, "images", "icon.png"), 512, 512)
		pngFile(t, filepath.Join(dir, "images", "phoneScreenshots", "1.png"), 720, 1280)
		pngFile(t, filepath.Join(dir, "images", "phoneScreenshots", "2.png"), 720, 1280)
	}
	write(t, filepath.Join(root, configFile), testConfig)
}

// configWith writes testConfig with one store's table changed: in the
// store's lines, old replaced by new.
func configWith(t *testing.T, root, store, old, new string) {
	t.Helper()
	head := "[" + store + "]\n"
	i := strings.Index(testConfig, head)
	if i < 0 {
		t.Fatalf("no [%s] in testConfig", store)
	}
	rest := testConfig[i+len(head):]
	end := strings.Index(rest, "\n[")
	if end < 0 {
		end = len(rest)
	}
	table := rest[:end]
	if !strings.Contains(table, old) {
		t.Fatalf("no %q in [%s]", old, store)
	}
	write(t, filepath.Join(root, configFile), testConfig[:i+len(head)]+strings.Replace(table, old, new, 1)+rest[end:])
}

// testConfig reaches every store and writes there.
const testConfig = `
[play]
enabled = true
write = true
track = "internal"
release = "manual"
[rustore]
enabled = true
write = true
release = "at-once"
[appgallery]
enabled = true
write = true
release = "at-once"
[harmony]
enabled = true
write = true
release = "at-once"
[appstore]
enabled = true
write = true
release = "at-once"
[aurora]
enabled = true
[sailfish]
enabled = true
`
