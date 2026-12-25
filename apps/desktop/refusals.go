// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"fmt"
	"log"
	"slices"

	"github.com/HunterEwok/cbb/internal/control"
)

// The commands this computer refused for a switch its user can turn on
// here (docs/apps.md, "Refused commands"): the service keeps each as a
// notice of kind refused, the window shows it with Allow, and a new one is
// also a notification with Allow, as it needs the user. Nothing else the
// tray does is a notification: routine work tells nobody.

// refusalCategory is the notifications' category with the Allow button.
const (
	refusalCategory = "refused"
	refusalAllow    = "allow"
)

// A notifier shows and takes back the system's notifications; the tests put
// a stand-in here.
type notifier interface {
	send(id, body string, allow bool, data map[string]any) error
	remove(id string)
}

// liftable tells the words whose switch Allow turns on here: remote paste,
// Enter, the console and the hub. A quick action is turned on with sudo cbb
// action enable, and an app that is closed cannot be opened from itself.
func liftable(why string) bool {
	return slices.Contains([]string{"paste_off", "enter_off", "console_off", "hub_off"}, why)
}

// refusalText is a refusal in a sentence, with the sender by name.
func (d *Desk) refusalText(n control.Notice) string {
	by, _ := n.Args["by"].(string)
	why, _ := n.Args["why"].(string)
	switch why {
	case "paste_off":
		return fmt.Sprintf(d.T("%s tried to paste here, and remote paste is off on this computer."), by)
	case "enter_off":
		return fmt.Sprintf(d.T("%s tried to paste with Enter or line breaks, which this computer does not take."), by)
	case "console_off":
		return fmt.Sprintf(d.T("%s tried to paste into a text console, and pasting into consoles is off on this computer."), by)
	case "app_closed":
		return fmt.Sprintf(d.T("%s tried to paste here while the CBB app was closed. Keep it open to take pastes."), by)
	case "hub_off":
		return fmt.Sprintf(d.T("%s tried to make this computer a hub, and other devices may not do that here yet."), by)
	case "action_off":
		return fmt.Sprintf(d.T("%s asked for a quick action that is off here. Turn it on with sudo cbb action enable."), by)
	case "action_key_in_file":
		return fmt.Sprintf(d.T("%s asked for a quick action that runs here only for devices whose keys are in hardware."), by)
	}
	return fmt.Sprintf(d.T("This computer refused a command from %s."), by)
}

// notifyRefusals posts a notification for each refusal not posted before,
// and takes back those whose notice is gone (allowed, or hidden here or in
// the window).
func (d *Desk) notifyRefusals(st *control.Status) {
	if d.notes == nil {
		return
	}
	now := map[string]control.Notice{}
	if st != nil {
		for _, n := range st.Notices {
			if n.Kind == "refused" {
				now[n.ID] = n
			}
		}
	}
	d.mu.Lock()
	if d.notified == nil {
		d.notified = map[string]bool{}
	}
	var gone []string
	var fresh []control.Notice
	for id := range d.notified {
		if _, ok := now[id]; !ok {
			gone = append(gone, id)
			delete(d.notified, id)
		}
	}
	for id, n := range now {
		if !d.notified[id] {
			d.notified[id] = true
			fresh = append(fresh, n)
		}
	}
	d.mu.Unlock()
	for _, id := range gone {
		d.notes.remove(id)
	}
	for _, n := range fresh {
		why, _ := n.Args["why"].(string)
		if err := d.notes.send(n.ID, d.refusalText(n), liftable(why), map[string]any{"notice": n.ID, "why": why}); err != nil {
			log.Printf("notification: %v", err)
		}
	}
}

// Lift is Allow on a refusal, in the window or its notification: it turns
// its switch on, which the service confirms with the user, and the service
// then forgets the refusal.
func (d *Desk) Lift(why, id string) {
	d.mu.Lock()
	var p control.Paste
	if d.status != nil && d.status.Paste != nil {
		p = *d.status.Paste
	}
	d.mu.Unlock()
	switch why {
	case "paste_off":
		d.SetPaste(true, p.Enter, p.Console)
	case "enter_off":
		d.SetPaste(true, true, p.Console)
	case "console_off":
		d.SetPaste(true, p.Enter, true)
	case "hub_off":
		d.SetHubAllow(true)
	default:
		d.Open()
	}
}

// SetPaste turns remote paste on this computer on or off, with Enter and
// the text console, as cbb paste-receive does.
func (d *Desk) SetPaste(on, enter, console bool) {
	d.mu.Lock()
	noLockCheck := d.status != nil && d.status.Paste != nil && d.status.Paste.NoLockCheck
	d.mu.Unlock()
	if !on {
		d.admin([]string{"paste-receive", "off"}, false, "")
		return
	}
	args := []string{"paste-receive", "on"}
	if enter {
		args = append(args, "-enter")
	}
	if console {
		args = append(args, "-console")
	}
	if noLockCheck {
		args = append(args, "-no-lock-check")
	}
	d.admin(args, false, "")
}

// SetHubAllow turns the Hub setting on or off, as cbb global hub allow
// does: on, this computer is one of the group's hubs while sync over the
// internet is on here.
func (d *Desk) SetHubAllow(on bool) {
	d.admin([]string{"global", "hub", "allow", map[bool]string{true: "on", false: "off"}[on]}, false, "")
}
