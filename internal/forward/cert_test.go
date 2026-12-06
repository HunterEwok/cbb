// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package forward

import (
	"encoding/pem"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// TestLoadCertRefuses checks that the forwarder's key file is never made
// over what it cannot read: a folder in its place, a file where its
// folder goes, or a file that holds no key are errors, and a broken file
// is named.
func TestLoadCertRefuses(t *testing.T) {
	dir := t.TempDir()
	if _, err := LoadCert(dir); err == nil {
		t.Error("a folder as the key file loads")
	}
	file := filepath.Join(dir, "file")
	if err := os.WriteFile(file, []byte("x"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadCert(filepath.Join(file, "key.pem")); err == nil {
		t.Error("a key file under a file is made")
	}
	if _, err := LoadCert(file); err == nil || !strings.HasPrefix(err.Error(), file+": ") {
		t.Errorf("a file with no key: %v", err)
	}
}

// TestLoadXHTTPPathRefuses checks that the XHTTP path is read only from a
// key file that exists, and that a path in it which is no XHTTP path is
// an error naming the file, never replaced.
func TestLoadXHTTPPathRefuses(t *testing.T) {
	dir := t.TempDir()
	if _, err := LoadXHTTPPath(filepath.Join(dir, "missing.pem")); err == nil {
		t.Error("a missing key file gets a path")
	}
	file := filepath.Join(dir, "key.pem")
	bad := pem.EncodeToMemory(&pem.Block{Type: xhttpBlock, Bytes: []byte("no/path")})
	if err := os.WriteFile(file, bad, 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := LoadXHTTPPath(file); err == nil || !strings.HasPrefix(err.Error(), file+": ") {
		t.Errorf("a broken path: %v", err)
	}
	if b, _ := os.ReadFile(file); string(b) != string(bad) {
		t.Error("the file with the broken path changed")
	}
}
