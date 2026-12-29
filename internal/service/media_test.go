// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"crypto/rand"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/clip"
	"github.com/HunterEwok/cbb/internal/control"
)

// sentPart is a part of a test copy with its bytes.
type sentPart struct {
	control.Part
	data []byte
}

func file(path string, data []byte) sentPart {
	return sentPart{Part: control.Part{Path: path, Size: int64(len(data))}, data: data}
}

// copyMedia sends a copy as cbb copy FILE does.
func (s *testService) copyMedia(t *testing.T, text string, parts ...sentPart) error {
	t.Helper()
	return s.givesMedia(t, control.Header{Op: control.OpCopyMedia}, text, parts...)
}

// sendMedia sends images or files to a device as cbb send -on does.
func (s *testService) sendMedia(t *testing.T, device string, parts ...sentPart) error {
	t.Helper()
	return s.givesMedia(t, control.Header{Op: control.OpSendMedia, Device: device}, "", parts...)
}

func (s *testService) givesMedia(t *testing.T, h control.Header, text string, parts ...sentPart) error {
	t.Helper()
	c := s.dial(t)
	defer func() { _ = c.Close() }()
	if err := c.Send(&control.Message{Header: h, Payload: []byte(text)}); err != nil {
		t.Fatal(err)
	}
	for _, p := range parts {
		if err := c.Send(&control.Message{Header: control.Header{Op: control.OpPart, Part: &p.Part}}); err != nil {
			break
		}
		for b := p.data; len(b) > 0; {
			n := min(len(b), 1<<20)
			if err := c.Send(&control.Message{Header: control.Header{Op: control.OpData}, Payload: b[:n]}); err != nil {
				break
			}
			b = b[n:]
		}
	}
	_ = c.Send(&control.Message{Header: control.Header{Op: control.OpPart, Done: true}})
	_, err := c.Receive()
	return err
}

// pasteMedia asks for the clipboard's images or files as cbb paste -o
// does.
func (s *testService) pasteMedia(t *testing.T) (string, []sentPart, error) {
	t.Helper()
	return s.pasteMediaOf(t, "")
}

// pasteMediaOf asks for the copy with this ID, as a connector does for a
// remote paste; without one, for the clipboard's.
func (s *testService) pasteMediaOf(t *testing.T, id string) (string, []sentPart, error) {
	t.Helper()
	c := s.dial(t)
	defer func() { _ = c.Close() }()
	m, err := c.Do(&control.Message{Header: control.Header{Op: control.OpPasteMedia, Value: id}})
	if err != nil {
		return "", nil, err
	}
	text := string(m.Payload)
	var parts []sentPart
	for {
		m, err := c.Receive()
		if err != nil {
			return "", nil, err
		}
		switch {
		case m.Done:
			return text, parts, nil
		case m.Part != nil:
			parts = append(parts, sentPart{Part: *m.Part})
		case len(parts) > 0:
			parts[len(parts)-1].data = append(parts[len(parts)-1].data, m.Payload...)
		default:
			t.Fatalf("bytes before a part: %+v", m.Header)
		}
	}
}

func randomBytes(n int) []byte {
	b := make([]byte, n)
	rand.Read(b)
	return b
}

