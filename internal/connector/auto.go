// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"context"
	"errors"
	"strings"
	"time"
)

// MaxTypedFallback is the most a paste that did not go in is typed out,
// key by key, instead (docs/design.md, "Remote paste").
const MaxTypedFallback = 4 << 10

// FieldWait is how long, after the paste keys and the clipboard's
// RestoreAfter, the focused field has to show the pasted text before it
// counts as one that took no paste.
var FieldWait = 700 * time.Millisecond

// fieldPoll is how often the focused field is read meanwhile.
const fieldPoll = 50 * time.Millisecond

// A Field reads the text field that has the keyboard's focus, where the
// system lets a program read it (UI Automation, Accessibility, AT-SPI).
type Field interface {
	// Focused returns the focused field's text; ok is false where no
	// field has the focus or it cannot be read, and secure is true for a
	// password field, whose text is never read.
	Focused() (text string, ok, secure bool)
}

// Ways are how a desktop target puts a text in: Paste through the
// clipboard and the paste keys; Type key by key, nil where the desktop
// cannot; Field reads the focused field, nil where nothing can; Remote
// reports whether the window with the focus shows another computer's
// screen or a virtual machine, where a paste reaches only that window's
// own clipboard and typed keys reach the field.
type Ways struct {
	Paste  func() error
	Type   func() error
	Field  Field
	Remote func() bool
}

// PutIn puts text where the focus is, as the computer itself chooses
// (docs/design.md, "Remote paste"): method "type" types it; "paste"
// types it at once into a remote screen or a virtual machine, else
// pastes it, then reads the focused field where it can, and types the
// text, up to MaxTypedFallback, into a field that did not change. A
// secret, and a password field, are never read: they are pasted, and
// typed only when the paste fails. Never both ways: a text that went in
// would go in twice, and typed lines would run in a terminal.
func PutIn(ctx context.Context, w Ways, text, method string, secret bool) error {
	if method == "type" {
		if w.Type == nil {
			return &Refusal{Reason: "this desktop pastes but does not type key by key; send it as a paste"}
		}
		return w.Type()
	}
	// Typed lines press Return, which runs them in a terminal: a paste
	// with lines is typed out only where the session's user allowed Enter.
	lines := strings.ContainsAny(text, "\r\n") && !EnterAllowed(ctx)
	typable := w.Type != nil && len(text) <= MaxTypedFallback && !lines
	if typable && w.Remote != nil && w.Remote() {
		return w.Type()
	}
	var before string
	read := false
	if w.Field != nil && !secret {
		var ok, secure bool
		before, ok, secure = w.Field.Focused()
		read = ok && !secure
	}
	if err := w.Paste(); err != nil {
		if secret && typable {
			if r := (*Refusal)(nil); !errors.As(err, &r) {
				return w.Type()
			}
		}
		return err
	}
	if !read || changed(ctx, w.Field, before) {
		return nil
	}
	switch {
	case w.Type == nil:
		return &Refusal{Reason: "the field with the focus did not take the paste, and this desktop does not type key by key"}
	case lines:
		return &Refusal{Reason: "the field with the focus did not take the paste, and typing these lines would press Enter, which this session's user did not allow", Why: WhyEnterOff}
	case !typable:
		return &Refusal{Reason: "the field with the focus did not take the paste, and the text is too long to type key by key (at most 4 KB)"}
	}
	return w.Type()
}

// changed reports whether the focused field's text differs from before
// within FieldWait, or can no longer be read (the focus moved, or the
// field went), which counts as a paste that went in.
func changed(ctx context.Context, f Field, before string) bool {
	until := time.Now().Add(FieldWait)
	for {
		now, ok, secure := f.Focused()
		if !ok || secure || now != before {
			return true
		}
		if time.Now().After(until) {
			return false
		}
		select {
		case <-ctx.Done():
			return true
		case <-time.After(fieldPoll):
		}
	}
}
