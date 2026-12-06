// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"bytes"
	"errors"
	"net"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/clip"
	"github.com/HunterEwok/cbb/internal/control"
)

// scripted is a control socket that answers one paste-media request with
// the given messages, then closes.
func scripted(t *testing.T, answers ...*control.Message) string {
	t.Helper()
	socket := socketPath(t)
	ln, err := net.Listen("unix", socket)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = ln.Close() })
	go func() {
		c, err := ln.Accept()
		if err != nil {
			return
		}
		defer func() { _ = c.Close() }()
		if m, err := control.NewReader(c).Read(); err != nil || m.Op != control.OpPasteMedia {
			return
		}
		for _, a := range answers {
			if control.Write(c, a) != nil {
				return
			}
		}
	}()
	return socket
}

func reply(text string) *control.Message {
	return &control.Message{Header: control.Header{Op: control.OpReply}, Payload: []byte(text)}
}

func part(typ string, size int64) *control.Message {
	return &control.Message{Header: control.Header{Op: control.OpPart, Part: &control.Part{Type: typ, Size: size}}}
}

func data(b string) *control.Message {
	return &control.Message{Header: control.Header{Op: control.OpData}, Payload: []byte(b)}
}

func done() *control.Message {
	return &control.Message{Header: control.Header{Op: control.OpPart, Done: true}}
}

// TestFetchMediaRefuses: a copy the service sends out of shape, too large
// or of nothing the clipboard can hold is refused, never half written.
func TestFetchMediaRefuses(t *testing.T) {
	cases := []struct {
		name    string
		answers []*control.Message
		want    string
	}{
		{"too large", []*control.Message{reply(""), part(clip.TypePNG, MaxImage+1)}, "larger than"},
		{"too large together", []*control.Message{reply(""), part(clip.TypePNG, MaxImage/2+1), part(clip.TypeJPEG, MaxImage/2+1)}, "larger than"},
		{"formatted text too large", []*control.Message{reply(""), part(clip.TypeHTML, MaxHTML+1)}, "formatted text is larger"},
		{"bytes before a part", []*control.Message{reply(""), data("x")}, "before a part"},
		{"more bytes than the part", []*control.Message{reply(""), part(clip.TypePNG, 2), data("abc")}, "more bytes"},
		{"nothing", []*control.Message{reply(""), done()}, "no image or formatted text"},
		{"only another type", []*control.Message{reply(""), part("text/x-other", 1), data("a"), done()}, "no image or formatted text"},
		{"cut off", []*control.Message{reply(""), part(clip.TypePNG, 3), data("a")}, ""},
		{"cut off before the first part", []*control.Message{reply("")}, ""},
		{"files without a folder for them", []*control.Message{reply(""), {Header: control.Header{Op: control.OpPart, Part: &control.Part{Path: "a.txt", Size: 1}}}}, "takes no files"},
		{"refused", []*control.Message{{Header: control.Header{Op: control.OpReply, Error: "nothing to paste"}}}, "nothing to paste"},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			got, err := fetchMedia(t.Context(), scripted(t, c.answers...), nil, "")
			if err == nil {
				t.Fatalf("fetched %+v, want a refusal", got)
			}
			if !strings.Contains(err.Error(), c.want) {
				t.Fatalf("error %q, want it to say %q", err, c.want)
			}
		})
	}
	var re *control.RequestError
	_, err := fetchMedia(t.Context(), scripted(t, cases[len(cases)-1].answers...), nil, "")
	if !errors.As(err, &re) {
		t.Fatalf("a refused paste gave %T %v, want the service's refusal", err, err)
	}
	if _, err := fetchMedia(t.Context(), filepath.Join(t.TempDir(), "none.sock"), nil, ""); err == nil {
		t.Fatal("fetched from a service that is not running")
	}
}

// TestFetchMediaPrefersPNG: of an image sent in several forms the PNG is
// taken over the JPEG, whatever the order, with the formatted text and the
// plain-text alternative beside it.
func TestFetchMediaPrefersPNG(t *testing.T) {
	got, err := fetchMedia(t.Context(), scripted(t, reply("alt"),
		part(clip.TypeJPEG, 1), data("j"),
		part(clip.TypeHTML, 3), data("<b>"),
		part(clip.TypePNG, 2), data("p"), data("n"),
		done()), nil, "")
	if err != nil {
		t.Fatal(err)
	}
	if got.image == nil || got.image.Type != clip.TypePNG || !bytes.Equal(got.image.Data, []byte("pn")) {
		t.Fatalf("image %+v, want the PNG", got.image)
	}
	if got.html != "<b>" || got.text != "alt" {
		t.Fatalf("formatted text %q, text %q", got.html, got.text)
	}
}

// TestWriteMediaRefuses: a copy the clipboard holds in no form is refused.
func TestWriteMediaRefuses(t *testing.T) {
	b := newBoard()
	for _, m := range []media{{image: &Image{Type: clip.TypePNG}}, {html: "<b>x</b>"}, {files: []string{"/a"}}, {}} {
		if err := writeMedia(b, m); err == nil {
			t.Fatalf("a text-only clipboard took %+v", m)
		}
	}
}

// TestCopies: without a folder for copies there are none; starting empties
// the folder of earlier copies; a copy that did not arrive is removed and
// is no longer the current one.
func TestCopies(t *testing.T) {
	if c := newCopies("", t.Logf); c != nil {
		t.Fatalf("copies without a folder: %+v", c)
	}
	root := t.TempDir()
	if err := os.MkdirAll(filepath.Join(root, "copy-old", "x"), 0o700); err != nil {
		t.Fatal(err)
	}
	c := newCopies(root, t.Logf)
	if left, _ := os.ReadDir(root); len(left) != 0 {
		t.Fatalf("earlier copies left: %v", left)
	}
	dir, err := c.fresh()
	if err != nil {
		t.Fatal(err)
	}
	c.drop(dir)
	if _, err := os.Stat(dir); !os.IsNotExist(err) {
		t.Fatalf("the dropped copy is still there: %v", err)
	}
	if c.cur != "" {
		t.Fatalf("the dropped copy is still the current one: %q", c.cur)
	}
	// A folder for copies that cannot be made.
	file := filepath.Join(t.TempDir(), "file")
	if err := os.WriteFile(file, nil, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := (&copies{root: filepath.Join(file, "sub")}).fresh(); err == nil {
		t.Fatal("made a folder for copies under a file")
	}
}
