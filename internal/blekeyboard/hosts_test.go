// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package blekeyboard

import (
	"context"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"

	"github.com/godbus/dbus/v5"

	"github.com/HunterEwok/cbb/internal/blekeyboard/bluetest"
	"github.com/HunterEwok/cbb/internal/keyboard"
)

// TestHostsAndForget: the keyboard's hosts are the devices that read it
// and that BlueZ keeps bonded, by address, never one BlueZ does not know or
// has not bonded; Forget removes one by its address in any case, and only
// a host of the keyboard's; a broken file of hosts starts over, and only
// the latest 16 hosts are kept.
func TestHostsAndForget(t *testing.T) {
	f := bluetest.Start(t)
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, hostsFile), []byte("not JSON"), 0o600); err != nil {
		t.Fatal(err)
	}
	logs := make(chan string, 1024) // far more than the test logs
	k, err := Open(f.Connect(t), "deck", dir, func(format string, a ...any) {
		select {
		case logs <- fmt.Sprintf(format, a...):
		default:
		}
	})
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	dev := func(i int) dbus.ObjectPath {
		return dbus.ObjectPath(fmt.Sprintf("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_%02X", i))
	}
	addr := func(i int) string { return fmt.Sprintf("AA:BB:CC:DD:EE:%02X", i) }
	f.AddDevice(dev(1), "TV", addr(1), true)
	f.AddDevice(dev(0), "Phone", addr(0), true)
	f.AddDevice(dev(2), "Headphones", addr(2), false)
	f.AddDevice(dev(9), "Laptop", addr(9), true) // bonded, but never read the keyboard
	read := func(p dbus.ObjectPath) {
		t.Helper()
		if err := f.Keyboard(root+"/hid/report").Call(charIface+".ReadValue", 0, map[string]dbus.Variant{"device": dbus.MakeVariant(p)}).Err; err != nil {
			t.Fatal(err)
		}
	}
	for _, i := range []int{1, 0, 2, 3, 1} { // 3: a device BlueZ does not know
		read(dev(i))
	}
	hosts, err := k.Hosts()
	if err != nil {
		t.Fatal(err)
	}
	if want := []Host{{Name: "Phone", Address: addr(0)}, {Name: "TV", Address: addr(1)}}; !reflect.DeepEqual(hosts, want) {
		t.Fatalf("hosts %+v, want %+v", hosts, want)
	}
	if err := k.Forget(addr(9)); err == nil {
		t.Error("forgot a bond that is not the keyboard's")
	}
	if err := k.Forget(addr(2)); err == nil {
		t.Error("forgot a device that is not bonded")
	}
	if err := k.Forget("aa:bb:cc:dd:ee:01"); err != nil {
		t.Fatal(err)
	}
	if got := <-f.Removals(); got != dev(1) {
		t.Fatalf("removed %s, want the TV", got)
	}
	if hosts, err := k.Hosts(); err != nil || len(hosts) != 1 || hosts[0].Address != addr(0) {
		t.Errorf("hosts after forgetting the TV: %+v, %v", hosts, err)
	}
	if kept := loadHosts(dir); !reflect.DeepEqual(kept, []dbus.ObjectPath{dev(0), dev(2), dev(3)}) {
		t.Errorf("kept %v", kept)
	}
	// A host that forgot the keyboard is named by the name BlueZ knows.
	if err := f.Disconnect(dev(0), reasonAuth); err != nil {
		t.Fatal(err)
	}
	if got := <-f.Removals(); got != dev(0) {
		t.Fatalf("removed %s, want the phone", got)
	}
	for l := range logs {
		if strings.Contains(l, "had forgotten this keyboard") {
			if !strings.HasPrefix(l, "cbb: keyboard: Phone had") {
				t.Errorf("logged %q, want the phone by its name", l)
			}
			break
		}
	}
	for i := 16; i < 16+maxKeptHosts+1; i++ {
		read(dev(i))
	}
	kept := loadHosts(dir)
	if len(kept) != maxKeptHosts || kept[0] == dev(2) || kept[len(kept)-1] != dev(16+maxKeptHosts) {
		t.Errorf("kept %d hosts: %v", len(kept), kept)
	}
}

// TestBootProtocolTypes: a host that chose the boot protocol (HID over
// GATT 1.0, Protocol Mode 0) gets the keys on the Boot Keyboard Input
// Report; a text longer than a keyboard types is refused before any key,
// and typing that is given up releases the keys.
func TestBootProtocolTypes(t *testing.T) {
	f := bluetest.Start(t)
	k, err := Open(f.Connect(t), "deck", "", t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	if err := f.Keyboard(root+"/hid/protocol").Call(charIface+".WriteValue", 0, []byte{0}, map[string]dbus.Variant{}).Err; err != nil {
		t.Fatal(err)
	}
	reports, stop := f.SubscribeTo(t, root+"/hid/boot_input")
	defer stop()
	next := func() []byte { return <-reports }
	var refusal *Refusal
	if err := k.Type(t.Context(), strings.Repeat("a", MaxChars+1), keyboard.US, MaxRate); !errors.As(err, &refusal) {
		t.Fatalf("a text too long: %v", err)
	}
	if err := k.Type(t.Context(), "a", keyboard.US, MaxRate); err != nil {
		t.Fatal(err)
	}
	want, _ := keyboard.US.Reports("a")
	for i, w := range want {
		if v := next(); !slices.Equal(v, w[:]) {
			t.Fatalf("boot report %d: %x, want %x", i, v, w)
		}
	}
	ctx, cancel := context.WithCancel(t.Context())
	cancel()
	if err := k.Type(ctx, "b", keyboard.US, MaxRate); !errors.Is(err, context.Canceled) {
		t.Fatalf("typing given up: %v", err)
	}
	var last []byte
	for range 2 { // the key, then its release
		last = next()
	}
	if !slices.Equal(last, keyboard.Release[:]) {
		t.Errorf("the last report after giving up: %x, want the release", last)
	}
}
