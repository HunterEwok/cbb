// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package service

import (
	"strings"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestAloneClients: the command line and the desktop's clipboard agent share
// the service's clipboard: cbb status and config, a text with cbb
// copy and cbb paste, and what an agent says and hears (docs/design.md, "The
// service and its helper").
func TestAloneClients(t *testing.T) {
	s := startInGroup(t, "small")
	must := func(stdin string, args ...string) string {
		t.Helper()
		out, code := s.run(t, stdin, args...)
		if code != 0 {
			t.Fatalf("cbb %s exited with %d\n%s", strings.Join(args, " "), code, out)
		}
		return out
	}

	if out := must("", "status"); !strings.Contains(out, s.status(t).Group) {
		t.Errorf("cbb status does not name the group:\n%s", out)
	}
	if out := must("", "config"); !strings.Contains(out, "max-copy       100 MiB") || !strings.Contains(out, "max-copy-away  25 MiB") {
		t.Errorf("cbb config:\n%s", out)
	}
	if out := must("", "config", "max-copy", "10MiB"); !strings.Contains(out, "max-copy       10 MiB") || !strings.Contains(out, "max-copy-away  10 MiB") {
		t.Errorf("cbb config max-copy 10MiB:\n%s", out)
	}
	if out, code := s.run(t, "", "config", "max-copy-away", "20MiB"); code == 0 || !strings.Contains(out, "max-copy-away must be") {
		t.Errorf("cbb config max-copy-away above max-copy exited with %d\n%s", code, out)
	}

	must("from the command line", "copy")
	if out := must("", "paste"); out != "from the command line" {
		t.Errorf("cbb paste: %q", out)
	}

	// The copy made before the agent came waits for it.
	agent := s.watches(t, control.Header{Op: control.OpWatch})
	wrote := func(want string) {
		t.Helper()
		m, err := agent.Receive()
		if err != nil || m.Op != control.OpWrite || string(m.Payload) != want || m.Kind != control.KindText {
			t.Fatalf("the agent got %+v, %v, want the text %q", m, err, want)
		}
	}
	wrote("from the command line")
	must("to the agent", "copy")
	wrote("to the agent")
	if err := agent.Send(&control.Message{Header: control.Header{Op: control.OpCopied, Kind: control.KindText}, Payload: []byte("from the agent")}); err != nil {
		t.Fatal(err)
	}
	waitFor(t, "cbb paste has the agent's text", func() bool { out, code := s.run(t, "", "paste"); return code == 0 && out == "from the agent" })
	if st := s.status(t); st.Mode != "shared" {
		t.Errorf("the mode with the agent on is %q", st.Mode)
	}
	if _, err := s.do(t, control.Header{Op: control.OpPasteMedia}, ""); err == nil {
		t.Error("the text on the clipboard was given as files")
	}
}
