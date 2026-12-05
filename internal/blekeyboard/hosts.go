// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package blekeyboard

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"github.com/godbus/dbus/v5"

	"github.com/HunterEwok/cbb/internal/atomicfile"
)

// A host that forgot the keyboard (reset, or "Forget" on its side) cannot
// pair again while BlueZ keeps the old bond here: BlueZ starts encryption
// with the old key, the host answers that it has none, and the connection
// drops each time. So the keyboard remembers the hosts that read its
// characteristics (BlueZ names the device in a read's options), and when
// one of them is disconnected for failed authentication, it forgets that
// bond, and the host can pair again. Only those hosts: never another of
// the computer's own Bluetooth devices. BlueZ says why a device was
// disconnected from 5.82; with an older BlueZ the user removes the bond
// (bluetoothctl remove ADDRESS).

const (
	hostsFile    = "keyboard-hosts"
	deviceIface  = "org.bluez.Device1"
	reasonAuth   = "org.bluez.Reason.Authentication"
	maxKeptHosts = 16
)

// loadHosts reads the hosts kept in dir.
func loadHosts(dir string) []dbus.ObjectPath {
	if dir == "" {
		return nil
	}
	var hosts []dbus.ObjectPath
	if b, err := os.ReadFile(filepath.Join(dir, hostsFile)); err == nil {
		if json.Unmarshal(b, &hosts) != nil {
			hosts = nil // a broken file starts over
		}
	}
	return hosts
}

// sawHost remembers the device that read a characteristic, from the
// options of the read.
func (k *Keyboard) sawHost(opts map[string]dbus.Variant) {
	p, ok := opts["device"].Value().(dbus.ObjectPath)
	if !ok || !p.IsValid() {
		return
	}
	k.mu.Lock()
	if slices.Contains(k.hosts, p) {
		k.mu.Unlock()
		return
	}
	k.hosts = append(k.hosts, p)
	if len(k.hosts) > maxKeptHosts {
		k.hosts = k.hosts[len(k.hosts)-maxKeptHosts:]
	}
	hosts := slices.Clone(k.hosts)
	k.mu.Unlock()
	k.saveHosts(hosts)
}

func (k *Keyboard) saveHosts(hosts []dbus.ObjectPath) {
	if k.dir == "" {
		return
	}
	b, err := json.Marshal(hosts)
	if err == nil {
		err = atomicfile.Write(filepath.Join(k.dir, hostsFile), b, 0o600)
	}
	if err != nil {
		k.logf("cbb: keyboard: keeping its hosts: %v", err)
	}
}

// watchDisconnects forgets the bond of a host whose connection failed
// authentication, until the keyboard closes. Only BlueZ says so: any
// program on the system bus may send a signal of that name.
func (k *Keyboard) watchDisconnects() {
	match := []dbus.MatchOption{dbus.WithMatchSender(bluezBus), dbus.WithMatchInterface(deviceIface), dbus.WithMatchMember("Disconnected")}
	if err := k.conn.AddMatchSignal(match...); err != nil {
		k.logf("cbb: keyboard: watching for hosts that forgot it: %v", err)
		return
	}
	ch := make(chan *dbus.Signal, 8)
	done := make(chan struct{})
	k.conn.Signal(ch)
	// The library closes ch itself when the connection closes, so only
	// done ends the loop here: closing ch again would panic.
	k.stopWatch = func() {
		k.conn.RemoveSignal(ch)
		_ = k.conn.RemoveMatchSignal(match...)
		close(done)
	}
	go func() {
		for {
			var sig *dbus.Signal
			select {
			case <-done:
				return
			case s, ok := <-ch:
				if !ok {
					return
				}
				sig = s
			}
			if sig.Name != deviceIface+".Disconnected" || len(sig.Body) == 0 {
				continue
			}
			if reason, _ := sig.Body[0].(string); reason == reasonAuth && k.fromBlueZ(sig.Sender) {
				k.forgetHost(sig.Path)
			}
		}
	}()
}

