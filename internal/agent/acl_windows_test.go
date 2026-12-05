// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package agent

import (
	"fmt"
	"os"
	"strings"
	"testing"
	"unsafe"

	"golang.org/x/sys/windows"
)

// TestGrantAccess: the entry grantAccess adds lets the account have the
// access asked for on the object, beside the entries it had.
func TestGrantAccess(t *testing.T) {
	// A named object, which gets the default access list: one without a
	// name gets none, and reading its list fails.
	name, err := windows.UTF16PtrFromString(fmt.Sprintf("cbb-test-acl-%d", os.Getpid()))
	if err != nil {
		t.Fatal(err)
	}
	h, err := windows.CreateEvent(nil, 0, 0, name)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = windows.CloseHandle(h) }()
	sid, err := windows.CreateWellKnownSid(windows.WinLocalServiceSid)
	if err != nil {
		t.Fatal(err)
	}
	before := len(entries(t, h))
	if err := grantAccess(h, sid, windows.SYNCHRONIZE); err != nil {
		t.Fatal(err)
	}
	aces := entries(t, h)
	if len(aces) != before+1 {
		t.Errorf("%d entries, had %d", len(aces), before)
	}
	found := false
	for _, a := range aces {
		if (*windows.SID)(unsafe.Pointer(&a.SidStart)).Equals(sid) && a.Mask&windows.SYNCHRONIZE != 0 && a.Header.AceType == windows.ACCESS_ALLOWED_ACE_TYPE {
			found = true
		}
	}
	if !found {
		t.Error("no entry lets the account have the access")
	}
}

func entries(t *testing.T, h windows.Handle) []*windows.ACCESS_ALLOWED_ACE {
	t.Helper()
	sd, err := windows.GetSecurityInfo(h, windows.SE_KERNEL_OBJECT, windows.DACL_SECURITY_INFORMATION)
	if err != nil {
		t.Fatal(err)
	}
	acl, _, err := sd.DACL()
	if err != nil {
		t.Fatal(err)
	}
	if acl == nil {
		return nil
	}
	aces := make([]*windows.ACCESS_ALLOWED_ACE, acl.AceCount)
	for i := range aces {
		if err := windows.GetAce(acl, uint32(i), &aces[i]); err != nil {
			t.Fatal(err)
		}
	}
	return aces
}

// TestLetServiceQuery: without the service's account, as on a PC where
// CBB is not installed, it says the account is missing; with it, the
// account may query this process.
func TestLetServiceQuery(t *testing.T) {
	if err := letServiceQuery(); err != nil && !strings.Contains(err.Error(), "the service's account") {
		t.Fatal(err)
	}
}

// TestFirst: a second agent in the same session is not the first.
func TestFirst(t *testing.T) {
	first()
	if first() {
		t.Error("a second agent was the first")
	}
}
