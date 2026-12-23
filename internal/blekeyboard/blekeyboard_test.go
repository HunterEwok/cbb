// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package blekeyboard

import (
	"context"
	"errors"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/godbus/dbus/v5"

	"github.com/HunterEwok/cbb/internal/blekeyboard/bluetest"
	"github.com/HunterEwok/cbb/internal/keyboard"
)

func TestKeyboard(t *testing.T) {
	f := bluetest.Start(t)
	if bluetest.Report != root+"/hid/report" {
		t.Fatalf("bluetest's report is %s", bluetest.Report)
	}
	k, err := Open(f.Connect(t), "deck", "", t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()

	// BlueZ got the HID service with its report map, and a keyboard's
	// advertisement that only bonded hosts see.
	objs := f.Objects()
	if got := objs[root+"/hid"][serviceIface]["UUID"].Value(); got != uuidHID {
		t.Fatalf("the HID service: %v", got)
	}
	if got := objs[root+"/hid/report/ref"][descIface]["UUID"].Value(); got != uuidReportRef {
		t.Fatalf("the input report's reference: %v", got)
	}
	var m []byte
	if err := f.Keyboard(root+"/hid/map").Call(charIface+".ReadValue", 0, map[string]dbus.Variant{}).Store(&m); err != nil || !slices.Equal(m, keyboard.Descriptor) {
		t.Fatalf("the report map: %x %v", m, err)
	}
	if d := f.Discoverable(); !slices.Equal(d, []bool{false}) {
		t.Fatalf("advertisements: %v", d)
	}

	// No host yet.
	if err := k.Type(context.Background(), "hi", keyboard.US, 60); !errors.Is(err, ErrNotConnected) {
		t.Fatalf("typing with no host: %v", err)
	}
	var refusal *Refusal
	if err := k.Type(context.Background(), "\u043f\u0440\u0438", keyboard.US, 60); !errors.As(err, &refusal) || !strings.Contains(err.Error(), "\u043f") {
		t.Fatalf("typing what the layout cannot: %v", err)
	}

	// A host subscribes to the input report and gets the keys of a text.
	reports, stop := f.Subscribe(t)
	if !k.Connected() {
		t.Fatal("not connected after the host subscribed")
	}
	if err := k.Type(context.Background(), "Hi!", keyboard.US, 60); err != nil {
		t.Fatal(err)
	}
	want, _ := keyboard.US.Reports("Hi!")
	for i, w := range want {
		if v := <-reports; !slices.Equal(v, w[:]) {
			t.Fatalf("report %d: %x, want %x", i, v, w)
		}
	}
	stop()
	if k.Connected() {
		t.Fatal("connected after the host left")
	}

	// Visible for a moment: discoverable and pairable, with the agent the
	// default, which takes a pairing then and refuses it after. The test
	// keeps the keyboard's clock and runs its timer.
	var mu sync.Mutex
	clock := time.Unix(1_000_000, 0)
	var hide func()
	k.mu.Lock()
	k.now = func() time.Time { mu.Lock(); defer mu.Unlock(); return clock }
	k.afterFun = func(d time.Duration, f func()) {
		if d != 300*time.Millisecond {
			t.Errorf("visible for %v", d)
		}
		hide = f
	}
	k.mu.Unlock()
	asked := make(chan Host, 1)
	k.mu.Lock()
	k.asked = func(h Host) { asked <- h }
	k.mu.Unlock()
	if err := k.Visible(300 * time.Millisecond); err != nil {
		t.Fatal(err)
	}
	tv := dbus.ObjectPath("/org/bluez/hci0/dev_AA")
	f.AddDevice(tv, "TV", "AA:BB:CC:DD:EE:01", false)
	ag := f.Keyboard(root + "/agent")
	// The device asks while visible; the user says no.
	call := ag.Go(agentIface+".RequestAuthorization", 0, nil, tv)
	if h := <-asked; h.Name != "TV" || h.Address != "AA:BB:CC:DD:EE:01" {
		t.Fatalf("asking: %+v", h)
	}
	if err := k.Answer("aa:bb:cc:dd:ee:01", false); err != nil {
		t.Fatal(err)
	}
	if err := (<-call.Done).Err; err == nil {
		t.Fatal("a pairing the user refused was taken")
	}
	mu.Lock()
	clock = clock.Add(300 * time.Millisecond)
	mu.Unlock()
	hide()
	if err := ag.Call(agentIface+".RequestAuthorization", 0, tv).Err; err == nil {
		t.Fatal("a pairing was taken after the keyboard stopped being visible")
	}
	if d := f.Discoverable(); !slices.Equal(d, []bool{false, true, false}) || !f.Pairable() {
		t.Fatalf("advertisements %v, pairable %v", d, f.Pairable())
	}
	if a := f.Agents(); !slices.Equal(a, []string{"register NoInputNoOutput", "default", "unregister"}) {
		t.Fatalf("agents: %v", a)
	}
}

func TestPoweredOff(t *testing.T) {
	f := bluetest.Start(t)
	f.SetPowered(false)
	if _, err := Open(f.Connect(t), "deck", "", t.Logf); !errors.Is(err, ErrOff) {
		t.Fatalf("an adapter that is off: %v", err)
	}
}

func TestSettings(t *testing.T) {
	dir := t.TempDir()
	s, err := Load(dir)
	if err != nil || s != (Settings{Layout: keyboard.US, Rate: DefaultRate}) {
		t.Fatalf("no settings: %+v %v", s, err)
	}
	if err := Save(dir, Settings{On: true, Layout: keyboard.RU, Rate: 1000, Pastes: true}); err != nil {
		t.Fatal(err)
	}
	if s, _ := Load(dir); s != (Settings{On: true, Layout: keyboard.RU, Rate: MaxRate, Pastes: true}) {
		t.Fatalf("saved: %+v", s)
	}
}

// A host that forgot the keyboard loses its old bond here once its
// connection fails authentication; no other device does.
func TestForgetsStaleBond(t *testing.T) {
	f := bluetest.Start(t)
	dir := t.TempDir()
	k, err := Open(f.Connect(t), "deck", dir, t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	tv, headphones := dbus.ObjectPath("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_01"), dbus.ObjectPath("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_02")
	read := f.Keyboard(root+"/hid/report").Call(charIface+".ReadValue", 0, map[string]dbus.Variant{"device": dbus.MakeVariant(tv)})
	if read.Err != nil {
		t.Fatal(read.Err)
	}
	if err := f.Disconnect(headphones, reasonAuth); err != nil {
		t.Fatal(err)
	}
	if err := f.Disconnect(tv, "org.bluez.Reason.Remote"); err != nil {
		t.Fatal(err)
	}
	// Another program on the bus that says the same is not BlueZ. A call
	// on its connection returns once the bus has passed its signal on, so
	// the keyboard has it before BlueZ's own below: had it taken it, the
	// TV's bond would go twice.
	other := f.Connect(t)
	if err := other.Emit(tv, deviceIface+".Disconnected", reasonAuth, ""); err != nil {
		t.Fatal(err)
	}
	if err := other.BusObject().Call("org.freedesktop.DBus.GetId", 0).Err; err != nil {
		t.Fatal(err)
	}
	if err := f.Disconnect(tv, reasonAuth); err != nil {
		t.Fatal(err)
	}
	if got := <-f.Removals(); got != tv {
		t.Fatalf("removed %v, want %s", got, tv)
	}
	k.Close()
	if got := f.Removed(); len(got) != 1 || got[0] != tv {
		t.Fatalf("removed %v, want only %s", got, tv)
	}
	// The hosts are kept: none left once the TV's bond went.
	if hosts := loadHosts(dir); len(hosts) != 0 {
		t.Errorf("hosts kept: %v", hosts)
	}
}

// Another program on the system bus is not BlueZ: the keyboard answers it
// nothing, neither a subscription to what is typed nor a pairing.
func TestOnlyBluezCallsTheKeyboard(t *testing.T) {
	f := bluetest.Start(t)
	conn := f.Connect(t)
	k, err := Open(conn, "deck", "", t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	// Visible for as long as the test runs: the keyboard's timer is not run.
	k.mu.Lock()
	k.afterFun = func(time.Duration, func()) {}
	k.mu.Unlock()
	if err := k.Visible(time.Minute); err != nil {
		t.Fatal(err)
	}
	other := f.Connect(t)
	at := func(path dbus.ObjectPath) dbus.BusObject { return other.Object(conn.Names()[0], path) }
	denied := func(what string, call *dbus.Call) {
		t.Helper()
		var e dbus.Error
		if !errors.As(call.Err, &e) || e.Name != "org.freedesktop.DBus.Error.AccessDenied" {
			t.Errorf("%s from another program: %v", what, call.Err)
		}
	}
	denied("StartNotify", at(bluetest.Report).Call(charIface+".StartNotify", 0))
	denied("ReadValue", at(root+"/hid/map").Call(charIface+".ReadValue", 0, map[string]dbus.Variant{}))
	denied("WriteValue", at(root+"/hid/protocol").Call(charIface+".WriteValue", 0, []byte{0}, map[string]dbus.Variant{}))
	denied("a descriptor", at(root+"/hid/report/ref").Call(descIface+".ReadValue", 0, map[string]dbus.Variant{}))
	denied("GetManagedObjects", at(root).Call(objectManager+".GetManagedObjects", 0))
	denied("a pairing", at(root+"/agent").Call(agentIface+".RequestAuthorization", 0, dbus.ObjectPath("/org/bluez/hci0/dev_AA")))
	if k.Connected() {
		t.Fatal("connected to a program that is not BlueZ")
	}
	denied("a cancel", at(root+"/agent").Call(agentIface+".Cancel", 0))
	// BlueZ itself is answered.
	_, stop := f.Subscribe(t)
	defer stop()
	if !k.Connected() {
		t.Fatal("not connected after BlueZ's host subscribed")
	}
	asked := make(chan Host, 1)
	k.mu.Lock()
	k.asked = func(h Host) { asked <- h }
	k.mu.Unlock()
	dev := dbus.ObjectPath("/org/bluez/hci0/dev_AA")
	f.AddDevice(dev, "TV", "AA:BB:CC:DD:EE:01", false)
	call := f.Keyboard(root+"/agent").Go(agentIface+".RequestAuthorization", 0, nil, dev)
	<-asked
	if err := k.Answer("AA:BB:CC:DD:EE:01", true); err != nil {
		t.Fatal(err)
	}
	if err := (<-call.Done).Err; err != nil {
		t.Fatalf("BlueZ's pairing while visible, let in: %v", err)
	}
}

// TestPairingAsksTheUser checks that a pairing waits for the user's yes,
// takes one device a window, makes it trusted, authorizes the HID service
// for it alone, and that the keyboard lists and forgets its hosts only.
func TestPairingAsksTheUser(t *testing.T) {
	f := bluetest.Start(t)
	dir := t.TempDir()
	k, err := Open(f.Connect(t), "deck", dir, t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	asked := make(chan Host, 1)
	// The agent's goroutine schedules the hiding; the test takes it here.
	hide := make(chan func(), 1)
	k.mu.Lock()
	k.asked = func(h Host) { asked <- h }
	k.afterFun = func(d time.Duration, f func()) {
		if d == time.Second {
			hide <- f
		}
	}
	k.mu.Unlock()
	tv, phone := dbus.ObjectPath("/org/bluez/hci0/dev_AA"), dbus.ObjectPath("/org/bluez/hci0/dev_BB")
	headphones := dbus.ObjectPath("/org/bluez/hci0/dev_CC")
	f.AddDevice(tv, "Living room TV\n\x1b[31m", "AA:BB:CC:DD:EE:01", false)
	f.AddDevice(phone, "Phone", "AA:BB:CC:DD:EE:02", false)
	f.AddDevice(headphones, "Headphones", "AA:BB:CC:DD:EE:03", true)
	ag := f.Keyboard(root + "/agent")
	if err := k.Visible(time.Minute); err != nil {
		t.Fatal(err)
	}
	call := ag.Go(agentIface+".RequestConfirmation", 0, nil, tv, uint32(123456))
	h := <-asked
	if h.Name != "Living room TV[31m" {
		t.Fatalf("the name shown: %q", h.Name)
	}
	if got, ok := k.Asking(); !ok || got != h {
		t.Fatalf("Asking = %+v %v", got, ok)
	}
	// Another device meanwhile is refused at once.
	if err := ag.Call(agentIface+".RequestAuthorization", 0, phone).Err; err == nil {
		t.Fatal("a second device was asked about while the first waits")
	}
	if err := k.Answer("AA:BB:CC:DD:EE:02", true); err == nil {
		t.Fatal("an answer for a device that does not ask was taken")
	}
	if err := k.Answer(h.Address, true); err != nil {
		t.Fatal(err)
	}
	if err := (<-call.Done).Err; err != nil {
		t.Fatalf("the pairing the user let in: %v", err)
	}
	if !f.Trusted(tv) {
		t.Error("the device the user let in is not trusted")
	}
	// One bond a window: the window is over.
	if !k.VisibleUntil().IsZero() || len(hide) != 1 {
		t.Fatal("still visible after a device paired")
	}
	if err := ag.Call(agentIface+".RequestAuthorization", 0, phone).Err; err == nil {
		t.Fatal("a second device paired in the same window")
	}
	authorize := func(dev dbus.ObjectPath, uuid string) error {
		return ag.Call(agentIface+".AuthorizeService", 0, dev, uuid).Err
	}
	if err := authorize(tv, "00001812-0000-1000-8000-00805f9b34fb"); err != nil {
		t.Errorf("the HID service for the device that paired: %v", err)
	}
	if err := authorize(tv, "0000110b-0000-1000-8000-00805f9b34fb"); err == nil {
		t.Error("another service was authorized")
	}
	if err := authorize(phone, "1812"); err == nil {
		t.Error("the HID service was authorized for another device")
	}
	// The TV is a host once BlueZ says it is paired; the headphones,
	// paired with the computer, never are.
	f.AddDevice(tv, "Living room TV", "AA:BB:CC:DD:EE:01", true)
	hosts, err := k.Hosts()
	if err != nil || len(hosts) != 1 || hosts[0].Address != "AA:BB:CC:DD:EE:01" {
		t.Fatalf("hosts: %+v %v", hosts, err)
	}
	if err := k.Forget("AA:BB:CC:DD:EE:03"); err == nil {
		t.Fatal("the headphones' bond was removed")
	}
	if err := k.Forget("aa:bb:cc:dd:ee:01"); err != nil {
		t.Fatal(err)
	}
	if got := f.Removed(); len(got) != 1 || got[0] != tv {
		t.Fatalf("removed %v", got)
	}
	if hosts, _ := k.Hosts(); len(hosts) != 0 {
		t.Fatalf("hosts after forgetting: %+v", hosts)
	}
	if kept := loadHosts(dir); len(kept) != 0 {
		t.Fatalf("hosts kept: %v", kept)
	}
}

// TestCloseAfterTheBusWentAway closes a keyboard whose system bus
// connection has already ended, as when the bus restarts under the
// service: Close gives up on BlueZ quietly instead of failing.
func TestCloseAfterTheBusWentAway(t *testing.T) {
	f := bluetest.Start(t)
	conn := f.Connect(t)
	k, err := Open(conn, "deck", "", t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	if err := conn.Close(); err != nil {
		t.Fatal(err)
	}
	k.Close()
}

// TestBluezLeaves: while bluetoothd is off the bus, what needs it fails
// with why, the keyboard types nowhere, and none opens.
func TestBluezLeaves(t *testing.T) {
	f := bluetest.Start(t)
	k, err := Open(f.Connect(t), "deck", t.TempDir(), t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	if err := k.Visible(time.Minute); err != nil {
		t.Fatal(err)
	}
	f.Leave(t)
	if err := k.Visible(time.Minute); err == nil || !strings.Contains(err.Error(), "pairing agent") {
		t.Errorf("discoverable without BlueZ: %v", err)
	}
	k.mu.Lock()
	k.visible = time.Time{}
	k.mu.Unlock()
	k.hide() // logs that it does not advertise again
	if err := k.Visible(time.Minute); err == nil {
		t.Error("discoverable without BlueZ and an agent")
	}
	if hosts, err := k.Hosts(); err == nil {
		t.Errorf("hosts without BlueZ: %v", hosts)
	}
	if err := k.Forget("AA:BB:CC:DD:EE:01"); err == nil {
		t.Error("forgot a host without BlueZ")
	}
	if err := k.Type(t.Context(), "a", "us", 30); !errors.Is(err, ErrNotConnected) {
		t.Errorf("typed to nobody: %v", err)
	}
	if _, err := Open(f.Connect(t), "deck", "", t.Logf); !errors.Is(err, ErrNoAdapter) {
		t.Errorf("opened without BlueZ: %v", err)
	}
}

// TestGATTAsAHostSeesIt reads and writes the keyboard's characteristics as
// a host does through BlueZ, against the HID over GATT profile and the HID
// service (HIDS 1.0): the HID Information is HID 1.11, no country, normally
// connectable; the Protocol Mode starts at the report protocol (1) and
// takes the boot one (0); input reports take no writes; the battery is
// full; the Advertisement and Agent take BlueZ's Release.
func TestGATTAsAHostSeesIt(t *testing.T) {
	f := bluetest.Start(t)
	k, err := Open(f.Connect(t), "deck", "", t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	read := func(p dbus.ObjectPath) []byte {
		t.Helper()
		var v []byte
		if err := f.Keyboard(p).Call(charIface+".ReadValue", 0, map[string]dbus.Variant{}).Store(&v); err != nil {
			t.Fatalf("reading %s: %v", p, err)
		}
		return v
	}
	write := func(p dbus.ObjectPath, v []byte) error {
		return f.Keyboard(p).Call(charIface+".WriteValue", 0, v, map[string]dbus.Variant{}).Err
	}
	hid := dbus.ObjectPath(root + "/hid")
	if v := read(hid + "/info"); !slices.Equal(v, []byte{0x11, 0x01, 0x00, 0x02}) {
		t.Errorf("HID Information: %x", v)
	}
	if v := read(root + "/battery/level"); !slices.Equal(v, []byte{100}) {
		t.Errorf("battery level: %v", v)
	}
	if v := read(hid + "/protocol"); !slices.Equal(v, []byte{1}) {
		t.Errorf("protocol mode at the start: %v", v)
	}
	if err := write(hid+"/protocol", []byte{0}); err != nil {
		t.Fatal(err)
	}
	if v := read(hid + "/protocol"); !slices.Equal(v, []byte{0}) {
		t.Errorf("protocol mode after the host chose the boot one: %v", v)
	}
	if err := write(hid+"/control", []byte{0}); err != nil {
		t.Errorf("HID Control Point, suspend: %v", err)
	}
	if err := write(hid+"/report", []byte{1}); err == nil {
		t.Error("the input report took a write")
	}
	if err := write(hid+"/boot_input", []byte{1}); err == nil {
		t.Error("the boot input report took a write")
	}
	var desc []byte
	if err := f.Keyboard(hid+"/report/ref").Call(descIface+".ReadValue", 0, map[string]dbus.Variant{}).Store(&desc); err != nil || !slices.Equal(desc, []byte{0, 1}) {
		t.Errorf("the input report's reference: %x %v", desc, err)
	}
	for _, c := range []struct {
		path   dbus.ObjectPath
		method string
	}{{root + "/advertisement", advIface + ".Release"}, {root + "/agent", agentIface + ".Release"}} {
		if err := f.Keyboard(c.path).Call(c.method, 0).Err; err != nil {
			t.Errorf("%s: %v", c.method, err)
		}
	}
}

// TestAgentWithoutDisplay: the keyboard pairs with no input and no output
// (it registers NoInputNoOutput), so BlueZ asking it for a PIN or a
// passkey is refused, and showing one is taken and ignored.
func TestAgentWithoutDisplay(t *testing.T) {
	f := bluetest.Start(t)
	k, err := Open(f.Connect(t), "deck", "", t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	if err := k.Visible(time.Minute); err != nil {
		t.Fatal(err)
	}
	ag := f.Keyboard(root + "/agent")
	dev := dbus.ObjectPath("/org/bluez/hci0/dev_AA")
	if err := ag.Call(agentIface+".RequestPinCode", 0, dev).Err; err == nil {
		t.Error("a PIN was given")
	}
	if err := ag.Call(agentIface+".RequestPasskey", 0, dev).Err; err == nil {
		t.Error("a passkey was given")
	}
	if err := ag.Call(agentIface+".DisplayPinCode", 0, dev, "0000").Err; err != nil {
		t.Errorf("DisplayPinCode: %v", err)
	}
	if err := ag.Call(agentIface+".DisplayPasskey", 0, dev, uint32(123456), uint16(0)).Err; err != nil {
		t.Errorf("DisplayPasskey: %v", err)
	}
}

// TestPairingCancelled: BlueZ cancelling a pairing the user is asked about
// ends it as a no.
func TestPairingCancelled(t *testing.T) {
	f := bluetest.Start(t)
	k, err := Open(f.Connect(t), "deck", t.TempDir(), t.Logf)
	if err != nil {
		t.Fatal(err)
	}
	defer k.Close()
	asked := make(chan Host, 1)
	k.mu.Lock()
	k.asked = func(h Host) { asked <- h }
	k.mu.Unlock()
	tv := dbus.ObjectPath("/org/bluez/hci0/dev_AA")
	f.AddDevice(tv, "TV", "AA:BB:CC:DD:EE:01", false)
	if err := k.Visible(time.Minute); err != nil {
		t.Fatal(err)
	}
	ag := f.Keyboard(root + "/agent")
	call := ag.Go(agentIface+".RequestConfirmation", 0, nil, tv, uint32(1))
	<-asked
	if err := ag.Call(agentIface+".Cancel", 0).Err; err != nil {
		t.Fatal(err)
	}
	if err := (<-call.Done).Err; err == nil {
		t.Error("a cancelled pairing went through")
	}
	if f.Trusted(tv) {
		t.Error("a cancelled device is trusted")
	}
}