// TestMedia: files and images copied on a device are pasted there whole and go
// to no other one by themselves; sent to one, they wait there whole. A watcher
// hears of what its clipboard takes, and what is over a device's limit does not
// come.
func TestMedia(t *testing.T) {
	a := startMember(t, "host", "-port", "0")
	b := startMember(t, "one", "-no-listen", "-peer", a.addr(t))
	online(t, a, b)
	if _, _, err := b.pasteMedia(t); err == nil || !strings.Contains(err.Error(), "holds no images or files") {
		t.Errorf("paste -o of an empty clipboard: %v", err)
	}

	sent := []sentPart{
		{Part: control.Part{Path: "photos", Dir: true}},
		file("photos/one.jpg", randomBytes(3<<20+5)),
		file("photos/empty.txt", nil),
		file("notes.txt", []byte("hello")),
	}
	if err := a.copyMedia(t, "photos, notes.txt", sent...); err != nil {
		t.Fatal(err)
	}
	a.pastes(t, "photos, notes.txt", sent...)
	if err := a.sendMedia(t, a.nameOf(t, b), sent...); err != nil {
		t.Fatal(err)
	}
	if p := b.paste(t); p != "" {
		t.Errorf("a copy of files put %q on the clipboard of another device", p)
	}
	wait := b.must(t, control.Header{Op: control.OpFiles}, "")
	if wait.Value == "" || wait.Name != b.nameOf(t, a) {
		t.Fatalf("the files that wait: %+v", wait.Header)
	}
	_, got, err := b.pasteMediaOf(t, wait.Value)
	if err != nil {
		t.Fatal(err)
	}
	same(t, b.name, got, sent)
	b.must(t, control.Header{Op: control.OpFilesTook, Value: wait.Value}, "")
	if m := b.must(t, control.Header{Op: control.OpFiles}, ""); m.Value != "" {
		t.Errorf("files that were taken wait still: %+v", m.Header)
	}
	if err := b.copyMedia(t, "photos, notes.txt", sent...); err != nil {
		t.Fatal(err)
	}
	b.pastes(t, "photos, notes.txt", sent...)

	// A watcher whose clipboard takes images hears of the image; one that
	// takes text alone hears the next text and nothing before it. The first
	// watcher also gets what came before it, as the text it can write.
	images := b.watches(t, control.Header{Op: control.OpWatch, Images: true})
	if m, err := images.Receive(); err != nil || m.Kind != control.KindText || string(m.Payload) != "photos, notes.txt" {
		t.Fatalf("the image watcher got %+v, %v", m, err)
	}
	texts := b.watches(t, control.Header{Op: control.OpWatch})
	png := sentPart{Part: control.Part{Type: clip.TypePNG, Size: 1 << 20}, data: randomBytes(1 << 20)}
	if err := b.copyMedia(t, "", png); err != nil {
		t.Fatal(err)
	}
	if m, err := images.Receive(); err != nil || m.Op != control.OpWrite || m.Kind != control.KindMedia {
		t.Fatalf("the image watcher got %+v, %v", m, err)
	}
	b.pastes(t, "", png)
	if _, err := b.do(t, control.Header{Op: control.OpPaste}, ""); err == nil || !strings.Contains(err.Error(), "paste -o") {
		t.Errorf("paste of an image without a text: %v", err)
	}
	b.untilNewer(t)
	a.must(t, control.Header{Op: control.OpCopy}, "a text")
	if m, err := texts.Receive(); err != nil || m.Op != control.OpWrite || string(m.Payload) != "a text" {
		t.Errorf("the text watcher got %+v, %v", m, err)
	}

	// A copy over the device's own limit.
	for _, bad := range [][2]string{{"max-copy", "512KiB"}, {"max-copy", "2GiB"}, {"max-copy-away", "200MiB"}, {"colour", "red"}, {"max-copy", "lots"}} {
		if _, err := b.do(t, control.Header{Op: control.OpConfig, Name: bad[0], Value: bad[1]}, ""); err == nil {
			t.Errorf("config %s %s succeeded", bad[0], bad[1])
		}
	}
	large := file("large.bin", randomBytes(3<<20))
	if err := b.copyMedia(t, "large", large); err != nil {
		t.Fatal(err)
	}
	m := b.must(t, control.Header{Op: control.OpConfig, Name: "max-copy", Value: "2MiB"}, "")
	if m.Status.Media.MaxCopy != 2<<20 || m.Status.Media.MaxCopyAway != 2<<20 {
		t.Fatalf("config max-copy 2MiB: %+v", m.Status.Media)
	}
	if err := a.sendMedia(t, a.nameOf(t, b), large); err == nil || !strings.Contains(err.Error(), "larger than that device takes") {
		t.Errorf("sending files over the limit: %v", err)
	}
	if _, _, err := b.pasteMedia(t); err == nil || !strings.Contains(err.Error(), "limit of 2 MiB") {
		t.Errorf("paste -o of a copy over the limit: %v", err)
	}
	if failed := b.status(t).Media.Failed; !strings.Contains(failed, "limit of 2 MiB") {
		t.Errorf("the status says %q of the copy over the limit", failed)
	}
	if err := b.copyMedia(t, "", large); err == nil || !strings.Contains(err.Error(), "limit of 2 MiB") {
		t.Errorf("copying over the limit: %v", err)
	}

	// The setting stays over a restart, and no content does.
	b.stop()
	b = restartService(t, b)
	if st := b.status(t); st.Media == nil || st.Media.MaxCopy != 2<<20 {
		t.Errorf("after a restart: %+v", st.Media)
	}
	left, err := filepath.Glob(filepath.Join(b.dir, "*", "*.content"))
	if err != nil || len(left) != 0 {
		t.Errorf("content after a restart: %v, %v", left, err)
	}
}

// pastes checks that cbb paste -o gives these parts and this text.
func (s *testService) pastes(t *testing.T, text string, want ...sentPart) {
	t.Helper()
	gotText, got, err := s.pasteMedia(t)
	if err != nil {
		t.Fatalf("paste -o on %s: %v", s.name, err)
	}
	if gotText != text {
		t.Fatalf("paste -o on %s: %q", s.name, gotText)
	}
	same(t, s.name, got, want)
}

// same checks that the parts got on the device name are the parts want.
func same(t *testing.T, name string, got, want []sentPart) {
	t.Helper()
	if len(got) != len(want) {
		t.Fatalf("%s has %d parts, want %d", name, len(got), len(want))
	}
	for i, p := range got {
		if p.Part != want[i].Part || !bytes.Equal(p.data, want[i].data) {
			t.Errorf("part %d on %s: %+v with %d bytes, want %+v", i, name, p.Part, len(p.data), want[i].Part)
		}
	}
}

// watches opens a watcher, whose clipboard is empty.
func (s *testService) watches(t *testing.T, h control.Header) *control.Client {
	t.Helper()
	c := s.dial(t)
	t.Cleanup(func() { _ = c.Close() })
	if _, err := c.Do(&control.Message{Header: h}); err != nil {
		t.Fatal(err)
	}
	_ = c.SetDeadline(time.Now().Add(10 * time.Second))
	return c
}
