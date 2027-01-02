// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"
)

func TestWhileItGrows(t *testing.T) {
	const still = 200 * time.Millisecond
	n := 0
	grows := func() (int, error) { n++; return n, nil }
	stands := func() (int, error) { return 7, nil }
	after := func(d time.Duration) func(context.Context) error {
		return func(ctx context.Context) error {
			select {
			case <-time.After(d):
				return nil
			case <-ctx.Done():
				return ctx.Err()
			}
		}
	}
	// It takes longer than it may stand still, and it goes on.
	if err := whileItGrows(t.Context(), still, time.Minute, grows, after(3*still)); err != nil {
		t.Errorf("slow: %v", err)
	}
	if err := whileItGrows(t.Context(), still, time.Minute, stands, after(time.Minute)); err == nil || !strings.Contains(err.Error(), "stands still at 7") {
		t.Errorf("standing still: %v", err)
	}
	if err := whileItGrows(t.Context(), still, 2*still, grows, after(time.Minute)); err == nil || !strings.Contains(err.Error(), "after 400ms") {
		t.Errorf("endless: %v", err)
	}
	broke := errors.New("no")
	if err := whileItGrows(t.Context(), still, time.Minute, grows, func(context.Context) error { return broke }); !errors.Is(err, broke) {
		t.Errorf("an error: %v", err)
	}
}
