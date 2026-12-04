// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

//go:build linux

package peripheral

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"github.com/godbus/dbus/v5"

	"github.com/HunterEwok/cbb/internal/blekeyboard"
	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/group"
	"github.com/HunterEwok/cbb/internal/keyboard"
)

// This computer as a Bluetooth keyboard (docs/roadmap.md, item 25, way 3;
// internal/blekeyboard; keyboard_other.go elsewhere): on Linux the host registers a BLE keyboard
// with BlueZ when its user turned it on with cbb keyboard on, types what
// cbb keyboard type gives it, and, when the user sends them there, the
// remote pastes of the group's admins.

// BusDialer connects to the bus BlueZ is on.
type BusDialer = func() (*dbus.Conn, error)

// keyboardState is the Bluetooth keyboard: k is nil while it is off or
// does not run, with why in err.
type keyboardState struct {
	mu   sync.Mutex
	k    *blekeyboard.Keyboard
	conn *dbus.Conn
	err  error
}

// visibleFor is how long cbb keyboard pair makes the keyboard
// discoverable.
const visibleFor = 2 * time.Minute

// keyboardBus connects to the bus BlueZ is on: the system bus, or the
// one Host.Bus gives.
func (h *Host) keyboardBus() (*dbus.Conn, error) {
	if h.Bus != nil {
		return h.Bus()
	}
	if h.OS != group.OSLinux {
		return nil, ErrKeyboardOS
	}
	return dbus.ConnectSystemBus()
}

// keyboardName is what a host shows for the keyboard before it pairs:
// "CBB" and this device's name, short enough for an
// advertisement. After pairing a host shows the GAP name, the computer's
// Bluetooth name.
func (h *Host) keyboardName() string {
	// "CBB", as everything a user sees but does not type, and
	// the computer's name, within the 29 bytes a scan response leaves for it.
	name := "CBB " + h.Name
	for len(name) > 29 {
		_, n := utf8.DecodeLastRuneInString(name)
		name = name[:len(name)-n]
	}
	return strings.TrimSpace(name)
}

// ApplyKeyboard opens the keyboard when it is on in the settings and closes
// it when it is off. The reason it does not run is kept for the status.
func (h *Host) ApplyKeyboard() error {
	set, err := blekeyboard.Load(h.Dir)
	if err != nil {
		return fmt.Errorf("reading the keyboard settings: %w", err)
	}
	h.kbd.mu.Lock()
	defer h.kbd.mu.Unlock()
	if !set.On {
		h.closeKeyboardLocked()
		h.kbd.err = nil
		return nil
	}
	if h.kbd.k != nil {
		return nil
	}
	conn, err := h.keyboardBus()
	if err == nil {
		var k *blekeyboard.Keyboard
		if k, err = blekeyboard.Open(conn, h.keyboardName(), h.Dir, h.Logf); err == nil {
			h.kbd.k, h.kbd.conn, h.kbd.err = k, conn, nil
			h.Logf("cbb: this computer is a Bluetooth keyboard")
			return nil
		}
		_ = conn.Close()
	}
	h.kbd.err = err
	h.Logf("cbb: the Bluetooth keyboard: %v", err)
	return err
}

func (h *Host) closeKeyboardLocked() {
	if h.kbd.k == nil {
		return
	}
	h.kbd.k.Close()
	_ = h.kbd.conn.Close()
	h.kbd.k, h.kbd.conn = nil, nil
}

// closeKeyboard takes the keyboard off BlueZ.
func (h *Host) closeKeyboard() {
	h.kbd.mu.Lock()
	defer h.kbd.mu.Unlock()
	h.closeKeyboardLocked()
}

// openKeyboard returns the running keyboard, opening it again when it
// could not open before (Bluetooth was off), or why there is none.
func (h *Host) openKeyboard() (*blekeyboard.Keyboard, error) {
	h.kbd.mu.Lock()
	k := h.kbd.k
	h.kbd.mu.Unlock()
	if k != nil {
		return k, nil
	}
	if err := h.ApplyKeyboard(); err != nil {
		return nil, err
	}
	h.kbd.mu.Lock()
	defer h.kbd.mu.Unlock()
	if h.kbd.k == nil {
		return nil, errors.New("the Bluetooth keyboard is off here; its user turns it on with cbb keyboard on")
	}
	return h.kbd.k, nil
}

