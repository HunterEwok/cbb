// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"context"
	"errors"
	"net"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/clip"
	"github.com/HunterEwok/cbb/internal/control"
)

// taking is a control socket that takes one copy to its end, answers it,
// and gives the copy's messages.
func taking(t *testing.T) (socket string, got <-chan []*control.Message) {
	t.Helper()
	socket = socketPath(t)
	ln, err := net.Listen("unix", socket)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = ln.Close() })
	ch := make(chan []*control.Message, 1)
	go func() {
		c, err := ln.Accept()
		if err != nil {
			return
		}
		defer func() { _ = c.Close() }()
		var ms []*control.Message
		for r := control.NewReader(c); len(ms) == 0 || !ms[len(ms)-1].Done; {
			m, err := r.Read()
			if err != nil {
				return
			}
			ms = append(ms, m)
		}
		ch <- ms
		_ = control.Write(c, reply(""))
	}()
	return socket, ch
}

// TestSendMedia: an image goes with its plain-text alternative, unless that
// is too long to be one, and of copied files the links stay behind, which
// the log tells.
func TestSendMedia(t *testing.T) {
	for _, c := range []struct{ text, want string }{
		{"a photo", "a photo"},
		{strings.Repeat("x", clip.MaxAltText+1), ""},
	} {
		socket, got := taking(t)
		it := Item{Text: c.text, Image: &Image{Type: clip.TypePNG, Data: []byte("png")}}
		if err := sendMedia(t.Context(), socket, it, 3, t.Logf); err != nil {
			t.Fatal(err)
		}
		if ms := <-got; string(ms[0].Payload) != c.want || string(ms[2].Payload) != "png" {
			t.Errorf("an image with %d bytes of text went as %q with %q", len(c.text), ms[2].Payload, ms[0].Payload)
		}
	}

	dir := filepath.Join(t.TempDir(), "d")
	if err := os.Mkdir(dir, 0o700); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "a"), []byte("A"), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink("a", filepath.Join(dir, "link")); err != nil {
		t.Fatal(err)
	}
	socket, got := taking(t)
	l := make(logs, 4)
	if err := sendMedia(t.Context(), socket, Item{Files: []string{dir}}, 3, l.logf); err != nil {
		t.Fatal(err)
	}
	l.expect(t, "left out 1 links")
	var paths []string
	for _, m := range <-got {
		if m.Part != nil {
			paths = append(paths, m.Part.Path)
		}
	}
	if !slices.Equal(paths, []string{"d", "d/a"}) {
		t.Errorf("sent %q", paths)
	}
}

// TestSendMediaRefuses: files that are not there, a copy larger than the
// group carries, and a service that is gone or refuses each end the copy
// with the reason.
func TestSendMediaRefuses(t *testing.T) {
	big := filepath.Join(t.TempDir(), "big")
	if err := os.WriteFile(big, nil, 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.Truncate(big, clip.MaxMedia+1); err != nil {
		t.Fatal(err)
	}
	gone := filepath.Join(t.TempDir(), "none")
	img := Item{Image: &Image{Type: clip.TypePNG, Data: []byte("png")}}
	for name, it := range map[string]Item{"no such file": {Files: []string{gone}}, "too large": {Files: []string{big}}, "no service": img} {
		if err := sendMedia(t.Context(), gone, it, 3, t.Logf); err == nil {
			t.Errorf("%s: the copy went", name)
		} else if name == "too large" && !strings.Contains(err.Error(), "at most 1 GiB") {
			t.Errorf("%s: %v", name, err)
		}
	}
	ctx, cancel := context.WithCancel(t.Context())
	cancel()
	socket, _ := taking(t)
	if err := sendMedia(ctx, socket, img, 3, t.Logf); !errors.Is(err, context.Canceled) {
		t.Errorf("a cancelled copy: %v", err)
	}
}

// filePart is the first message of a copied file.
func filePart(path string, size int64) *control.Message {
	return &control.Message{Header: control.Header{Op: control.OpPart, Part: &control.Part{Path: path, Size: size}}}
}

// TestFetchFiles: the files of a copy are saved in a folder of their own,
// and a copy that breaks off leaves nothing.
func TestFetchFiles(t *testing.T) {
	root := filepath.Join(t.TempDir(), "received")
	cp := newCopies(root, t.Logf)
	got, err := fetchMedia(t.Context(), scripted(t, reply("a.txt"), filePart("a.txt", 2), data("hi"), done()), cp, "")
	if err != nil || len(got.files) != 1 || got.text != "a.txt" {
		t.Fatalf("fetched %+v, %v", got, err)
	}
	if b, err := os.ReadFile(got.files[0]); err != nil || string(b) != "hi" {
		t.Fatalf("the file holds %q, %v", b, err)
	}
	if _, err := fetchMedia(t.Context(), scripted(t, reply(""), filePart("b.txt", 2), data("h")), cp, ""); err == nil {
		t.Fatal("a copy that broke off came")
	}
	if left, _ := os.ReadDir(root); len(left) != 1 {
		t.Fatalf("%d folders of copies, want the first alone", len(left))
	}
	blocked := &copies{root: filepath.Join(got.files[0], "sub")}
	if _, err := fetchMedia(t.Context(), scripted(t, reply(""), filePart("c.txt", 1), data("c"), done()), blocked, ""); err == nil {
		t.Fatal("a copy came without a folder for it")
	}
	if _, err := cp.fresh(); err != nil {
		t.Fatal(err)
	}
}

// richBoard is a clipboard that takes every form of a copy.
type richBoard struct {
	*fakeBoard
	took string
}

func (b *richBoard) WriteImage(img Image, text string) error {
	b.took = img.Type + " " + text
	return nil
}
func (b *richBoard) WriteHTML(html, text string) error { b.took = html + " " + text; return nil }
func (b *richBoard) WriteFiles(paths []string) error {
	b.took = strings.Join(paths, " ")
	return nil
}

// TestWriteMedia: a copy goes into the clipboard as an image before
// formatted text, and as files.
func TestWriteMedia(t *testing.T) {
	for want, m := range map[string]media{
		"image/png alt": {image: &Image{Type: clip.TypePNG}, html: "<b>x</b>", text: "alt"},
		"<b>x</b> x":    {html: "<b>x</b>", text: "x"},
		"/a /b":         {files: []string{"/a", "/b"}},
	} {
		b := &richBoard{fakeBoard: newBoard()}
		if err := writeMedia(b, m); err != nil || b.took != want {
			t.Errorf("the clipboard took %q, %v, want %q", b.took, err, want)
		}
	}
}
