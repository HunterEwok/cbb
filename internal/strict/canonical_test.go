// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package strict

import (
	"bytes"
	"strings"
	"testing"
)

func TestCanonical(t *testing.T) {
	for _, tc := range []struct {
		in, want string
	}{
		{`{}`, `{}`},
		{`{"b":1,"a":2}`, `{"a":2,"b":1}`},
		{` { "a" : [ 1 , true , false , "x" ] } `, `{"a":[1,true,false,"x"]}`},
		{`{"a":"\/\b\f\n\r\t"}`, `{"a":"/\u0008\u000c\u000a\u000d\u0009"}`},
		{`{"a":"\u00e9\u20ac\ud83d\ude00"}`, "{\"a\":\"é€\U0001F600\"}"},
		{`{"a":"\u001F\"\\"}`, `{"a":"\u001f\"\\"}`},
		{`{"a":{"z":0,"y":-1},"_":"","0":1}`, `{"0":1,"_":"","a":{"y":-1,"z":0}}`},
		{`{"ab":1,"a":2,"b":3}`, `{"a":2,"ab":1,"b":3}`},
		{`{"a":[{"c":1,"b":2},[]]}`, `{"a":[{"b":2,"c":1},[]]}`},
	} {
		if err := CheckCanonical([]byte(tc.want)); err != nil {
			t.Errorf("%s: the canonical form %s is refused: %v", tc.in, tc.want, err)
		}
		if same := tc.in == tc.want; same != (CheckCanonical([]byte(tc.in)) == nil) {
			t.Errorf("%s: CheckCanonical says %v, want %v", tc.in, !same, same)
		}
	}
}

func TestCheckCanonicalRefuses(t *testing.T) {
	for _, in := range []string{
		`{"b":1,"a":2}`,
		`{"a":1,"a":2}`,
		`{ "a":1}`,
		`{"a" :1}`,
		`{"a": 1}`,
		`{"a":1 }`,
		`{"a":[1, 2]}`,
		`{"a":"\/"}`,
		`{"a":"\n"}`,
		`{"a":"\u0041"}`,
		`{"a":"\u001F"}`,
		`{"a":"\u00e9"}`,
		`{"a":"\ud83d\ude00"}`,
		"{\"a\":1}\n",
		`{"a":null}`,
		`{"a":1.0}`,
	} {
		if err := CheckCanonical([]byte(in)); err == nil {
			t.Errorf("%s is taken", in)
		}
	}
}

// FuzzCanonical checks that CheckCanonical takes no body that Check refuses,
// and none with whitespace added to it.
func FuzzCanonical(f *testing.F) {
	for _, s := range []string{`{}`, `{"b":1,"a":[2,"\n"]}`, `{"a":"\u00e9\ud83d\ude00"}`, `{"a":{"b":false,"c":true}}`} {
		f.Add([]byte(s))
	}
	f.Fuzz(func(t *testing.T, b []byte) {
		if CheckCanonical(b) != nil {
			return
		}
		if err := Check(b); err != nil {
			t.Fatalf("CheckCanonical takes %q, which Check refuses: %v", b, err)
		}
		for _, wider := range [][]byte{append([]byte("{ "), b[1:]...), append(bytes.Clone(b), '\n')} {
			if CheckCanonical(wider) == nil {
				t.Fatalf("CheckCanonical takes %q", wider)
			}
		}
	})
}

// TestCheckCanonicalSaysWhy: each refusal names what the canonical form
// writes otherwise (docs/protocol.md, Conventions, "Signed bodies").
func TestCheckCanonicalSaysWhy(t *testing.T) {
	for in, want := range map[string]string{
		`{"a":[1 ,2]}`:        "whitespace in an array",
		`{"a":[1, 2]}`:        "where a value starts",
		`{"a":1 ,"b":2}`:      "whitespace in an object",
		`{"b":1,"a":2}`:       "the member a is out of order",
		`{"a":"\/"}`:          "an escape the canonical form writes otherwise",
		`{"a":"\u001F"}`:      "an escape the canonical form writes otherwise",
		`{"a":1} `:            "more after its object",
		`{"a":{"c":1,"b":2}}`: "the member b is out of order",
	} {
		err := CheckCanonical([]byte(in))
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%s: %v, want %q", in, err, want)
		}
	}
}

// TestCanonicalWalkerEndsEarly: the walker after Check never reads past
// the end of what it is given, even of a body Check would refuse as cut
// short; it says the body ends early.
func TestCanonicalWalkerEndsEarly(t *testing.T) {
	for _, in := range []string{``, `{"a":`, `{"a":1`, `[1`, `[1,`, `"ab`, `"a\`, `"a\u00`, `{"a"`} {
		c := canonChecker{b: []byte(in)}
		err := c.value()
		if err == nil || !strings.Contains(err.Error(), "ends early") && !strings.Contains(err.Error(), "after a member name") {
			t.Errorf("%q: %v", in, err)
		}
	}
}
