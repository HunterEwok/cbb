// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux || freebsd

package desktop

import (
	"os"
	"slices"
	"testing"
	"time"

	"github.com/jezek/xgb"
	"github.com/jezek/xgb/xproto"
)

// requestor is another X client asking for the clipboard as the ICCCM
// (section 2.2) has a requestor do: ConvertSelection names a target and a
// property on its window, and the owner's SelectionNotify says where the
// value went, or None when the owner refused the target.
type requestor struct {
	t   *testing.T
	x   *xgb.Conn
	win xproto.Window
}

func newRequestor(t *testing.T) *requestor {
	t.Helper()
	x, err := xgb.NewConn()
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(x.Close)
	win, err := xproto.NewWindowId(x)
	if err != nil {
		t.Fatal(err)
	}
	root := xproto.Setup(x).DefaultScreen(x).Root
	if err := xproto.CreateWindowChecked(x, 0, win, root, 0, 0, 1, 1, 0, xproto.WindowClassInputOnly, 0, 0, nil).Check(); err != nil {
		t.Fatal(err)
	}
	return &requestor{t: t, x: x, win: win}
}

func (r *requestor) atom(name string) xproto.Atom {
	r.t.Helper()
	a, err := xproto.InternAtom(r.x, false, uint16(len(name)), name).Reply() //nolint:gosec // G115: short atom names
	if err != nil {
		r.t.Fatal(err)
	}
	return a.Atom
}

// convert asks for target into prop (AtomNone: an obsolete client) and
// returns the property the owner named and its value and type.
func (r *requestor) convert(target string, prop xproto.Atom) (xproto.Atom, []byte, xproto.Atom) {
	r.t.Helper()
	xproto.ConvertSelection(r.x, r.win, r.atom("CLIPBOARD"), r.atom(target), prop, xproto.TimeCurrentTime)
	deadline := time.After(10 * time.Second)
	events := make(chan xgb.Event, 1)
	go func() {
		for {
			ev, err := r.x.WaitForEvent()
			if ev == nil && err == nil {
				return
			}
			if n, ok := ev.(xproto.SelectionNotifyEvent); ok {
				events <- n
				return
			}
		}
	}()
	var n xproto.SelectionNotifyEvent
	select {
	case ev := <-events:
		n = ev.(xproto.SelectionNotifyEvent)
	case <-deadline:
		r.t.Fatalf("no SelectionNotify for %s", target)
	}
	if n.Property == xproto.AtomNone {
		return xproto.AtomNone, nil, xproto.AtomNone
	}
	p, err := xproto.GetProperty(r.x, true, r.win, n.Property, xproto.GetPropertyTypeAny, 0, 1<<20).Reply()
	if err != nil {
		r.t.Fatal(err)
	}
	return n.Property, p.Value, p.Type
}

// TestX11ServesRequestors answers other programs' requests for a copy cbb
// wrote: TEXT is answered in UTF8_STRING, an obsolete client that names no
// property gets the value in the property named by its target, a target
// the copy does not have is refused, and a secret copy carries KDE's
// password manager hint, "secret", among its TARGETS and as its value.
func TestX11ServesRequestors(t *testing.T) {
	if os.Getenv("CBB_TEST_X11") == "" {
		t.Skip("set CBB_TEST_X11 with an X server in DISPLAY")
	}
	b, err := OpenX11(t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = b.Close() }()
	if err := b.Write("hello", true); err != nil {
		t.Fatal(err)
	}
	r := newRequestor(t)
	mine := r.atom("cbb_test_selection")
	if p, v, typ := r.convert("TEXT", mine); p != mine || string(v) != "hello" || typ != r.atom("UTF8_STRING") {
		t.Errorf("TEXT: property %d, %q, type %d", p, v, typ)
	}
	if p, v, _ := r.convert("UTF8_STRING", xproto.AtomNone); p != r.atom("UTF8_STRING") || string(v) != "hello" {
		t.Errorf("an obsolete client: property %d, %q", p, v)
	}
	if p, _, _ := r.convert("image/png", mine); p != xproto.AtomNone {
		t.Errorf("a target the copy does not have: property %d", p)
	}
	if _, v, _ := r.convert(secretType, mine); string(v) != "secret" {
		t.Errorf("the password manager hint: %q", v)
	}
	_, v, typ := r.convert("TARGETS", mine)
	if typ != r.atom("ATOM") {
		t.Fatalf("TARGETS of type %d", typ)
	}
	var targets []xproto.Atom
	for i := 0; i+4 <= len(v); i += 4 {
		targets = append(targets, xproto.Atom(xgb.Get32(v[i:])))
	}
	for _, name := range []string{"TARGETS", "TIMESTAMP", "UTF8_STRING", "TEXT", secretType} {
		if !slices.Contains(targets, r.atom(name)) {
			t.Errorf("TARGETS lacks %s", name)
		}
	}
}
