// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"path/filepath"
	"strings"
	"testing"
)

func TestPlainText(t *testing.T) {
	in := "One clipboard.\n\n<b>How it works</b>\n<ul>\n<li>A &amp; B.</li>\n<li>The <tt>cbb pair</tt> code.</li>\n</ul>\n\n<b>Next</b>\nEnd."
	want := "One clipboard.\n\nHow it works\n• A & B.\n• The cbb pair code.\n\nNext\nEnd."
	if got := plainText(in); got != want {
		t.Fatalf("got\n%q\nwant\n%q", got, want)
	}
}

// The repository's own pages fit every store, as CI checks with `stores check`.
func TestRepositoryStorePages(t *testing.T) {
	if p := checkPages(filepath.Join("..", "..")); len(p) > 0 {
		t.Fatalf("the store pages:\n%s", strings.Join(p, "\n"))
	}
	if _, err := readSkips(filepath.Join("..", "..")); err != nil {
		t.Fatal(err)
	}
}

func TestCheckFindsProblems(t *testing.T) {
	root := repoPages(t)
	write(t, filepath.Join(root, androidPages, "ru-RU", "title.txt"), strings.Repeat("\u042f", 31)+"\n")
	write(t, filepath.Join(root, iosPages, "ru", "support_url.txt"), "http://cbb.tools/\n")
	pngFile(t, filepath.Join(root, androidPages, "en-US", "images", "icon.png"), 500, 500)
	got := strings.Join(checkPages(root), "\n")
	for _, want := range []string{
		"ru-RU/title.txt: 31 characters, Google Play takes 30",
		`"http://cbb.tools/" is not an https address`,
		"icon.png: 500×500, the stores take 512×512",
	} {
		if !strings.Contains(got, want) {
			t.Errorf("no %q in\n%s", want, got)
		}
	}
	if p := checkPages(repoPages(t)); len(p) > 0 {
		t.Errorf("good pages: %v", p)
	}
}
