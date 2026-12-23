// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package wire

import (
	"encoding/binary"
	"errors"
	"reflect"
	"strings"
	"testing"
)

// bplist lays objects out as a binary property list does (Apple's
// CFBinaryPList.c): the header, the objects, a table of one-byte offsets
// and the trailer with one-byte references and top as the top object.
func bplist(top uint64, objs ...[]byte) []byte {
	b := []byte("bplist00")
	var offsets []byte
	at, n := uint64(8), uint64(0) // counted, so no size needs converting
	for _, o := range objs {
		offsets = append(offsets, binary.BigEndian.AppendUint64(nil, at)[7])
		b = append(b, o...)
		for range o {
			at++
		}
		n++
	}
	b = append(b, offsets...)
	t := make([]byte, 32)
	t[6], t[7] = 1, 1
	binary.BigEndian.PutUint64(t[8:], n)
	binary.BigEndian.PutUint64(t[16:], top)
	binary.BigEndian.PutUint64(t[24:], at)
	return append(b, t...)
}

// TestPlistForms: the forms of the format beside the ones the encoder
// writes: a 32-bit real, a count after the marker, and UIDs of 4 and 8
// bytes, which the encoder writes in the fewest bytes.
func TestPlistForms(t *testing.T) {
	got, err := DecodePlist(bplist(0, []byte{0x22, 0x3F, 0xC0, 0, 0}))
	if err != nil || got != 1.5 {
		t.Errorf("a 32-bit real: %v, %v", got, err)
	}
	long := strings.Repeat("a", 16)
	got, err = DecodePlist(bplist(0, append([]byte{0x5F, 0x10, 16}, long...)))
	if err != nil || got != long {
		t.Errorf("a count after the marker: %v, %v", got, err)
	}
	for _, u := range []UID{70000, 1 << 40} {
		b, err := EncodePlist(map[string]any{"u": u})
		if err != nil {
			t.Fatal(err)
		}
		if got, err := DecodePlist(b); err != nil || !reflect.DeepEqual(got, map[string]any{"u": u}) {
			t.Errorf("UID %d: %v, %v", u, got, err)
		}
	}
	got, err = DecodePlist(bplist(0, []byte{0xA2, 1, 2}, []byte{0x08}, []byte{0x09}))
	if err != nil || !reflect.DeepEqual(got, []any{false, true}) {
		t.Errorf("false and true: %v, %v", got, err)
	}
	if b, err := EncodePlist(int64(300)); err != nil {
		t.Error(err)
	} else if got, err := DecodePlist(b); err != nil || got != int64(300) {
		t.Errorf("an int64: %v, %v", got, err)
	}
	got, err = DecodePlist(bplist(0, []byte{0x41, 7}))
	if err != nil || !reflect.DeepEqual(got, []byte{7}) {
		t.Errorf("data: %v, %v", got, err)
	}
}

// TestPlistRefused: a list that breaks the format or the reader's bounds
// is refused as a broken property list, never read in part.
func TestPlistRefused(t *testing.T) {
	deep := []byte{0xA1, 0x00} // an array that holds itself
	// Five arrays each holding the next twelve times: a list of a few bytes
	// that reaches its last object 12^5 times.
	var wide [][]byte
	for i := range 5 {
		a := []byte{0xAC}
		for range 12 {
			a = append(a, byte(i+1))
		}
		wide = append(wide, a)
	}
	wide = append(wide, []byte{0x08})
	for name, b := range map[string][]byte{
		"a key that is no string":     bplist(0, []byte{0xD1, 1, 1}, []byte{0x10, 1}),
		"an unknown marker":           bplist(0, []byte{0x70}),
		"an integer of 16 bytes":      bplist(0, []byte{0x14, 0}),
		"a real of 2 bytes":           bplist(0, []byte{0x21, 0, 0}),
		"a bad count":                 bplist(0, []byte{0x5F, 0x20, 1}),
		"a count past the end":        bplist(0, []byte{0x5F, 0x10, 200}),
		"a string cut short":          bplist(0, []byte{0x55, 'a', 'b'}),
		"a 32-bit real cut short":     bplist(0, []byte{0x22, 0}),
		"a reference past the table":  bplist(0, []byte{0xA1, 5}),
		"nested deeper than the list": bplist(0, deep),
		"an array value refused":      bplist(0, []byte{0xA1, 1}, []byte{0x70}),
		"a dictionary value refused":  bplist(0, []byte{0xD1, 1, 2}, []byte{0x51, 'k'}, []byte{0x70}),
		"too many entries":            bplist(0, []byte{0xAF, 0x10, 9}),
		"a count cut short":           bplist(0, []byte{0x5F}),
		"a UID cut short":             bplist(0, []byte{0x83, 1}),
		"an integer cut short":        bplist(0, []byte{0x13, 0}),
		"a 64-bit real cut short":     bplist(0, []byte{0x23, 0}),
		"an array cut short":          bplist(0, []byte{0xA2, 0}),
		"a dictionary key refused":    bplist(0, []byte{0xD1, 1, 2}, []byte{0x70}, []byte{0x08}),
		"a count's bytes cut short":   bplist(0, []byte{0x5F, 0x13, 0}),
		"reaching too many objects":   bplist(0, wide...),
	} {
		if got, err := DecodePlist(b); !errors.Is(err, ErrPlist) {
			t.Errorf("%s: %v, %v", name, got, err)
		}
	}
}

// TestPlistEncodeRefused: what a property list cannot hold, a negative
// integer, another type or a list nested too deep, is refused.
func TestPlistEncodeRefused(t *testing.T) {
	var nested any = "x"
	for range maxDepth + 1 {
		nested = []any{nested}
	}
	for name, v := range map[string]any{
		"a negative int":            -1,
		"a negative int64":          int64(-1),
		"a channel":                 make(chan int),
		"in an array":               []any{make(chan int)},
		"a dictionary value":        map[string]any{"k": make(chan int)},
		"nested deeper than it may": nested,
	} {
		if _, err := EncodePlist(v); err == nil {
			t.Errorf("%s: encoded", name)
		}
	}
}
