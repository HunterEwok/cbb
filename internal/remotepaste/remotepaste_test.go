// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package remotepaste

import (
	"os"
	"path/filepath"
	"testing"
)

// The switches are off without the file, as it says with it, and an error
// when it does not read.
func TestLoad(t *testing.T) {
	dir := t.TempDir()
	if s, err := Load(dir); err != nil || s != (Settings{}) {
		t.Fatalf("a new device: %+v, %v", s, err)
	}
	file := filepath.Join(dir, settingsFile)
	if err := os.WriteFile(file, []byte(`{"on":true,"enter":true}`), 0o600); err != nil {
		t.Fatal(err)
	}
	if s, err := Load(dir); err != nil || s != (Settings{On: true, Enter: true}) {
		t.Errorf("saved: %+v, %v", s, err)
	}
	if err := os.WriteFile(file, []byte(`{`), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := Load(dir); err == nil {
		t.Error("broken settings read")
	}
	if err := os.Remove(file); err != nil {
		t.Fatal(err)
	}
	if err := os.Mkdir(file, 0o700); err != nil {
		t.Fatal(err)
	}
	if _, err := Load(dir); err == nil {
		t.Error("a folder read as the settings")
	}
}
