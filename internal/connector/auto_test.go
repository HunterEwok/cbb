// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"
)

// field is a focused field that takes a paste when takes is set.
type field struct {
	text       string
	ok, secure bool
	takes      bool
	reads      int
}

func (f *field) Focused() (string, bool, bool) {
	f.reads++
	return f.text, f.ok, f.secure
}

// ways records which way a text went in.
func ways(f *field, canType bool) (Ways, *[]string) {
	var did []string
	w := Ways{
		Paste: func() error {
			did = append(did, "paste")
			if f.takes {
				f.text += "pasted"
			}
			return nil
		},
		Field: f,
	}
	if canType {
		w.Type = func() error { did = append(did, "type"); return nil }
	}
	return w, &did
}

func TestPutIn(t *testing.T) {
	old := FieldWait
	FieldWait = 100 * time.Millisecond
	t.Cleanup(func() { FieldWait = old })
	ctx := context.Background()
	for _, c := range []struct {
		name   string
		f      field
		type_  bool
		remote bool
		text   string
		method string
		secret bool
		enter  bool
		want   string
		refuse string
	}{
		{name: "a field that takes the paste", f: field{ok: true, takes: true}, type_: true, want: "paste"},
		{name: "a field that took no paste is typed into", f: field{ok: true}, type_: true, want: "paste type"},
		{name: "a field nothing reads is pasted into", f: field{}, type_: true, want: "paste"},
		{name: "a password field is never read", f: field{ok: true, secure: true}, type_: true, want: "paste"},
		{name: "a secret is never read", f: field{ok: true}, type_: true, secret: true, want: "paste"},
		{name: "typing asked for", f: field{ok: true, takes: true}, type_: true, method: "type", want: "type"},
		{name: "a remote screen is typed into at once", f: field{ok: true, takes: true}, type_: true, remote: true, want: "type"},
		{name: "a long text a remote screen gets pasted", f: field{ok: true, takes: true}, type_: true, remote: true, text: strings.Repeat("x", MaxTypedFallback+1), want: "paste"},
		{name: "a long text is not typed", f: field{ok: true}, type_: true, text: strings.Repeat("x", MaxTypedFallback+1), want: "paste", refuse: "too long"},
		{name: "a desktop that does not type", f: field{ok: true}, want: "paste", refuse: "does not type"},
		{name: "lines are not typed without Enter", f: field{ok: true}, type_: true, text: "a\nb", want: "paste", refuse: "press Enter"},
		{name: "lines are typed where Enter is allowed", f: field{ok: true}, type_: true, text: "a\nb", enter: true, want: "paste type"},
		{name: "lines a remote screen gets pasted without Enter", f: field{ok: true, takes: true}, type_: true, remote: true, text: "a\nb", want: "paste"},
	} {
		t.Run(c.name, func(t *testing.T) {
			f := c.f
			w, did := ways(&f, c.type_)
			w.Remote = func() bool { return c.remote }
			text, method := c.text, c.method
			if text == "" {
				text = "hi"
			}
			if method == "" {
				method = "paste"
			}
			err := PutIn(WithEnterAllowed(ctx, c.enter), w, text, method, c.secret)
			if got := strings.Join(*did, " "); got != c.want {
				t.Errorf("went in by %q, want %q", got, c.want)
			}
			var r *Refusal
			switch {
			case c.refuse == "" && err != nil:
				t.Errorf("err %v", err)
			case c.refuse != "" && (!errors.As(err, &r) || !strings.Contains(r.Reason, c.refuse)):
				t.Errorf("err %v, want a refusal with %q", err, c.refuse)
			}
			if (c.secret || c.f.secure) && f.reads > 1 {
				t.Errorf("read the field %d times", f.reads)
			}
		})
	}
}

// A secret whose paste failed is typed; one the desktop refused is not.
func TestPutInSecretTypedWhenThePasteFails(t *testing.T) {
	var did []string
	w := Ways{
		Paste: func() error { did = append(did, "paste"); return errors.New("no clipboard") },
		Type:  func() error { did = append(did, "type"); return nil },
	}
	if err := PutIn(context.Background(), w, "s", "paste", true); err != nil || strings.Join(did, " ") != "paste type" {
		t.Errorf("err %v, did %v", err, did)
	}
	did = nil
	w.Paste = func() error { did = append(did, "paste"); return &Refusal{Reason: "locked"} }
	if err := PutIn(context.Background(), w, "s", "paste", true); err == nil || strings.Join(did, " ") != "paste" {
		t.Errorf("err %v, did %v", err, did)
	}
}

func TestRemoteApp(t *testing.T) {
	for name, want := range map[string]bool{
		`C:\Windows\System32\mstsc.exe`: true,
		"VirtualBoxVM":                  true,
		"org.remmina.Remmina":           true,
		"/usr/bin/remote-viewer":        true,
		`C:\Windows\notepad.exe`:        false,
		"firefox":                       false,
	} {
		if got := RemoteApp(name); got != want {
			t.Errorf("RemoteApp(%q) = %v", name, got)
		}
	}
}
