// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package tpmtest starts swtpm, a software TPM, for the tests of the code
// that keeps keys in a TPM, and points tpmkey.Open at it.
package tpmtest

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/porttest"
)

// Start starts swtpm with its state in a temporary directory and sets
// CBB_TPM_SIMULATOR for the test. It skips the test when swtpm is not
// installed, unless CBB_TPM_REQUIRED is set, as in CI.
func Start(t testing.TB) {
	t.Helper()
	if _, err := exec.LookPath("swtpm"); err != nil {
		if os.Getenv("CBB_TPM_REQUIRED") != "" {
			t.Fatal("swtpm is not installed")
		}
		t.Skip("swtpm is not installed")
	}
	sim, err := Launch(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(sim.Stop)
	t.Setenv("CBB_TPM_SIMULATOR", sim.Addr)
}

// A Sim is a swtpm that Launch started.
type Sim struct {
	// Addr is its command port, "127.0.0.1:port", as CBB_TPM_SIMULATOR
	// takes it; its control port is the next one.
	Addr   string
	cmd    *exec.Cmd
	exited chan struct{}
}

// Stop stops the swtpm and waits until it exited.
func (s *Sim) Stop() {
	_ = s.cmd.Process.Kill()
	<-s.exited
}

// Launch starts swtpm with its state in dir, for a program that is not a
// test too (tools/devtpm).
func Launch(dir string) (*Sim, error) {
	path, err := exec.LookPath("swtpm")
	if err != nil {
		return nil, err
	}
	port, release, err := porttest.Hold(2)
	if err != nil {
		return nil, err
	}
	// It writes the file once it listens on both ports.
	ready := filepath.Join(dir, "pid")
	cmd := exec.Command(path, "socket", "--tpm2", "--tpmstate", "dir="+dir,
		"--server", fmt.Sprintf("type=tcp,port=%d,bindaddr=127.0.0.1", port),
		"--ctrl", fmt.Sprintf("type=tcp,port=%d,bindaddr=127.0.0.1", port+1),
		"--pid", "file="+ready, "--flags", "not-need-init,startup-clear")
	cmd.Stderr = os.Stderr
	if err := cmd.Start(); err != nil {
		release()
		return nil, err
	}
	exited := make(chan struct{})
	go func() {
		_ = cmd.Wait()
		release()
		close(exited)
	}()
	s := &Sim{Addr: fmt.Sprintf("127.0.0.1:%d", port), cmd: cmd, exited: exited}
	for end := time.Now().Add(time.Minute); ; {
		if _, err := os.Stat(ready); err == nil {
			return s, nil
		}
		select {
		case <-exited:
			return nil, fmt.Errorf("swtpm ended before it listened on %s", s.Addr)
		case <-time.After(5 * time.Millisecond):
		}
		if time.Now().After(end) {
			s.Stop()
			return nil, fmt.Errorf("swtpm does not listen on %s", s.Addr)
		}
	}
}
