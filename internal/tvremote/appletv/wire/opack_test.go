// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package wire

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"
)

// TestOPACKUnpackForms reads every form of OPACK pyatv documents for the
// Companion protocol, also the ones Pack never writes: the absolute time,
// the narrow integers and the 32-bit float, the wider length fields, the
// references with an index after the tag, and maps ended by 0x03.
func TestOPACKUnpackForms(t *testing.T) {
	uuid := UUID{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15}
	for _, c := range []struct {
		name string
		in   string
		want any
	}{
		{"a UUID", "\x05" + string(uuid[:]), uuid},
		{"an absolute time, as its integer", "\x06\x01\x00\x00\x00\x00\x00\x00\x00", int64(1)},
		{"an 8-bit integer", "\x30\x28", int64(0x28)},
		{"a 16-bit integer", "\x31\x34\x12", int64(0x1234)},
		{"a 32-bit integer", "\x32\x78\x56\x34\x12", int64(0x12345678)},
		{"a 32-bit float", "\x35\x00\x00\xc0\x3f", 1.5},
		{"a 64-bit float", "\x36\x00\x00\x00\x00\x00\x00\x04\x40", 2.5},
		{"an empty string", "\x40", ""},
		{"a string with a 3-byte length", "\x63\x03\x00\x00abc", "abc"},
		{"a string with a 4-byte length", "\x64\x03\x00\x00\x00abc", "abc"},
		{"empty bytes", "\x70", []byte{}},
		{"bytes with a 2-byte length", "\x92\x02\x00ab", []byte("ab")},
		{"bytes with an 8-byte length", "\x94\x02\x00\x00\x00\x00\x00\x00\x00ab", []byte("ab")},
		{"a reference with a 1-byte index", "\xd2\x41a\xc1\x00", []any{"a", "a"}},
		{"a reference with a 4-byte index", "\xd2\x41a\xc4\x00\x00\x00\x00", []any{"a", "a"}},
		{"a map ended by 0x03", "\xef\x41a\x09\x41b\x0a\x03", map[string]any{"a": int64(1), "b": int64(2)}},
		{"a map in an array", "\xd1\xe1\x41k\x01", []any{map[string]any{"k": true}}},
	} {
		got, err := Unpack([]byte(c.in))
		if err != nil || !reflect.DeepEqual(got, c.want) {
			t.Errorf("%s: %#v, %v; want %#v", c.name, got, err, c.want)
		}
	}

	for _, c := range []struct{ name, in string }{
		{"a UUID cut short", "\x05\x00\x01"},
		{"an absolute time cut short", "\x06\x00"},
		{"a 16-bit integer cut short", "\x31\x00"},
		{"a 32-bit float cut short", "\x35\x00\x00"},
		{"a 64-bit float cut short", "\x36\x00"},
		{"a length cut short", "\x62\x05"},
		{"a reference's index cut short", "\xd2\x41a\xc2\x00"},
		{"a reference to an object not read yet", "\xd1\xc1\x05"},
		{"a map whose key is a number", "\xe1\x08\x41a"},
		{"a map cut short after its key", "\xe1\x41a"},
		{"a map ended by 0x03 without it", "\xef\x41a\x09"},
		{"an array ended by 0x03 holding a bad value", "\xdf\x7f\x03"},
		{"bytes after the value", "\x01\x01"},
	} {
		if _, err := Unpack([]byte(c.in)); !errors.Is(err, ErrOPACK) {
			t.Errorf("%s: %v, want ErrOPACK", c.name, err)
		}
	}
}

// TestOPACKPackForms packs the types the package documents and refuses
// the rest: negative integers, other Go types and nesting past the bound.
func TestOPACKPackForms(t *testing.T) {
	for _, c := range []struct {
		v    any
		want string
	}{
		{int64(5), "\x0d"},
		{uint32(0x100), "\x31\x00\x01"},
		{uint64(7), "\x0f"},
		{uint64(math.MaxUint64), "\x33\xff\xff\xff\xff\xff\xff\xff\xff"},
		{UUID{15: 1}, "\x05" + strings.Repeat("\x00", 15) + "\x01"},
		{strings.Repeat("a", 0x10000), "\x64\x00\x00\x01\x00" + strings.Repeat("a", 0x10000)},
		{[]byte(strings.Repeat("a", 256)), "\x92\x00\x01" + strings.Repeat("a", 256)},
	} {
		got, err := Pack(c.v)
		if err != nil || string(got) != c.want {
			t.Errorf("Pack(%T) = %.20x, %v; want %.20x", c.v, got, err, c.want)
		}
	}
	m := map[string]any{}
	for i := range 15 {
		m[string(rune('a'+i))] = int64(i)
	}
	if b, err := Pack(m); err != nil || b[0] != 0xef || b[len(b)-1] != 0x03 {
		t.Errorf("a map of 15: %x, %v", b, err)
	} else if got, err := Unpack(b); err != nil || !reflect.DeepEqual(got, m) {
		t.Errorf("a map of 15 back: %v, %v", got, err)
	}

	var deep any = int64(1)
	for range maxDepth + 2 {
		deep = []any{deep}
	}
	for _, v := range []any{-1, int64(-1), int8(1), struct{}{}, map[int]any{}, []any{-1}, map[string]any{"a": -1}, deep} {
		if _, err := Pack(v); err == nil {
			t.Errorf("Pack(%#v) packed", v)
		}
	}
}
