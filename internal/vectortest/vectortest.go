// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package vectortest keeps the examples in testdata/agent: inputs of the
// session agent with the answers that the Go agent gives. The Go tests
// write and check them, and the Rust agent's tests read them, so that both
// answer alike as long as both are there. Only tests use it.
package vectortest

import (
	"bytes"
	"encoding/base64"
	"encoding/json"
	"flag"
	"os"
	"path/filepath"
	"testing"
	"unicode/utf8"
)

var update = flag.Bool("update", false, "write the examples in testdata/agent")

// Raw is bytes as the examples write them: a string where they are UTF-8,
// else {"b64": "..."}.
type Raw []byte

// MarshalJSON writes r as a string or in base64.
func (r Raw) MarshalJSON() ([]byte, error) {
	if utf8.Valid(r) {
		return encode(string(r), "")
	}
	return encode(map[string]string{"b64": base64.StdEncoding.EncodeToString(r)}, "")
}

// Raws is list as Raw, never nil.
func Raws(list []string) []Raw {
	out := make([]Raw, 0, len(list))
	for _, s := range list {
		out = append(out, Raw(s))
	}
	return out
}

// Check fails the test unless testdata/agent/name holds v, which go test
// -update writes there.
func Check(t *testing.T, name string, v any) {
	t.Helper()
	want, err := encode(v, "\t")
	if err != nil {
		t.Fatal(err)
	}
	path := filepath.Join("..", "..", "testdata", "agent", name)
	if *update {
		if err := os.WriteFile(path, want, 0o644); err != nil { //nolint:gosec // G306: a file of the repository
			t.Fatal(err)
		}
	}
	got, err := os.ReadFile(path) //nolint:gosec // G304: a name the tests give
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(got, want) {
		t.Fatalf("testdata/agent/%s is not what Go answers: run go test -run %s -update in this package, and have the Rust agent answer the same", name, t.Name())
	}
}

// encode is json.Marshal that leaves <, > and & as they are.
func encode(v any, indent string) ([]byte, error) {
	var b bytes.Buffer
	e := json.NewEncoder(&b)
	e.SetEscapeHTML(false)
	e.SetIndent("", indent)
	if err := e.Encode(v); err != nil {
		return nil, err
	}
	if indent == "" {
		return bytes.TrimSpace(b.Bytes()), nil
	}
	return b.Bytes(), nil
}
