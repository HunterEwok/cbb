// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"net"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// lots is a service where files of other devices wait, the oldest lot first:
// what each request for one is answered with, by its ID.
type lots struct {
	mu    sync.Mutex
	order []string
	parts map[string][]*control.Message
	took  []string
}

// serve answers the requests on a new control socket.
func (l *lots) serve(t *testing.T) string {
	t.Helper()
	socket := socketPath(t)
	ln, err := net.Listen("unix", socket)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = ln.Close() })
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			if m, err := control.NewReader(c).Read(); err == nil {
				for _, a := range l.answer(m) {
					_ = control.Write(c, a)
				}
			}
			_ = c.Close()
		}
	}()
	return socket
}

func (l *lots) answer(m *control.Message) []*control.Message {
	l.mu.Lock()
	defer l.mu.Unlock()
	said := &control.Message{Header: control.Header{Op: control.OpReply}}
	switch m.Op {
	case control.OpFiles:
		if len(l.order) > 0 {
			said.Value, said.Name = l.order[0], "phone"
		}
	case control.OpFilesTook:
		l.took = append(l.took, m.Value)
		l.order = slices.DeleteFunc(l.order, func(id string) bool { return id == m.Value })
	case control.OpPasteMedia:
		return append([]*control.Message{said}, l.parts[m.Value]...)
	}
	return []*control.Message{said}
}

func (l *lots) taken() []string {
	l.mu.Lock()
	defer l.mu.Unlock()
	return slices.Clone(l.took)
}

// names lists the folder dir.
func names(t *testing.T, dir string) []string {
	t.Helper()
	all, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	var n []string
	for _, e := range all {
		n = append(n, e.Name())
	}
	return n
}

func folder(path string) *control.Message {
	return &control.Message{Header: control.Header{Op: control.OpPart, Part: &control.Part{Path: path, Dir: true}}}
}

// TestSaveWaiting: every lot that waits comes into the folder, beside what is
// there and never over it, and the service hears of each only once it is
// saved. One that breaks off leaves nothing and stays at the service.
func TestSaveWaiting(t *testing.T) {
	dir := filepath.Join(t.TempDir(), "Downloads", "CBB")
	l := &lots{order: []string{"01", "02"}, parts: map[string][]*control.Message{
		"01": {folder("Trip"), filePart("Trip/a.txt", 2), data("hi"), filePart("note.txt", 1), data("1"), done()},
		"02": {filePart("note.txt", 1), data("2"), folder("Trip"), done()},
	}}
	socket := l.serve(t)
	if err := saveWaiting(t.Context(), socket, dir, t.Logf); err != nil {
		t.Fatal(err)
	}
	if got, want := names(t, dir), []string{"Trip", "Trip (2)", "note (2).txt", "note.txt"}; !slices.Equal(got, want) {
		t.Errorf("the folder has %q, want %q", got, want)
	}
	for name, want := range map[string]string{"Trip/a.txt": "hi", "note.txt": "1", "note (2).txt": "2"} {
		if b, err := os.ReadFile(filepath.Join(dir, name)); err != nil || string(b) != want {
			t.Errorf("%s holds %q, %v", name, b, err)
		}
	}
	if got := l.taken(); !slices.Equal(got, []string{"01", "02"}) {
		t.Errorf("the service heard of %q", got)
	}

	l.mu.Lock()
	l.order, l.parts = []string{"03"}, map[string][]*control.Message{"03": {filePart("late.txt", 2), data("h")}}
	l.mu.Unlock()
	if err := saveWaiting(t.Context(), socket, dir, t.Logf); err == nil {
		t.Error("files that broke off were saved")
	}
	if got := names(t, dir); len(got) != 4 {
		t.Errorf("they left something: %q", got)
	}
	if got := l.taken(); len(got) != 2 {
		t.Errorf("the service heard of %q", got)
	}
}

// TestSaveWaitingWithoutAFolder: files stay at the service when the folder
// cannot be made.
func TestSaveWaitingWithoutAFolder(t *testing.T) {
	file := filepath.Join(t.TempDir(), "file")
	if err := os.WriteFile(file, nil, 0o600); err != nil {
		t.Fatal(err)
	}
	l := &lots{order: []string{"01"}, parts: map[string][]*control.Message{"01": {filePart("a", 1), data("a"), done()}}}
	if err := saveWaiting(t.Context(), l.serve(t), filepath.Join(file, "CBB"), t.Logf); err == nil {
		t.Error("saved into a file")
	}
	if got := l.taken(); len(got) != 0 {
		t.Errorf("the service heard of %q", got)
	}
}

func TestFreeName(t *testing.T) {
	dir := t.TempDir()
	for _, want := range []string{".profile", ".profile (2)", "a.tar.gz", "a.tar (2).gz", "a.tar (3).gz", "b", "b (2)"} {
		name := want
		if at := strings.Index(want, " ("); at > 0 {
			name = want[:at] + want[at+len(" (2)"):]
		}
		got, err := freeName(dir, name)
		if err != nil || filepath.Base(got) != want {
			t.Fatalf("%s goes to %s, %v; want %s", name, got, err, want)
		}
		if err := os.WriteFile(got, nil, 0o600); err != nil {
			t.Fatal(err)
		}
	}
}

// TestFilesAreSavedWhenTheServiceSaysSo: a files message of the service has
// the connector save what waits, and one without a folder leaves it there.
func TestFilesAreSavedWhenTheServiceSaysSo(t *testing.T) {
	l := &lots{order: []string{"01"}, parts: map[string][]*control.Message{"01": {filePart("a", 1), data("a"), done()}}}
	c := make(chan struct{}, 1)
	dir := filepath.Join(t.TempDir(), "CBB")
	saver := startSaver(t.Context(), l.serve(t), dir, func(string, ...any) { c <- struct{}{} })
	saver()
	<-c
	if got := names(t, dir); !slices.Equal(got, []string{"a"}) {
		t.Errorf("the folder has %q", got)
	}
	startSaver(t.Context(), "nowhere", "", t.Fatalf)()
}
