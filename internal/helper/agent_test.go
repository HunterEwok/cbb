// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package helper

import (
	"context"
	"encoding/json"
	"io"
	"testing"

	"github.com/HunterEwok/cbb/internal/control"
)

// TestAgentEndsWithTheChannel: an agent request runs until cbb closes the
// channel, and one without a socket is refused.
func TestAgentEndsWithTheChannel(t *testing.T) {
	s := New("v")
	var ran []string
	s.HandleAgent(io.Discard, func(ctx context.Context, socket string, _ func(string, ...any)) error {
		ran = append(ran, socket)
		<-ctx.Done()
		return nil
	})
	body, _ := json.Marshal(AgentRequest{Socket: "/nonexistent/control.sock"})
	got := exchange(t, s,
		control.Message{Header: control.Header{Op: OpAgent, Seq: 1}, Payload: body},
		control.Message{Header: control.Header{Op: OpAgent, Seq: 2}, Payload: []byte(`{}`)},
	)
	if got[1] == nil || got[1].Error != "" {
		t.Errorf("the agent's answer: %+v", got[1])
	}
	if got[2] == nil || got[2].Error == "" {
		t.Errorf("an agent request without a socket was taken: %+v", got[2])
	}
	if len(ran) != 1 || ran[0] != "/nonexistent/control.sock" {
		t.Errorf("the agent ran for the sockets %q", ran)
	}
}
