// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package leakcheck fails a package's tests when a goroutine outlives them
// (roadmap item 44): a leaked goroutine holds a connection, a timer or memory
// in the running program too. The service, the forwarder, the tunnel and the
// VLESS transport run it from their TestMain.
//
// It knows the goroutines Xray starts that end by themselves, or that live
// as long as the program by design; each is listed in exceptions.toml.
package leakcheck

import (
	"testing"

	"go.uber.org/goleak"
)

// xrayGoroutines are Xray's goroutines that outlive a test without being
// a leak of ours: none holds a connection we opened past its own timeout.
var xrayGoroutines = []goleak.Option{
	// The XUDP sessions' sweeper, started by the package's init: one for
	// the program, by design.
	goleak.IgnoreAnyFunction("github.com/xtls/xray-core/common/mux.init.0.func1"),
	// XHTTP's session reaper and its waiter: they drop a session whose
	// download never came, 30 seconds after it began.
	goleak.IgnoreAnyFunction("github.com/xtls/xray-core/transport/internet/splithttp.(*requestHandler).upsertSession.func1"),
	goleak.IgnoreAnyFunction("github.com/xtls/xray-core/transport/internet/splithttp.(*requestHandler).upsertSession.func2"),
	// An upload of such a session, waiting in its queue until the reaper
	// above closes it.
	goleak.IgnoreAnyFunction("github.com/xtls/xray-core/transport/internet/splithttp.(*uploadQueue).Push"),
	// The timer of a read with a timeout, which sleeps out the timeout
	// (at most a few seconds) after the read is done.
	goleak.IgnoreAnyFunction("github.com/xtls/xray-core/common/buf.(*TimeoutWrapperReader).ReadMultiBufferTimeout.func2"),
}

// Main runs the package's tests and fails them when a goroutine is left
// over at the end. Each of stop runs after the tests and before the check:
// it ends what the package's tests share between them, such as one mDNS
// browser for all of them.
func Main(m *testing.M, stop ...func()) {
	goleak.VerifyTestMain(stopping{m, stop}, xrayGoroutines...)
}

// stopping runs the tests, then the package's stop functions.
type stopping struct {
	m    *testing.M
	stop []func()
}

func (s stopping) Run() int {
	code := s.m.Run()
	for _, f := range s.stop {
		f()
	}
	return code
}
