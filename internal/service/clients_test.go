// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"context"
	"strings"
	"sync"
	"testing"

	"github.com/HunterEwok/cbb/internal/connector"
	"github.com/HunterEwok/cbb/internal/control"
)

// TestAloneClients: the command line and the desktop's clipboard agent share
// the service's clipboard: cbb status and config, a text with cbb
// copy and cbb paste, and the agent both ways (docs/design.md, "The
// service and its helper").
func TestAloneClients(t *testing.T) {
	s := startInGroup(t, "small")
	must := func(stdin string, args ...string) string {
		t.Helper()
		out, code := s.run(t, stdin, args...)
		if code != 0 {
			t.Fatalf("cbb %s exited with %d\n%s", strings.Join(args, " "), code, out)
		}
		return out
	}

	if out := must("", "status"); !strings.Contains(out, s.status(t).Group) {
		t.Errorf("cbb status does not name the group:\n%s", out)
	}
	if out := must("", "config"); !strings.Contains(out, "max-copy       100 MiB") || !strings.Contains(out, "max-copy-away  25 MiB") {
		t.Errorf("cbb config:\n%s", out)
	}
	if out := must("", "config", "max-copy", "10MiB"); !strings.Contains(out, "max-copy       10 MiB") || !strings.Contains(out, "max-copy-away  10 MiB") {
		t.Errorf("cbb config max-copy 10MiB:\n%s", out)
	}
	if out, code := s.run(t, "", "config", "max-copy-away", "20MiB"); code == 0 || !strings.Contains(out, "max-copy-away must be") {
		t.Errorf("cbb config max-copy-away above max-copy exited with %d\n%s", code, out)
	}

	must("from the command line", "copy")
	if out := must("", "paste"); out != "from the command line" {
		t.Errorf("cbb paste: %q", out)
	}

	b := &agentBoard{changes: make(chan connector.Item, 4), writes: make(chan connector.Item, 4)}
	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan error, 1)
	go func() { done <- connector.Run(ctx, connector.Config{Socket: s.socket, Board: b, Logf: t.Logf}) }()
	t.Cleanup(func() {
		cancel()
		if err := <-done; err != nil {
			t.Errorf("the agent: %v", err)
		}
	})
	// The copy made before the agent came waits for it.
	if it := b.next(t); it.Text != "from the command line" {
		t.Fatalf("the agent wrote %+v, want the text copied before it came", it)
	}
	must("to the agent", "copy")
	if it := b.next(t); it.Text != "to the agent" || it.Secret {
		t.Fatalf("the agent wrote %+v, want the text of cbb copy", it)
	}
	b.changes <- connector.Item{Text: "from the agent"}
	waitFor(t, "cbb paste has the agent's text", func() bool { out, code := s.run(t, "", "paste"); return code == 0 && out == "from the agent" })
	if st := s.status(t); st.Mode != "shared" {
		t.Errorf("the mode with the agent on is %q", st.Mode)
	}
	if _, err := s.do(t, control.Header{Op: control.OpPasteMedia}, ""); err == nil {
		t.Error("the text on the clipboard was given as files")
	}
}

type agentBoard struct {
	mu      sync.Mutex
	item    connector.Item
	has     bool
	changes chan connector.Item
	writes  chan connector.Item
}

func (b *agentBoard) Current() (connector.Item, bool, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.item, b.has, nil
}

func (b *agentBoard) Next(ctx context.Context) (connector.Item, bool, error) {
	select {
	case it := <-b.changes:
		b.set(it)
		return it, true, nil
	case <-ctx.Done():
		return connector.Item{}, false, ctx.Err()
	}
}

func (b *agentBoard) set(it connector.Item) {
	b.mu.Lock()
	b.item, b.has = it, true
	b.mu.Unlock()
}

func (b *agentBoard) Write(text string, secret bool) error {
	it := connector.Item{Text: text, Secret: secret}
	b.set(it)
	b.writes <- it
	return nil
}

func (b *agentBoard) WriteImage(img connector.Image, text string) error {
	it := connector.Item{Text: text, Image: &img}
	b.set(it)
	b.writes <- it
	return nil
}

func (b *agentBoard) ClearIfUnchanged() error { return nil }

// next is the next write the agent made.
func (b *agentBoard) next(t *testing.T) connector.Item {
	t.Helper()
	var it connector.Item
	waitFor(t, "the agent writes", func() bool {
		select {
		case it = <-b.writes:
			return true
		default:
			return false
		}
	})
	return it
}
