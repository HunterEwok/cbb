// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"context"
	"encoding/json"
	"errors"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/actions"
	"github.com/HunterEwok/cbb/internal/clip"
	"github.com/HunterEwok/cbb/internal/control"
)

// fakeBoard is a clipboard that the test changes by hand.
type fakeBoard struct {
	mu       sync.Mutex
	item     Item
	has      bool
	changes  chan Item
	writes   chan Item
	ownWrite bool      // the clipboard still holds the last Write
	cleared  chan bool // each ClearIfUnchanged: whether it gave the clipboard up
}

func newBoard() *fakeBoard {
	return &fakeBoard{changes: make(chan Item, 16), writes: make(chan Item, 16), cleared: make(chan bool, 16)}
}

func (b *fakeBoard) Current() (Item, bool, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.item, b.has, nil
}

func (b *fakeBoard) Next(ctx context.Context) (Item, bool, error) {
	select {
	case it := <-b.changes:
		b.mu.Lock()
		b.item, b.has, b.ownWrite = it, true, false
		b.mu.Unlock()
		return it, true, nil
	case <-ctx.Done():
		return Item{}, false, ctx.Err()
	}
}

func (b *fakeBoard) Write(text string, secret bool) error {
	b.mu.Lock()
	b.item, b.has, b.ownWrite = Item{Text: text, Secret: secret}, true, true
	b.mu.Unlock()
	b.writes <- Item{Text: text, Secret: secret}
	return nil
}

func (b *fakeBoard) ClearIfUnchanged() error {
	b.mu.Lock()
	defer b.mu.Unlock()
	if b.ownWrite {
		b.item, b.has = Item{}, false
	}
	b.cleared <- b.ownWrite
	return nil
}

// copyOn is the user copying on the desktop.
func (b *fakeBoard) copyOn(it Item) { b.changes <- it }

// startService runs the service, the Rust cbb that CBB_TEST_RUST_SERVICE
// names, alone: without mDNS or the member port. Without it the test is
// skipped; CI's service job sets it.
func startService(t *testing.T) string {
	t.Helper()
	bin := os.Getenv("CBB_TEST_RUST_SERVICE")
	if bin == "" {
		t.Skip("CBB_TEST_RUST_SERVICE is not set")
	}
	dir, err := os.MkdirTemp("", "cb")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	socket := filepath.Join(dir, "c.sock")
	cmd := exec.Command(bin, "-state", dir, "-socket", socket, "service", "-name", "pi", "-no-mdns", "-no-listen")
	cmd.Stdout, cmd.Stderr = os.Stderr, os.Stderr
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		_ = cmd.Process.Signal(os.Interrupt)
		done := make(chan struct{})
		go func() { _ = cmd.Wait(); close(done) }()
		select {
		case <-done:
		case <-time.After(5 * time.Second):
			_ = cmd.Process.Kill()
			<-done
		}
	})
	deadline := time.Now().Add(10 * time.Second)
	// The admin socket, which OpNew goes to, opens a moment after the
	// user's one: wait for both.
	var c *control.Client
	for {
		if u, err := control.Dial(socket); err == nil {
			_ = u.Close()
			if c, err = control.DialAt(socket, control.OpNew); err == nil {
				break
			}
		}
		if time.Now().After(deadline) {
			t.Fatal("the service did not start")
		}
		time.Sleep(10 * time.Millisecond)
	}
	if _, err := c.Do(&control.Message{Header: control.Header{Op: control.OpNew}}); err != nil {
		t.Fatal(err)
	}
	_ = c.Close()
	// The service starts in its new group a moment later; the tests' waits
	// start once it runs there.
	for {
		if c, err := control.Dial(socket); err == nil {
			m, err := c.Do(&control.Message{Header: control.Header{Op: control.OpStatus}})
			_ = c.Close()
			if err == nil && m.Status != nil && m.Status.Group != "" {
				return socket
			}
		}
		if time.Now().After(deadline) {
			t.Fatal("the service did not start in its group")
		}
		time.Sleep(10 * time.Millisecond)
	}
}

func do(t *testing.T, socket string, h control.Header, payload string) *control.Message {
	t.Helper()
	c, err := control.DialAt(socket, h.Op)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = c.Close() }()
	m, err := c.Do(&control.Message{Header: h, Payload: []byte(payload)})
	if err != nil {
		t.Fatal(err)
	}
	return m
}

