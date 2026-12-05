// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package strict

import (
	"strings"
	"testing"
)

// TestEveryPrefixRefused cuts a valid signed body at every byte: no prefix
// is a whole object, so Check, CheckCanonical and Canonicalize refuse each
// one (RFC 8259: an object ends with its closing brace).
func TestEveryPrefixRefused(t *testing.T) {
	body := `{"a":[1,-2,true,false,{"b":"\u0001\"\\x` + "\U0001F600" + `"}],"c":"","d":{}}`
	if err := CheckCanonical([]byte(body)); err != nil {
		t.Fatalf("the whole body: %v", err)
	}
	for i := range len(body) {
		p := []byte(body[:i])
		if Check(p) == nil {
			t.Errorf("Check took %q", p)
		}
		if CheckCanonical(p) == nil {
			t.Errorf("CheckCanonical took %q", p)
		}
		if _, err := Canonicalize(p); err == nil {
			t.Errorf("Canonicalize took %q", p)
		}
	}
}

// TestCheckRefusesForms: what RFC 8259 does not allow, and what the strict
// form of signed bodies leaves out (docs/protocol.md, Conventions).
func TestCheckRefusesForms(t *testing.T) {
	for _, in := range []string{
		`{"a"}`,
		`{"a":1 x}`,
		`{"a":[1 x]}`,
		`{"a":"\ud800"}`,
		`{"a":"\udc00x"}`,
		`{"a":nul}`,
		`{"a":trux}`,
		`{"a":"\u12"}`,
	} {
		if err := Check([]byte(in)); err == nil {
			t.Errorf("Check took %q", in)
		}
		if _, err := Canonicalize([]byte(in)); err == nil {
			t.Errorf("Canonicalize took %q", in)
		}
	}
	// Whitespace inside an array is no canonical form.
	if err := CheckCanonical([]byte(`{"a":[1, 2]}`)); err == nil || !strings.Contains(err.Error(), "canonical") {
		t.Errorf("whitespace in an array: %v", err)
	}
	if got := EncodeBase64([]byte{0xfb, 0xff}); got != "+/8=" {
		t.Errorf("EncodeBase64 = %q, want standard base64 with padding", got)
	}
}
