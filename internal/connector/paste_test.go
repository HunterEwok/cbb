// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package connector

import (
	"errors"
	"testing"
)

// pasteBoard is a clipboard for PasteThrough whose writes may fail.
type pasteBoard struct {
	*fakeBoard
	refuse map[string]bool // the texts it does not take
	clear  error
}

func (b *pasteBoard) Write(text string, secret bool) error {
	if b.refuse[text] {
		return errors.New("the clipboard is locked")
	}
	return b.fakeBoard.Write(text, secret)
}

func (b *pasteBoard) ClearIfUnchanged() error {
	_ = b.fakeBoard.ClearIfUnchanged()
	return b.clear
}

func (b *pasteBoard) Holds(text string) bool {
	it, has, _ := b.Current()
	return has && it.Text == text
}

// A paste gives the clipboard back what it held, or nothing, and leaves
// alone what the user copied meanwhile; the first failure is the answer.
func TestPasteThrough(t *testing.T) {
	keys, locked := errors.New("the keys failed"), errors.New("no clipboard")
	for _, c := range []struct {
		name   string
		held   string
		copied string // while the keys are pressed
		refuse string
		press  error
		clear  error
		want   string // the clipboard afterwards
		fails  bool
	}{
		{name: "given back", held: "old", want: "old"},
		{name: "was empty"},
		{name: "copied meanwhile", held: "old", copied: "new", want: "new"},
		{name: "takes no text", held: "old", refuse: "paste", want: "old", fails: true},
		{name: "does not take the old text back", held: "old", refuse: "old", want: "paste", fails: true},
		{name: "does not clear", clear: locked, fails: true},
		{name: "the keys fail", held: "old", press: keys, want: "old", fails: true},
	} {
		t.Run(c.name, func(t *testing.T) {
			t.Parallel()
			b := &pasteBoard{fakeBoard: newBoard(), refuse: map[string]bool{c.refuse: c.refuse != ""}, clear: c.clear}
			b.item, b.has = Item{Text: c.held}, c.held != ""
			err := PasteThrough(b, "paste", true, func() error {
				if !b.Holds("paste") {
					t.Error("the keys were pressed before the text was there")
				}
				if c.copied != "" {
					_ = b.Write(c.copied, false)
				}
				return c.press
			})
			if (err != nil) != c.fails || (c.press != nil && !errors.Is(err, c.press)) {
				t.Errorf("the paste gave %v", err)
			}
			if it, _, _ := b.Current(); it.Text != c.want {
				t.Errorf("the clipboard holds %q, want %q", it.Text, c.want)
			}
		})
	}
}
