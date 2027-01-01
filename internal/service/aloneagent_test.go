// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestAloneAgent: cbb agent links an X11 session's clipboard with the
// service, both ways, without cbb-helper, and ends when it is told to.
// CBB_TEST_X11 asks for an X server in DISPLAY and xclip.
func TestAloneAgent(t *testing.T) {
	if os.Getenv("CBB_TEST_X11") == "" {
		t.Skip("set CBB_TEST_X11 with an X server in DISPLAY and xclip installed")
	}
	s := startInGroup(t, "small")

	agent := exec.Command(rustService(t), "-socket", s.socket, "agent")
	agent.Env = append(os.Environ(), "CBB_HELPER=", "XDG_RUNTIME_DIR="+t.TempDir(), "WAYLAND_DISPLAY=", "XDG_CACHE_HOME="+t.TempDir())
	logFile, err := os.Create(filepath.Join(t.TempDir(), "agent.log"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		b, _ := os.ReadFile(logFile.Name())
		for _, l := range strings.Split(strings.TrimSpace(string(b)), "\n") {
			t.Log("agent: " + l)
		}
		_ = logFile.Close()
	})
	agent.Stdout, agent.Stderr = logFile, logFile
	if err := agent.Start(); err != nil {
		t.Fatal(err)
	}
	ended := make(chan struct{})
	go func() { _ = agent.Wait(); close(ended) }()
	t.Cleanup(func() {
		_ = agent.Process.Kill()
		<-ended
	})

	xclipIn := func(text string) {
		t.Helper()
		cmd := exec.Command("xclip", "-selection", "clipboard", "-i")
		cmd.Stdin = strings.NewReader(text)
		if err := cmd.Run(); err != nil {
			t.Fatalf("xclip -i: %v", err)
		}
	}
	xclipOut := func() string {
		out, _ := exec.Command("xclip", "-selection", "clipboard", "-o").Output()
		return string(out)
	}
	// A copy made before the agent linked the clipboard is not sent, so each try copies a new text.
	try := 0
	waitUpTo(t, 15*time.Second, "the agent's copy reaches the service", func() bool {
		try++
		text := fmt.Sprintf("from the X11 session, try %d", try)
		xclipIn(text)
		time.Sleep(300 * time.Millisecond)
		return s.paste(t) == text
	}, func() string { return "the service has " + s.paste(t) }, func() string { return "X11 has " + xclipOut() })
	s.must(t, control.Header{Op: control.OpCopy}, "from the service")
	waitFor(t, "the X11 clipboard has the service's text", func() bool { return xclipOut() == "from the service" })

	if err := agent.Process.Signal(os.Interrupt); err != nil {
		t.Fatal(err)
	}
	select {
	case <-ended:
	case <-time.After(10 * time.Second):
		t.Fatal("the agent did not end")
	}
	if code := agent.ProcessState.ExitCode(); code != 0 {
		t.Errorf("the agent ended with %d", code)
	}
}