// fromBlueZ tells whether sender, a unique bus name, is the one that owns
// BlueZ's name now. The match above filters by the sender too, but the
// library hands every signal of the connection to every channel.
func (k *Keyboard) fromBlueZ(sender string) bool {
	var owner string
	err := k.conn.BusObject().Call("org.freedesktop.DBus.GetNameOwner", 0, bluezBus).Store(&owner)
	return err == nil && owner != "" && owner == sender
}

// forgetHost removes the bond with the device at p, when it is one of the
// keyboard's hosts.
func (k *Keyboard) forgetHost(p dbus.ObjectPath) {
	k.mu.Lock()
	i := slices.Index(k.hosts, p)
	if i < 0 {
		k.mu.Unlock()
		return
	}
	k.hosts = slices.Delete(k.hosts, i, i+1)
	hosts := slices.Clone(k.hosts)
	k.mu.Unlock()
	k.saveHosts(hosts)
	name := string(p)
	if v, err := k.conn.Object(bluezBus, p).GetProperty(deviceIface + ".Alias"); err == nil {
		if s, ok := v.Value().(string); ok {
			name = s
		}
	}
	if err := k.conn.Object(bluezBus, k.adapter).Call(adapterIface+".RemoveDevice", 0, p).Err; err != nil {
		k.logf("cbb: keyboard: %s has forgotten this keyboard, and its old pairing could not be removed here: %v", name, err)
		return
	}
	k.logf("cbb: keyboard: %s had forgotten this keyboard; its old pairing is gone here too, so it can pair again (cbb keyboard pair)", name)
}

// Hosts are the devices bonded with the keyboard: those that read its
// characteristics or that the user let pair, as BlueZ knows them now.
func (k *Keyboard) Hosts() ([]Host, error) {
	devs, err := k.bondedHosts()
	if err != nil {
		return nil, err
	}
	hosts := make([]Host, 0, len(devs))
	for _, d := range devs {
		hosts = append(hosts, d.host)
	}
	return hosts, nil
}

type bonded struct {
	dev  dbus.ObjectPath
	host Host
}

func (k *Keyboard) bondedHosts() ([]bonded, error) {
	var objs map[dbus.ObjectPath]map[string]map[string]dbus.Variant
	if err := k.conn.Object(bluezBus, "/").Call(objectManager+".GetManagedObjects", 0).Store(&objs); err != nil {
		return nil, fmt.Errorf("asking BlueZ for its devices: %w", err)
	}
	k.mu.Lock()
	mine := slices.Clone(k.hosts)
	if k.paired != "" && !slices.Contains(mine, k.paired) {
		mine = append(mine, k.paired)
	}
	k.mu.Unlock()
	var out []bonded
	for _, dev := range mine {
		props, ok := objs[dev][deviceIface]
		if !ok {
			continue
		}
		if paired, _ := props["Paired"].Value().(bool); !paired {
			continue
		}
		out = append(out, bonded{dev, hostOf(dev, props)})
	}
	slices.SortFunc(out, func(a, b bonded) int { return strings.Compare(a.host.Address, b.host.Address) })
	return out, nil
}

// Forget removes the bond with the keyboard's host at address: never a
// bond of another of the computer's Bluetooth devices.
func (k *Keyboard) Forget(address string) error {
	devs, err := k.bondedHosts()
	if err != nil {
		return err
	}
	for _, d := range devs {
		if !strings.EqualFold(d.host.Address, address) {
			continue
		}
		if err := k.conn.Object(bluezBus, k.adapter).Call(adapterIface+".RemoveDevice", 0, d.dev).Err; err != nil {
			return fmt.Errorf("removing the pairing with %s: %w", d.host.Name, err)
		}
		k.mu.Lock()
		k.hosts = slices.DeleteFunc(k.hosts, func(p dbus.ObjectPath) bool { return p == d.dev })
		if k.paired == d.dev {
			k.paired = ""
		}
		hosts := slices.Clone(k.hosts)
		k.mu.Unlock()
		k.saveHosts(hosts)
		k.logf("cbb: keyboard: forgot %s (%s)", d.host.Name, d.host.Address)
		return nil
	}
	return fmt.Errorf("no device paired with the keyboard has the address %s", address)
}
