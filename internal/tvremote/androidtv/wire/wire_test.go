// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package wire

import (
	"bufio"
	"bytes"
	"testing"

	"google.golang.org/protobuf/encoding/protowire"
)

// A message goes behind its length, and one whose length is no number, is
// more than a TV sends, or is not all there does not read.
func TestReadWrite(t *testing.T) {
	var b bytes.Buffer
	if err := Write(&b, []byte("hello")); err != nil {
		t.Fatal(err)
	}
	if got, err := Read(bufio.NewReader(&b)); err != nil || string(got) != "hello" {
		t.Errorf("read %q, %v", got, err)
	}
	for name, m := range map[string][]byte{
		"nothing":                  nil,
		"a length that never ends": bytes.Repeat([]byte{0x80}, 11),
		"too long":                 protowire.AppendVarint(nil, maxMessage+1),
		"cut short":                {5, 'h'},
	} {
		if got, err := Read(bufio.NewReader(bytes.NewReader(m))); err == nil {
			t.Errorf("%s read as %q", name, got)
		}
	}
}

// Fields of a kind the remote never uses are passed over; what is missing
// is zero; a message that breaks off in a field does not parse, also inside
// another one.
func TestParse(t *testing.T) {
	inner := protowire.AppendVarint(protowire.AppendTag(nil, 1, protowire.VarintType), 7)
	m := protowire.AppendFixed32(protowire.AppendTag(nil, 3, protowire.Fixed32Type), 9)
	m = protowire.AppendBytes(protowire.AppendTag(m, 2, protowire.BytesType), inner)
	got, err := Parse(m)
	if err != nil {
		t.Fatal(err)
	}
	if !got.Has(2) || got.Has(4) || got.Int(4) != 0 || got.Str(4) != "" {
		t.Errorf("the fields: %+v", got)
	}
	if sub, err := got.Sub(2); err != nil || sub.Int(1) != 7 {
		t.Errorf("the message inside: %+v, %v", sub, err)
	}
	if sub, err := got.Sub(4); err != nil || sub == nil || len(sub) != 0 {
		t.Errorf("a missing message: %+v, %v", sub, err)
	}
	for name, m := range map[string][]byte{
		"a broken tag":       {0x80},
		"a number cut short": protowire.AppendTag(nil, 1, protowire.VarintType),
		"a string cut short": append(protowire.AppendTag(nil, 1, protowire.BytesType), 9),
		"another cut short":  append(protowire.AppendTag(nil, 1, protowire.Fixed64Type), 9),
	} {
		if got, err := Parse(m); err == nil {
			t.Errorf("%s parsed as %+v", name, got)
		}
	}
}