func waitFor(t *testing.T, what string, ok func() bool) {
	t.Helper()
	deadline := time.Now().Add(5 * time.Second)
	for !ok() {
		if time.Now().After(deadline) {
			t.Fatalf("timed out waiting for %s", what)
		}
		time.Sleep(10 * time.Millisecond)
	}
}

// watching copies text on b until the service has it. Each watcher tells
// the service what its clipboard holds as it connects, so the other
// board's watcher, connecting a moment later, can replace a first copy
// with its empty clipboard; once both watch, a copy stays.
func watching(t *testing.T, socket string, b *fakeBoard, text string) {
	t.Helper()
	next := time.Now()
	waitFor(t, "the board's copy", func() bool {
		if paste(t, socket) == text {
			return true
		}
		if time.Now().After(next) {
			b.copyOn(Item{Text: text})
			next = time.Now().Add(500 * time.Millisecond)
		}
		return false
	})
}

func paste(t *testing.T, socket string) string {
	t.Helper()
	c, err := control.Dial(socket)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = c.Close() }()
	m, err := c.Do(&control.Message{Header: control.Header{Op: control.OpPaste}})
	if err != nil {
		return ""
	}
	return string(m.Payload)
}

func run(t *testing.T, socket string, b Board) {
	t.Helper()
	runWith(t, func(context.Context) Config { return Config{Socket: socket, Board: b, Logf: t.Logf} })
}

// runWith runs the connector with the Config cfg makes for its context.
func runWith(t *testing.T, cfg func(context.Context) Config) {
	t.Helper()
	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan error, 1)
	c := cfg(ctx)
	go func() { done <- Run(ctx, c) }()
	t.Cleanup(func() {
		cancel()
		if err := <-done; err != nil {
			t.Errorf("the connector: %v", err)
		}
	})
}

// waits makes the connector tell each wait before a try on the channel it
// returns, and try again at once; after release it tells no more.
func waits(ctx context.Context, cfg *Config) (asked <-chan time.Duration, release func()) {
	ch := make(chan time.Duration)
	released := make(chan struct{})
	cfg.wait = func(d time.Duration) <-chan time.Time {
		select {
		case ch <- d:
		case <-released:
		case <-ctx.Done():
		}
		now := make(chan time.Time, 1)
		now <- time.Time{}
		return now
	}
	var once sync.Once
	return ch, func() { once.Do(func() { close(released) }) }
}

// fakeTimer is a secret's expiry, which the test runs or sees stopped.
type fakeTimer struct {
	d       time.Duration
	f       func()
	stopped chan struct{}
	once    sync.Once
}

func (ft *fakeTimer) Stop() bool {
	ft.once.Do(func() { close(ft.stopped) })
	return true
}

func TestConnector(t *testing.T) {
	socket := startService(t)
	b := newBoard()
	b.item, b.has = Item{Text: "already there"}, true
	run(t, socket, b)
	// What the clipboard held at start is known to the service, without
	// an event (TestReport checks the message).
	waitFor(t, "the starting text", func() bool { return paste(t, socket) == "already there" })

	// A copy on the desktop reaches the service.
	b.copyOn(Item{Text: "copied on the desktop"})
	waitFor(t, "the desktop copy", func() bool { return paste(t, socket) == "copied on the desktop" })

	// One that came through Universal Clipboard too.
	b.copyOn(Item{Text: "from the iPhone", Remote: true})
	waitFor(t, "the Universal Clipboard copy", func() bool { return paste(t, socket) == "from the iPhone" })

	// A deliberate copy, as from tmux, reaches the desktop clipboard.
	do(t, socket, control.Header{Op: control.OpCopy}, "from tmux")
	expectWrite(t, b, "from tmux", false)

	// A marked secret is not sent: the service only remembers it.
	b.copyOn(Item{Text: "hunter2", Secret: true})
	waitFor(t, "the marked secret", func() bool { return paste(t, socket) == "hunter2" })

	// A copy the group does not carry is skipped, and the session goes on.
	b.copyOn(Item{Text: strings.Repeat("x", clip.MaxText+100)})
	do(t, socket, control.Header{Op: control.OpCopy}, "after the big copy")
	expectWrite(t, b, "after the big copy", false)
}

func expectWrite(t *testing.T, b *fakeBoard, text string, secret bool) {
	t.Helper()
	if w := <-b.writes; w.Text != text || w.Secret != secret {
		t.Errorf("write %+v, want %q (secret %v)", w, text, secret)
	}
}

