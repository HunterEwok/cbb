// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"bytes"
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/tpmkey/tpmtest"
)

// why returns the first reason the service gives for not syncing.
func (s *testService) why(t *testing.T) control.WhyReason {
	t.Helper()
	st := s.status(t)
	if len(st.Why) == 0 {
		t.Fatal("the service gives no reason")
	}
	return st.Why[0]
}

// TestGroupInTheTPM: the key of a group's records is sealed by the TPM, a
// restart goes on in the group, and the state folder on another computer
// opens nothing, says that the key is lost and is left as it is.
func TestGroupInTheTPM(t *testing.T) {
	tpmtest.Start(t)
	s := startInGroup(t, "pi")
	before := s.status(t)
	if before.KeysIn != "tpm" || before.Group == "" || before.Device == "" {
		t.Fatalf("the service with a TPM: keys in %q, group %q, device %q", before.KeysIn, before.Group, before.Device)
	}
	s = restartService(t, s)
	if st := s.status(t); st.Device != before.Device || st.Group != before.Group {
		t.Errorf("after a restart it is %s in %s, before %s in %s", st.Device, st.Group, before.Device, before.Group)
	}
	s.stop()

	// Another computer has another TPM.
	tpmtest.Start(t)
	s = restartService(t, s)
	if w := s.why(t); w.Code != "key_lost" || w.Value != "records/key_lost" || !strings.Contains(w.Detail, "another TPM") {
		t.Errorf("on another computer: %+v", w)
	}
	if !s.logged("records/key_lost") {
		t.Error("the log does not say it")
	}
}

// TestBrokenGroupFiles: damaged files of the group keep the service running
// without its exchange (LV4). It says what is wrong, refuses what is about the
// group with the same error, and changes nothing in the files.
func TestBrokenGroupFiles(t *testing.T) {
	s := startInGroup(t, "pi", "CBB_TPM=off")
	if in := s.status(t).KeysIn; in != "file" {
		t.Errorf("without a TPM the key is in %q", in)
	}
	s.stop()
	folder := filepath.Join(s.dir, "bus")
	if err := os.WriteFile(filepath.Join(folder, "index"), []byte("damaged"), 0o600); err != nil {
		t.Fatal(err)
	}
	before := contents(t, folder)
	for range 2 {
		s = restartService(t, s)
		if w := s.why(t); w.Code != "damaged" || w.Value != "records/damaged" || !strings.Contains(w.Detail, "index") {
			t.Fatalf("the service says %+v", w)
		}
		_, err := s.do(t, control.Header{Op: control.OpCopy}, "lost")
		var re *control.RequestError
		if !errors.As(err, &re) || !strings.Contains(re.Msg, "is damaged") || !strings.Contains(re.Msg, "cbb leave") {
			t.Fatalf("a copy ends with %v", err)
		}
		if !s.logged("records/damaged") {
			t.Error("the log does not say it")
		}
		s.stop()
	}
	for name, was := range before {
		if now := contents(t, folder)[name]; !bytes.Equal(now, was) {
			t.Errorf("%s changed", name)
		}
	}
}

// contents returns the files of a folder.
func contents(t *testing.T, folder string) map[string][]byte {
	t.Helper()
	files := map[string][]byte{}
	err := fs.WalkDir(os.DirFS(folder), ".", func(name string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		files[name], err = os.ReadFile(filepath.Join(folder, name))
		return err
	})
	if err != nil {
		t.Fatal(err)
	}
	return files
}