// Keyboard serves cbb keyboard: on with the settings, off, pair (visible
// for a while), type (the payload), or the status with no name.
func (h *Host) Keyboard(ctx context.Context, m *control.Message) error {
	if h.Bus == nil && h.OS != group.OSLinux {
		return ErrKeyboardOS
	}
	set, err := blekeyboard.Load(h.Dir)
	if err != nil {
		return err
	}
	switch m.Name {
	case "":
		return nil
	case "on":
		if k := m.Keyboard; k != nil {
			if k.Layout != "" {
				if !keyboard.Layout(k.Layout).Known() {
					return fmt.Errorf("the layout is us or ru, not %q", k.Layout)
				}
				set.Layout = keyboard.Layout(k.Layout)
			}
			if k.Rate != 0 {
				if k.Rate < blekeyboard.MinRate || k.Rate > blekeyboard.MaxRate {
					return fmt.Errorf("the rate is %d to %d characters a second", blekeyboard.MinRate, blekeyboard.MaxRate)
				}
				set.Rate = k.Rate
			}
			set.Pastes = k.Pastes
		}
		set.On = true
	case "off":
		set = blekeyboard.Settings{}
	case "pair":
		k, err := h.openKeyboard()
		if err != nil {
			return err
		}
		return k.Visible(visibleFor)
	case "accept", "refuse":
		k, err := h.openKeyboard()
		if err != nil {
			return err
		}
		return k.Answer(m.Device, m.Name == "accept")
	case "forget":
		k, err := h.openKeyboard()
		if err != nil {
			return err
		}
		return k.Forget(m.Device)
	case "type":
		k, err := h.openKeyboard()
		if err != nil {
			return err
		}
		text := strings.ReplaceAll(string(m.Payload), "\r\n", "\n")
		return k.Type(ctx, text, set.Layout, set.Rate)
	default:
		return fmt.Errorf("cbb keyboard takes on, off, pair, accept, refuse, forget or type, not %q", m.Name)
	}
	if err := blekeyboard.Save(h.Dir, set); err != nil {
		return fmt.Errorf("saving the keyboard settings: %w", err)
	}
	h.Logf("cbb: the Bluetooth keyboard is %s here (layout %s, rate %d, pastes %v)", m.Name, set.Layout, set.Rate, set.Pastes)
	err = h.ApplyKeyboard()
	if m.Name == "on" && err != nil {
		return fmt.Errorf("the keyboard is on, but it does not run yet: %w", err)
	}
	return nil
}

// NextKeyboardLayout switches the keyboard to the next layout, at an
// admin's quick action, for a device whose own layout the user just
// switched: the keys mean other letters there now.
func (h *Host) NextKeyboardLayout() error {
	if h.Bus == nil && h.OS != group.OSLinux {
		return &Refusal{Reason: ErrKeyboardOS.Error()}
	}
	set, err := blekeyboard.Load(h.Dir)
	if err != nil {
		return err
	}
	if !set.On {
		return &Refusal{Reason: "the Bluetooth keyboard is off here: sudo cbb keyboard on"}
	}
	i := slices.Index(keyboard.Layouts, set.Layout)
	set.Layout = keyboard.Layouts[(i+1)%len(keyboard.Layouts)]
	if err := blekeyboard.Save(h.Dir, set); err != nil {
		return fmt.Errorf("saving the keyboard settings: %w", err)
	}
	h.Logf("cbb: the Bluetooth keyboard types in the layout %s now", set.Layout)
	return nil
}

// KeyboardStatus describes the keyboard for cbb status: nil where there is
// none and it was never turned on.
func (h *Host) KeyboardStatus() *control.Keyboard {
	set, err := blekeyboard.Load(h.Dir)
	if err != nil {
		return &control.Keyboard{Problem: err.Error()}
	}
	if h.OS != group.OSLinux && h.Bus == nil {
		return nil
	}
	st := &control.Keyboard{On: set.On, Layout: string(set.Layout), Rate: set.Rate, Pastes: set.Pastes}
	h.kbd.mu.Lock()
	k, kerr := h.kbd.k, h.kbd.err
	h.kbd.mu.Unlock()
	switch {
	case k != nil:
		st.Connected = k.Connected()
		if t := k.VisibleUntil(); !t.IsZero() {
			st.VisibleUntilMS = t.UnixMilli()
		}
		if a, ok := k.Asking(); ok {
			st.Asking = &control.KeyboardHost{Name: a.Name, Address: a.Address}
		}
		if hosts, err := k.Hosts(); err == nil {
			for _, x := range hosts {
				st.Hosts = append(st.Hosts, control.KeyboardHost{Name: x.Name, Address: x.Address})
			}
		}
	case set.On && kerr != nil:
		st.Problem = kerr.Error()
	}
	return st
}

// keyboardPastes is whether remote pastes go to the keyboard's host.
func (h *Host) keyboardPastes() bool {
	k, err := blekeyboard.Load(h.Dir)
	return err == nil && k.On && k.Pastes
}

// keyboardPaste types a remote paste on the keyboard's host, when the user
// sends pastes there; ok is false when they go to this computer's screen.
// Keys go straight in there, so a line break presses Enter: a text with
// one is refused unless the user allowed Enter. The answer is done once
// typing starts, as a long text takes longer than the sender waits; typing
// stops when still says the paste may no longer go on, or the user turns
// the keyboard's pastes off.
func (h *Host) keyboardPaste(text string, enter, bodyEnter bool, still func() bool) (Result, bool) {
	set, err := blekeyboard.Load(h.Dir)
	if err != nil || !set.On || !set.Pastes {
		return Result{}, false
	}
	res := Result{Status: Refused}
	if strings.Contains(text, "\n") && !enter {
		res.Reason = "the text has a line break, which the Bluetooth keyboard types as Enter, and this device takes pastes without Enter only; send it as one line"
		return res, true
	}
	if bodyEnter {
		text += "\n"
	}
	k, err := h.openKeyboard()
	if err == nil {
		err = k.Check(text, set.Layout)
	}
	var refusal *blekeyboard.Refusal
	switch {
	case errors.As(err, &refusal):
		res.Reason = refusal.Reason
		return res, true
	case err != nil:
		res.Status, res.Reason = Failed, err.Error()
		return res, true
	}
	on := func() bool {
		set, err := blekeyboard.Load(h.Dir)
		return err == nil && set.On && set.Pastes && still()
	}
	if !h.typeLater("the Bluetooth keyboard", on, func(ctx context.Context) error { return k.Type(ctx, text, set.Layout, set.Rate) }) {
		res.Reason = "the Bluetooth keyboard is still typing the last paste; send this one when it is done"
		return res, true
	}
	return Result{Status: Done}, true
}