func TestReport(t *testing.T) {
	for _, tt := range []struct {
		name    string
		op      string
		it      Item
		wantOp  string
		kind    string
		via     string
		skipped bool
	}{
		{name: "a copy", op: control.OpCopied, it: Item{Text: "x"}, wantOp: control.OpCopied, kind: control.KindText, via: control.ViaCopy},
		{name: "the clipboard at start", op: control.OpClipboard, it: Item{Text: "x"}, wantOp: control.OpClipboard, kind: control.KindText, via: control.ViaCopy},
		{name: "a marked secret is never a copy", op: control.OpCopied, it: Item{Text: "x", Secret: true}, wantOp: control.OpClipboard, kind: control.KindSecret, via: control.ViaCopy},
		{name: "Universal Clipboard", op: control.OpCopied, it: Item{Text: "x", Remote: true}, wantOp: control.OpCopied, kind: control.KindText, via: control.ViaUniversal},
		{name: "a secret through Universal Clipboard", op: control.OpCopied, it: Item{Text: "x", Secret: true, Remote: true}, wantOp: control.OpClipboard, kind: control.KindSecret, via: control.ViaUniversal},
		{name: "empty", op: control.OpCopied, it: Item{}, skipped: true},
		{name: "over 1 MiB", op: control.OpCopied, it: Item{Text: strings.Repeat("x", clip.MaxText+1)}, skipped: true},
		{name: "not UTF-8", op: control.OpCopied, it: Item{Text: "\xff\xfe"}, skipped: true},
	} {
		m := report(tt.op, tt.it)
		if tt.skipped {
			if m != nil {
				t.Errorf("%s: reported %+v", tt.name, m.Header)
			}
			continue
		}
		if m == nil || m.Op != tt.wantOp || m.Kind != tt.kind || m.Via != tt.via || string(m.Payload) != tt.it.Text {
			t.Errorf("%s: got %+v", tt.name, m)
		}
	}
}

// fakeService is a control socket that the test drives: each session it
// accepts is handed to the test after the watch request.
type fakeService struct {
	ln       net.Listener
	sessions chan *fakeSession
}

type fakeSession struct {
	c     net.Conn
	r     *control.Reader
	watch *control.Message
}

func (f *fakeSession) write(t *testing.T, h control.Header, text string) {
	t.Helper()
	h.Op = control.OpWrite
	if err := control.Write(f.c, &control.Message{Header: h, Payload: []byte(text)}); err != nil {
		t.Fatal(err)
	}
}

func listenFake(t *testing.T, socket string) *fakeService {
	t.Helper()
	ln, err := net.Listen("unix", socket)
	if err != nil {
		t.Fatal(err)
	}
	f := &fakeService{ln: ln, sessions: make(chan *fakeSession, 8)}
	t.Cleanup(func() { _ = ln.Close() })
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			r := control.NewReader(c)
			m, err := r.Read()
			if err != nil || m.Op != control.OpWatch {
				_ = c.Close()
				continue
			}
			_ = control.Write(c, &control.Message{Header: control.Header{Op: control.OpReply}})
			f.sessions <- &fakeSession{c: c, r: r, watch: m}
		}
	}()
	return f
}

func (f *fakeService) next(t *testing.T) *fakeSession {
	t.Helper()
	s := <-f.sessions
	t.Cleanup(func() { _ = s.c.Close() })
	return s
}

func socketPath(t *testing.T) string {
	t.Helper()
	dir, err := os.MkdirTemp("", "cb")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(dir) })
	return filepath.Join(dir, "c.sock")
}

// expectCleared runs a secret's expiry and checks whether it gave the
// clipboard up.
func expectCleared(t *testing.T, b *fakeBoard, ft *fakeTimer, want bool) {
	t.Helper()
	ft.f()
	if got := <-b.cleared; got != want {
		t.Errorf("the clipboard given up: %v, want %v", got, want)
	}
}

