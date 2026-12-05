// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"context"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/actions"
	"github.com/HunterEwok/cbb/internal/control"
)

// logs is a Logf whose lines the test waits for.
type logs chan string

func (l logs) logf(format string, args ...any) {
	select {
	case l <- fmt.Sprintf(format, args...):
	default:
	}
}

func (l logs) expect(t *testing.T, part string) {
	t.Helper()
	deadline := time.After(10 * time.Second)
	for {
		select {
		case line := <-l:
			if strings.Contains(line, part) {
				return
			}
		case <-deadline:
			t.Fatalf("no log line with %q", part)
		}
	}
}

// failingBoard is a fakeBoard whose writes fail.
type failingBoard struct{ *fakeBoard }

func (b failingBoard) Write(string, bool) error { return errors.New("the clipboard is locked") }

// A watcher that does not paste refuses a remote paste and a preset, the
// group's images that do not come write their plain text instead, and a
// copy that cannot go is only logged: the connector goes on.
func TestApplyRefusesAndFallsBack(t *testing.T) {
	socket := socketPath(t)
	f := listenFake(t, socket)
	b := newBoard()
	l := make(logs, 64)
	runWith(t, func(context.Context) Config { return Config{Socket: socket, Board: b, Logf: l.logf} })
	s := f.next(t)
	send := func(h control.Header, payload string) {
		t.Helper()
		if err := control.Write(s.c, &control.Message{Header: h, Payload: []byte(payload)}); err != nil {
			t.Fatal(err)
		}
	}
	answer := func(op string) *control.Message {
		t.Helper()
		for {
			m, err := s.r.Read()
			if err != nil {
				t.Fatal(err)
			}
			if m.Op == op {
				return m
			}
		}
	}

	send(control.Header{Op: control.OpAct, Seq: 3, Name: actions.Lock}, "")
	if m := answer(control.OpActed); m.Seq != 3 || !m.Refused || !strings.Contains(m.Error, "runs no presets") {
		t.Errorf("a preset: %+v", m.Header)
	}
	send(control.Header{Op: control.OpInject, Seq: 4}, "text")
	if m := answer(control.OpInjected); m.Seq != 4 || !m.Refused || m.Error != "this watcher does not paste" {
		t.Errorf("a paste: %+v", m.Header)
	}
	send(control.Header{Op: control.OpInject, Kind: control.KindMedia, Seq: 5}, "copy-1")
	if m := answer(control.OpInjected); m.Seq != 5 || !m.Refused || !strings.Contains(m.Error, "only text") {
		t.Errorf("a paste of images: %+v", m.Header)
	}

	// The group's copy cannot be fetched from this service: its plain text
	// goes in instead; with none, nothing does.
	s.write(t, control.Header{Kind: control.KindMedia, Seq: 1}, "")
	l.expect(t, "fetching it")
	s.write(t, control.Header{Kind: control.KindMedia, Seq: 2}, "the alternative")
	expectWrite(t, b, "the alternative", false)
	select {
	case w := <-b.writes:
		t.Errorf("a copy with no plain text wrote %+v", w)
	default:
	}

	// A copy that does not reach the service is logged, by what it was.
	b.copyOn(Item{Image: &Image{Type: "image/png", Data: []byte("png")}})
	l.expect(t, "a copied image not synced")
	b.copyOn(Item{HTML: "<b>x</b>", Text: "x"})
	l.expect(t, "a copied formatted text not synced")
	b.copyOn(Item{Files: []string{filepath.Join(t.TempDir(), "gone")}})
	l.expect(t, "copied files not synced")
}

// A clipboard that refuses a write is logged, and the connector goes on.
func TestApplyBoardRefusesWrites(t *testing.T) {
	socket := socketPath(t)
	f := listenFake(t, socket)
	b := failingBoard{newBoard()}
	l := make(logs, 64)
	runWith(t, func(context.Context) Config { return Config{Socket: socket, Board: b, Logf: l.logf} })
	s := f.next(t)
	s.write(t, control.Header{Seq: 1}, "text")
	l.expect(t, "writing the clipboard: the clipboard is locked")
	s.write(t, control.Header{Kind: control.KindMedia, Seq: 2}, "the alternative")
	l.expect(t, "fetching it")
	l.expect(t, "writing the clipboard: the clipboard is locked")
}

// A session that cannot find or read its user's consent pastes nothing.
func TestInjectWithoutConsentFile(t *testing.T) {
	tgt := &ctxTarget{}
	inject := func() *control.Message {
		return injected(context.Background(), tgt, &control.Message{Header: control.Header{Op: control.OpInject, Seq: 1, Method: "paste"}, Payload: []byte("x")}, t.Logf)
	}
	old := ownDir
	t.Cleanup(func() { ownDir = old })
	ownDir = func() (string, error) { return "", errors.New("no home") }
	if ans := inject(); !ans.Refused || !strings.Contains(ans.Error, "cannot find its user's settings") {
		t.Errorf("no settings folder: %+v", ans.Header)
	}
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, actions.ConsentFile), []byte("{broken"), 0o600); err != nil {
		t.Fatal(err)
	}
	ownDir = func() (string, error) { return dir, nil }
	if ans := inject(); !ans.Refused || !strings.Contains(ans.Error, "cannot read its user's consent") {
		t.Errorf("a broken consent file: %+v", ans.Header)
	}
}