func TestSecretExpires(t *testing.T) {
	socket := socketPath(t)
	f := listenFake(t, socket)
	b := newBoard()
	b.item, b.has = Item{Text: "on the desktop"}, true
	timers := make(chan *fakeTimer, 8)
	runWith(t, func(context.Context) Config {
		return Config{Socket: socket, Board: b, Logf: t.Logf, after: func(d time.Duration, f func()) stopper {
			ft := &fakeTimer{d: d, f: f, stopped: make(chan struct{})}
			timers <- ft
			return ft
		}}
	})
	s := f.next(t)
	if string(s.watch.Payload) != "on the desktop" || s.watch.Kind != control.KindText {
		t.Errorf("the watch request carried %+v %q", s.watch.Header, s.watch.Payload)
	}

	// The connector gives up a secret after the lifetime the service sent.
	s.write(t, control.Header{Kind: control.KindSecret, Seq: 1, TTLMS: 50}, "one-time code")
	expectWrite(t, b, "one-time code", true)
	ft := <-timers
	if ft.d != 50*time.Millisecond {
		t.Errorf("the secret expires after %v, want 50ms", ft.d)
	}
	expectCleared(t, b, ft, true)

	// Not when the user copied something else meanwhile: once the service
	// has the user's copy, the expiry finds it.
	s.write(t, control.Header{Kind: control.KindSecret, Seq: 2, TTLMS: 300}, "another code")
	expectWrite(t, b, "another code", true)
	ft = <-timers
	b.copyOn(Item{Text: "the user's copy"})
	if m, err := s.r.Read(); err != nil || string(m.Payload) != "the user's copy" {
		t.Fatalf("the service got %+v, %v", m, err)
	}
	expectCleared(t, b, ft, false)

	// A text written after a secret cancels its expiry.
	s.write(t, control.Header{Kind: control.KindSecret, Seq: 3, TTLMS: 300}, "a third code")
	expectWrite(t, b, "a third code", true)
	ft = <-timers
	s.write(t, control.Header{Seq: 4}, "plain text")
	expectWrite(t, b, "plain text", false)
	<-ft.stopped

	// Writes out of order are dropped.
	s.write(t, control.Header{Seq: 2}, "old")
	s.write(t, control.Header{Seq: 5}, "new")
	expectWrite(t, b, "new", false)

	// A secret still expires when the service connection ends.
	s.write(t, control.Header{Kind: control.KindSecret, Seq: 6, TTLMS: 300}, "code before a restart")
	expectWrite(t, b, "code before a restart", true)
	ft = <-timers
	_ = s.c.Close()
	expectCleared(t, b, ft, true)
}

func TestReconnect(t *testing.T) {
	socket := socketPath(t)
	b := newBoard()
	// No service yet: Run keeps trying and does not fail.
	var asked <-chan time.Duration
	var release func()
	runWith(t, func(ctx context.Context) Config {
		cfg := Config{Socket: socket, Board: b, Logf: t.Logf}
		asked, release = waits(ctx, &cfg)
		return cfg
	})
	<-asked
	<-asked
	release()
	f := listenFake(t, socket)
	s := f.next(t)
	s.write(t, control.Header{Seq: 1}, "first session")
	expectWrite(t, b, "first session", false)
	// The service restarts: the connector comes back.
	_ = s.c.Close()
	s = f.next(t)
	s.write(t, control.Header{Seq: 1}, "second session")
	expectWrite(t, b, "second session", false)
}

// goneBoard is a clipboard whose display went away.
type goneBoard struct{ *fakeBoard }

func (goneBoard) Next(context.Context) (Item, bool, error) { return Item{}, false, ErrBoardGone }

func TestBoardGone(t *testing.T) {
	socket := socketPath(t)
	listenFake(t, socket)
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	if err := Run(ctx, Config{Socket: socket, Board: goneBoard{newBoard()}, Logf: t.Logf}); !errors.Is(err, ErrBoardGone) {
		t.Errorf("Run = %v, want ErrBoardGone", err)
	}
}

// TestRefusedThenWatches: a service that turns the watch down, as one in no
// group does, is asked again soon, so the connector watches within a few
// seconds of the device joining, not after a grown backoff.
func TestRefusedThenWatches(t *testing.T) {
	socket := socketPath(t)
	ln, err := net.Listen("unix", socket)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = ln.Close() })
	var mu sync.Mutex
	inGroup := false
	watching := make(chan struct{}, 1)
	go func() {
		for {
			c, err := ln.Accept()
			if err != nil {
				return
			}
			r := control.NewReader(c)
			if _, err := r.Read(); err != nil {
				_ = c.Close()
				continue
			}
			mu.Lock()
			ok := inGroup
			mu.Unlock()
			if !ok {
				_ = control.Write(c, &control.Message{Header: control.Header{Op: control.OpReply, Error: "this device is in no group", Done: true}})
				_ = c.Close()
				continue
			}
			_ = control.Write(c, &control.Message{Header: control.Header{Op: control.OpReply}})
			watching <- struct{}{}
			t.Cleanup(func() { _ = c.Close() })
			return
		}
	}()
	var asked <-chan time.Duration
	var release func()
	runWith(t, func(ctx context.Context) Config {
		cfg := Config{Socket: socket, Board: newBoard(), Logf: t.Logf}
		asked, release = waits(ctx, &cfg)
		return cfg
	})
	// A growing backoff would wait longer at each refusal; the connector
	// asks again after refusedWait each time.
	for range 6 {
		if d := <-asked; d != refusedWait {
			t.Errorf("after a refusal the connector waits %v, want %v", d, refusedWait)
		}
	}
	mu.Lock()
	inGroup = true
	mu.Unlock()
	release()
	<-watching
}

// fakeTarget pastes into a list, and refuses what says "locked".
type fakeTarget struct {
	name string
	got  chan string
}

func (f *fakeTarget) Target() string { return f.name }

func (f *fakeTarget) Inject(_ context.Context, text, method string, enter, secret bool) error {
	switch {
	case strings.Contains(text, "locked"):
		return &Refusal{Reason: "the session is locked", Why: WhyLocked}
	case strings.Contains(text, "broken"):
		return errors.New("XTEST went away")
	}
	f.got <- method + ":" + text
	return nil
}

// TestTarget runs a connector with a paste target and no clipboard, as
// the tmux helper does: it offers the target, answers each inject, and
// ignores writes.
func TestTarget(t *testing.T) {
	socket := socketPath(t)
	f := listenFake(t, socket)
	tgt := &fakeTarget{name: "tmux", got: make(chan string, 4)}
	ctx, cancel := context.WithCancel(context.Background())
	done := make(chan struct{})
	go func() { _ = Run(ctx, Config{Socket: socket, Target: tgt, Logf: t.Logf}); close(done) }()
	t.Cleanup(func() { cancel(); <-done })
	s := f.next(t)
	if s.watch.Inject != "tmux" || len(s.watch.Payload) != 0 {
		t.Errorf("the watch request: %+v %q", s.watch.Header, s.watch.Payload)
	}
	s.write(t, control.Header{Seq: 1}, "a write")
	for i, tt := range []struct {
		text, method string
		want         control.Header
	}{
		{"ls", "type", control.Header{}},
		{"locked", "paste", control.Header{Error: "the session is locked", Refused: true, Why: WhyLocked}},
		{"broken", "paste", control.Header{Error: "the tmux target could not paste", Detail: "XTEST went away"}},
	} {
		seq := uint64(i + 1)
		h := control.Header{Op: control.OpInject, Seq: seq, Method: tt.method}
		if err := control.Write(s.c, &control.Message{Header: h, Payload: []byte(tt.text)}); err != nil {
			t.Fatal(err)
		}
		m, err := s.r.Read()
		if err != nil {
			t.Fatal(err)
		}
		if m.Op != control.OpInjected || m.Seq != seq || m.Error != tt.want.Error || m.Refused != tt.want.Refused || m.Detail != tt.want.Detail || m.Why != tt.want.Why {
			t.Errorf("%s: answered %+v", tt.text, m.Header)
		}
	}
	if got := <-tgt.got; got != "type:ls" {
		t.Errorf("the target got %q", got)
	}
}

type fakeActor func(name string) error

func (f fakeActor) Run(_ context.Context, name string) error { return f(name) }

// TestActed: an action's answer says done, refused with the reason as it is,
// or failed with its cause in Detail.
func TestActed(t *testing.T) {
	act := fakeActor(func(name string) error {
		switch name {
		case actions.Sleep:
			return &actions.Refusal{Reason: "the lid is closed"}
		case actions.Reboot:
			return errors.New("osascript: exit status 1")
		}
		return nil
	})
	logf := func(string, ...any) {}
	for _, c := range []struct {
		act            Actor
		name, err, det string
		refused        bool
	}{
		{act, actions.Lock, "", "", false},
		{act, actions.Sleep, "the lid is closed", "", true},
		{act, actions.Reboot, "the session could not run reboot", "osascript: exit status 1", false},
		{nil, actions.Lock, "this session runs no presets: the service runs them", "", true},
	} {
		m := acted(context.Background(), c.act, &control.Message{Header: control.Header{Op: control.OpAct, Seq: 7, Name: c.name}}, logf)
		if m.Op != control.OpActed || m.Seq != 7 || m.Error != c.err || m.Detail != c.det || m.Refused != c.refused {
			t.Errorf("%s: %+v", c.name, m.Header)
		}
	}
}

// ctxTarget keeps the context of its last inject.
type ctxTarget struct{ ctx context.Context }

func (c *ctxTarget) Target() string { return "desktop" }

func (c *ctxTarget) Inject(ctx context.Context, text, method string, enter, secret bool) error {
	c.ctx = ctx
	return nil
}

// An inject hands its target whether the device lets it paste where
// nothing tells whether the session is locked, and the keys grant.
func TestInjectCarriesTheSwitches(t *testing.T) {
	consent(t, actions.PasteConsent{NoLockCheck: true})
	tgt := &ctxTarget{}
	for _, yes := range []bool{false, true} {
		m := &control.Message{Header: control.Header{Op: control.OpInject, Seq: 1, Method: "paste", Keys: "g", NoLockCheck: yes}, Payload: []byte("x")}
		if ans := injected(context.Background(), tgt, m, t.Logf); ans.Error != "" {
			t.Fatalf("injected: %+v", ans.Header)
		}
		if NoLockCheck(tgt.ctx) != yes || KeysGrant(tgt.ctx) != "g" {
			t.Errorf("no_lock_check %v: the target got %v, grant %q", yes, NoLockCheck(tgt.ctx), KeysGrant(tgt.ctx))
		}
	}
}

// consent sets the session user's own consent to remote paste for a test.
func consent(t *testing.T, c actions.PasteConsent) {
	t.Helper()
	dir := t.TempDir()
	data, err := json.Marshal(c)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, actions.ConsentFile), data, 0o600); err != nil {
		t.Fatal(err)
	}
	old := ownDir
	ownDir = func() (string, error) { return dir, nil }
	t.Cleanup(func() { ownDir = old })
}

// TestInjectNeedsTheUsersConsent checks that the session presses Enter,
// types a line break, or skips the lock check only when its user allowed
// it as that user, whatever the service's message says.
func TestInjectNeedsTheUsersConsent(t *testing.T) {
	tgt := &ctxTarget{}
	inject := func(method, text string, enter, noLock bool) *control.Message {
		m := &control.Message{Header: control.Header{Op: control.OpInject, Seq: 1, Method: method, Enter: enter, NoLockCheck: noLock}, Payload: []byte(text)}
		return injected(context.Background(), tgt, m, t.Logf)
	}
	consent(t, actions.PasteConsent{})
	for _, c := range []struct {
		method, text string
		enter        bool
	}{{"paste", "x", true}, {"type", "x", true}, {"type", "line\nrm -rf", false}, {"type", "line\r", false}} {
		if ans := inject(c.method, c.text, c.enter, false); !ans.Refused || !strings.Contains(ans.Error, "-enter") || ans.Why != WhyEnterOff {
			t.Errorf("%s %q enter %v without consent: %+v", c.method, c.text, c.enter, ans.Header)
		}
	}
	if ans := inject("paste", "line\n", false, false); ans.Error != "" {
		t.Errorf("a pasted line break, which presses nothing: %+v", ans.Header)
	}
	if ans := inject("paste", "x", false, true); ans.Error != "" || NoLockCheck(tgt.ctx) {
		t.Errorf("the lock check was skipped without the user's consent: %+v", ans.Header)
	}
	consent(t, actions.PasteConsent{Enter: true, NoLockCheck: true})
	if ans := inject("type", "line\n", true, true); ans.Error != "" || !NoLockCheck(tgt.ctx) {
		t.Errorf("with the user's consent: %+v", ans.Header)
	}
	// Media too.
	consent(t, actions.PasteConsent{})
	m := &control.Message{Header: control.Header{Op: control.OpInject, Seq: 7, Kind: control.KindMedia, Method: "paste", Enter: true},
		Payload: []byte("0123456789abcdef0123456789abcdef")}
	if ans := injectedMedia(t.Context(), "", &imageBoard{fakeBoard: newBoard(), images: make(chan Image, 1)}, &mediaTarget{}, nil, m, t.Logf); !ans.Refused {
		t.Errorf("media with Enter without consent: %+v", ans.Header)
	}
}
