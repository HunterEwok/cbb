// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

package main

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"log"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"sync"
	"time"

	"github.com/HunterEwok/cbb/internal/control"
	"github.com/HunterEwok/cbb/internal/version"
	"github.com/wailsapp/wails/v3/pkg/application"
)

// Desk is what the window and the tray know of the service on this
// computer: its status and the group's devices, read from the control
// socket. Its exported methods are what the window calls.
type Desk struct {
	app    *application.App
	window *application.WebviewWindow
	tray   *application.SystemTray
	// trayState is the glyph the tray shows now (trayState).
	trayState string

	socket       string
	lang         string
	tr           map[string]string
	settingsPath string

	// settingsMu orders the writes of desktop.json.
	settingsMu sync.Mutex

	mu       sync.Mutex
	settings Settings
	status   *control.Status
	devices  []control.Device
	arranged []Item // the tiles as the member keeps them (view)
	custom   bool
	problem  string
	message  string
	busy     bool
	// acting holds the action running now; the next one waits for it.
	acting sync.Mutex

	// notes shows the refusals' notifications (refusals.go), nil until
	// the app runs; notified are the notices shown so.
	notes    notifier
	notified map[string]bool

	// pairing is the code of the joining under way (pairing.go), "" when
	// none; pairingAdds whether it adds a device, not this computer.
	pairing     string
	pairingAdds bool

	// invitePath and answersPath are the files of the invitation open now
	// (invite.go), "" when none; inviteCancelled whether the window
	// cancelled it.
	invitePath      string
	answersPath     string
	inviteCancelled bool
	// inviteSeen is the invitation whose end inviteEndsMs is, counted
	// from when the window first read it.
	inviteSeen   string
	inviteEndsMs int64

	// joinPath is the file of a join by invitation under way (join.go),
	// "" when none; joinCancelled whether the window gave it up.
	joinPath      string
	joinCancelled bool
	// newGroup is the code of the group being made (newgroup.go), "" when
	// none.
	newGroup string

	// ask is what the window asks for next, once it reads it (TakeAsk):
	// the tray's Settings, or the question before sync over the internet.
	ask string
}

// State is the window's whole picture, read again every few seconds.
type State struct {
	Lang     string           `json:"lang"`
	Problem  string           `json:"problem,omitempty"`
	Status   *control.Status  `json:"status,omitempty"`
	Devices  []control.Device `json:"devices"`
	Busy     bool             `json:"busy"`
	Message  string           `json:"message,omitempty"`
	Settings Settings         `json:"settings"`
	Version  string           `json:"version"`
	// Arranged is the devices and collections, this computer among them,
	// in the user's order as the member keeps it (view); Custom whether the
	// user changed the order, which Back to the group's order undoes.
	Arranged []Item `json:"arranged"`
	Custom   bool   `json:"custom"`
	// ShowDetails is whether messages show the error underneath, as
	// Settings.Details or else the build sets it.
	ShowDetails bool `json:"show_details"`
	// Languages are the languages the window speaks, by their codes, and
	// AtLogin whether the tray app starts with each sign-in.
	Languages []string `json:"languages"`
	AtLogin   bool     `json:"at_login"`
}

// Settings are the window's choices, kept in the user's configuration
// folder.
type Settings struct {
	Theme      string `json:"theme"`      // a name in tokens.js; "" for the default theme, the first there
	Appearance string `json:"appearance"` // system, dark or light
	Layout     string `json:"layout"`     // tiles, list or orbit
	// Details shows the error underneath each message; nil follows the
	// build and CBB_DEBUG (showDetails).
	Details *bool `json:"details,omitempty"`
	// Lang is the language the user picked, "" for the system's.
	Lang string `json:"lang,omitempty"`
	// Advanced shows the advanced settings: why the computer does not
	// sync, and making a device the hub.
	Advanced bool `json:"advanced,omitempty"`
	// JoinNoticeHidden skips the notice of what this computer allows once
	// it joins, which Don't show again ticked hides.
	JoinNoticeHidden bool `json:"join_notice_hidden,omitempty"`
}

// NewDesk reads the settings and the language; it reaches the service only
// when asked.
func NewDesk() *Desk {
	d := &Desk{socket: control.SocketPath(), settings: Settings{Appearance: "system", Layout: "tiles"}}
	if dir, err := os.UserConfigDir(); err == nil {
		d.settingsPath = filepath.Join(dir, "cbb", "desktop.json")
		if data, err := os.ReadFile(d.settingsPath); err == nil {
			if err := json.Unmarshal(data, &d.settings); err != nil {
				log.Printf("settings: %v", err)
			}
		}
	}
	d.lang = pickLang(d.settings.Lang)
	d.tr = translations(d.lang)
	cbbLang.Store(d.lang)
	return d
}

// T translates an English text into the user's language.
// translated is s in the window's language, and whether the window can
// show it: its catalog has s, or the window is in English.
func (d *Desk) translated(s string) (string, bool) {
	d.mu.Lock()
	defer d.mu.Unlock()
	if t, ok := d.tr[s]; ok {
		return t, true
	}
	return s, d.lang == "" || d.lang == "en"
}

func (d *Desk) T(s string) string {
	d.mu.Lock()
	t, ok := d.tr[s]
	d.mu.Unlock()
	if ok {
		return t
	}
	return s
}

// State reads the service again and returns what the window shows.
func (d *Desk) State() State {
	d.refresh()
	return d.snapshot()
}

func (d *Desk) snapshot() State {
	details := d.showDetails()
	d.mu.Lock()
	defer d.mu.Unlock()
	st := State{Lang: d.lang, Problem: d.problem, Status: d.status, Devices: d.devices, Busy: d.busy,
		Message: d.message, Settings: d.settings, Version: version.String(), ShowDetails: details,
		Languages: languages(), AtLogin: atLogin()}
	if st.Devices == nil {
		st.Devices = []control.Device{} // the window takes null for no list
	}
	if d.status != nil && d.status.Group != "" {
		st.Arranged, st.Custom = d.arranged, d.custom
	}
	return st
}

// Arrange makes a change to the arrangement of the tiles, which the member
// keeps; one that does not fit leaves it as it was and says so.
func (d *Desk) Arrange(op ArrangeOp) {
	raw, err := json.Marshal(op)
	if err != nil {
		return
	}
	m, _, err := d.requestHeader(control.Header{Op: control.OpArrange, Arrange: raw}, nil)
	var devices []control.Device
	var items []Item
	var custom bool
	if err == nil {
		devices, items, custom, err = readView(m.View)
	}
	if err != nil {
		msg := d.T("The tiles stay as they were: that change does not fit.")
		if d.showDetails() {
			msg += "\n\n" + err.Error()
		}
		log.Printf("arrange: %v", err)
		d.mu.Lock()
		d.message = msg
		d.mu.Unlock()
		return
	}
	d.mu.Lock()
	d.devices, d.arranged, d.custom, d.message = devices, items, custom, ""
	d.mu.Unlock()
}

func (d *Desk) refresh() {
	var st *control.Status
	var devices []control.Device
	var items []Item
	var custom bool
	m, _, err := d.request(control.OpStatus, nil)
	if err == nil {
		st = m.Status
		if st != nil && st.Group != "" {
			var vm *control.Message
			if vm, _, err = d.request(control.OpView, nil); err == nil {
				devices, items, custom, err = readView(vm.View)
			}
		}
	}
	// describe reads the settings under d.mu, so it runs before the lock.
	problem := ""
	if err != nil {
		problem = d.describe(err)
	}
	d.mu.Lock()
	defer d.mu.Unlock()
	if err != nil {
		d.problem = problem
		return
	}
	d.problem, d.status, d.devices, d.arranged, d.custom = "", st, devices, items, custom
	go d.notifyRefusals(st)
}

// request sends one request on its own connection and returns the answer
// and its payload.
func (d *Desk) request(op string, payload []byte) (*control.Message, []byte, error) {
	return d.requestHeader(control.Header{Op: op}, payload)
}

// requestHeader is request with a whole header.
func (d *Desk) requestHeader(h control.Header, payload []byte) (*control.Message, []byte, error) {
	c, err := control.Dial(d.socket)
	if err != nil {
		return nil, nil, err
	}
	defer c.Close()
	_ = c.SetDeadline(time.Now().Add(10 * time.Second))
	m, err := c.Do(&control.Message{Header: h, Payload: payload})
	if err != nil {
		return nil, nil, err
	}
	return m, m.Payload, nil
}

// Rename, Remove, MakeAdmin, TakeAdmin, MakeHub, StopHub, SetAway and SetSync change the group:
// cbb does them as the administrator (admin_*.go), after the system asks.
func (d *Desk) Rename(id, name string) { d.admin([]string{"rename", id, name}, false, "Renamed.") }
func (d *Desk) Remove(id string)       { d.admin([]string{"remove", id}, false, "Removed from the group.") }
func (d *Desk) MakeAdmin(id string) {
	d.admin([]string{"admin", id}, false, "It is an admin now.")
}
func (d *Desk) TakeAdmin(id string) {
	d.admin([]string{"admin", "-revoke", id}, false, "It is no admin any more: it stays in the group.")
}

// Leave takes this computer out of its group (cbb leave): its keys and the
// group's files go, its settings stay, and it may join again. The main
// device of a group with other devices closes the group instead (cbb leave
// -close), after the window named them, and stays in it so that those that
// were off learn it. It answers true when the key that closes the group is
// gone from this computer for good, and nothing changed: the window then
// asks about LeaveWithoutClosing.
func (d *Desk) Leave(closing bool) (keysGone bool) {
	if !closing {
		d.admin([]string{"leave", "-yes"}, false, leftGroup)
		return false
	}
	details := d.showDetails()
	d.act(func() (string, error) {
		err := adminRun([]string{"leave", "-close", "-yes"}, "", details)
		if keysGone = errors.Is(err, errKeysGone); keysGone {
			return "", nil
		}
		return d.T("The group is closed. Keep this device on until the others have all been on, then leave the group."), err
	})
	return keysGone
}

// LeaveWithoutClosing takes this computer, the group's main device whose key
// for closing it is gone, out of the group, which stays with the others
// (cbb leave -without-closing).
func (d *Desk) LeaveWithoutClosing() {
	d.admin([]string{"leave", "-without-closing", "-yes"}, false, leftGroup)
}

const leftGroup = "Left the group. This computer can join a group again."

// SetTTL sets how long a copy and a secret live in the group (cbb ttl),
// in milliseconds; 0 keeps one as it is.
func (d *Desk) SetTTL(copyMS, secretMS int64) {
	value := func(ms int64) string {
		if ms <= 0 {
			return "-"
		}
		return fmt.Sprintf("%ds", ms/1000)
	}
	d.admin([]string{"ttl", value(copyMS), value(secretMS)}, false, "Saved. Every device of the group follows it.")
}

// SetKeyLevel requires attestation of the main device's and admins' keys
// (proven) or not (hardware), on the root (cbb keys).
func (d *Desk) SetKeyLevel(level string) {
	d.admin([]string{"keys", level}, false, "Saved. Every device of the group follows it.")
}

// MakeHub makes a device a hub of the group for sync over the internet:
// this computer, when id is empty, at the addresses cbb global hub finds as
// it does, turning sync over the internet on with it when awayOn is set (the
// user said yes to the app's question), or with id another computer, to
// which cbb sends a signed hub command; there sync over the internet must be
// on already. A hub that reads the copies is an admin; with forwardOnly a
// computer that is no admin becomes a hub that only passes them on and
// reads none.
func (d *Desk) MakeHub(id string, awayOn, forwardOnly bool) {
	switch {
	case id != "" && forwardOnly:
		d.admin([]string{"global", "hub", "-on", id, "-forward-only"}, false, "It is a hub now that only passes the copies on, and reads none of them.")
	case id != "":
		d.admin([]string{"global", "hub", "-on", id}, false, "It is a hub now.")
	case awayOn:
		d.adminAll("", "It is a hub now.", []string{"global", "on", "-yes"}, []string{"global", "hub"})
	default:
		d.admin([]string{"global", "hub"}, false, "It is a hub now.")
	}
}

// StopHub makes a hub stop being one: this computer, or with id another
// device, to which cbb sends a signed hub command. Its clients go to the
// next hub; the app warned first when there is none.
func (d *Desk) StopHub(id string) {
	args := []string{"global", "hub", "off", "-yes"}
	if id != "" {
		args = []string{"global", "hub", "off", "-on", id, "-yes"}
	}
	d.admin(args, false, "It is no hub any more.")
}

// HomeNetwork takes the networks this computer is on now as ones where
// the group is, as cbb network does as the administrator.
func (d *Desk) HomeNetwork() {
	d.admin([]string{"network"}, false, "This network is trusted now.")
}

// Recover claims the group with its recovery key, typed from the sheet or
// its QR code's text, as cbb recovery does as the administrator with the
// key on its standard input; this computer is the group's main device at
// once. The devices in leave (their IDs) leave the group in the same act;
// with card, secret is the PIN of the YubiKey that holds the key.
func (d *Desk) Recover(secret string, leave []string, card bool) {
	args := []string{"recovery"}
	for _, id := range leave {
		args = append(args, "-leave", id)
	}
	if card {
		args = append(args, "-yubikey")
	}
	d.adminWith(args, strings.TrimSpace(secret)+"\n", "This computer is the group's main device now.")
}

// Update installs the newest signed release the group passed around, as
// cbb update does as the administrator.
func (d *Desk) Update() { d.admin([]string{"update"}, false, "CBB is updated.") }

// SetAway turns sync over the internet on or off; on answers yes to the
// warning the window showed, which cbb asks for.
func (d *Desk) SetAway(on bool) {
	if on {
		d.admin([]string{"global", "on"}, true, "Sync over the internet is on.")
	} else {
		d.admin([]string{"global", "off"}, false, "Sync over the internet is off.")
	}
}

// SetSync turns sync on or off: this computer's with id empty, for forMS
// (0 for until it is turned on again), which needs no administrator as the
// service takes it on the control socket; or on an admin another device's,
// which cbb sends it as a signed command (docs/design.md, "Sync on and off").
func (d *Desk) SetSync(id string, on bool, forMS int64) {
	name := map[bool]string{true: "on", false: "off"}[on]
	if id != "" {
		d.admin([]string{"sync", "-on", id, name}, false, "Sync is set.")
		return
	}
	d.act(func() (string, error) {
		if _, _, err := d.requestHeader(control.Header{Op: control.OpSync, On: &on, ForMS: forMS}, nil); err != nil {
			return "", err
		}
		if on {
			return d.T("Sync is on here: copies go to the group and come from it."), nil
		}
		return d.T("Sync is off here: the clipboard is this computer's own."), nil
	})
}

// Mute, on an admin, keeps a device's copies from the group for forMS, 0
// for until it is unmuted, with a command; Unmute ends it.
// This computer itself goes over the control socket, which the service
// takes for muting or unmuting its own device, so no password is asked.
func (d *Desk) Mute(id string, forMS int64) {
	const done = "It is muted: its copies do not reach the group."
	if h, ok := d.ownMute(id, true, forMS); ok {
		d.plain(h, done)
		return
	}
	args := []string{"mute", "-on", id}
	if forMS > 0 {
		args = append(args, "-for", fmt.Sprintf("%dms", forMS))
	}
	d.admin(args, false, done)
}

func (d *Desk) Unmute(id string) {
	const done = "It is no longer muted."
	if h, ok := d.ownMute(id, false, 0); ok {
		d.plain(h, done)
		return
	}
	d.admin([]string{"unmute", "-on", id}, false, done)
}

// ownMute is the request that mutes or unmutes this computer itself on the
// control socket; false for another device, which takes the administrator.
func (d *Desk) ownMute(id string, on bool, forMS int64) (control.Header, bool) {
	d.mu.Lock()
	me := ""
	if d.status != nil {
		me = d.status.Device
	}
	d.mu.Unlock()
	if me == "" || id != me {
		return control.Header{}, false
	}
	if !on {
		return control.Header{Op: control.OpUnmute, Device: id}, true
	}
	return control.Header{Op: control.OpMute, Device: id, ForMS: forMS}, true
}

// plain sends h on the control socket as an action.
func (d *Desk) plain(h control.Header, done string) {
	d.act(func() (string, error) {
		if _, _, err := d.requestHeader(h, nil); err != nil {
			return "", err
		}
		return d.T(done), nil
	})
}

func (d *Desk) admin(args []string, yes bool, done string) {
	input := ""
	if yes {
		input = "yes\n"
	}
	d.adminWith(args, input, done)
}

// adminWith runs cbb as the administrator with input as its standard input.
func (d *Desk) adminWith(args []string, input, done string) { d.adminAll(input, done, args) }

// adminAll is adminWith for several commands, one after the other: one that
// fails ends them.
func (d *Desk) adminAll(input, done string, runs ...[]string) {
	details := d.showDetails()
	d.act(func() (string, error) {
		for _, args := range runs {
			if err := adminRun(args, input, details); err != nil {
				return "", err
			}
		}
		return d.T(done), nil
	})
}

// act runs one action at a time, then reads the service again: an action
// asked for while another runs waits for it, so a quick second click is not
// lost.
func (d *Desk) act(work func() (string, error)) {
	d.acting.Lock()
	defer d.acting.Unlock()
	d.mu.Lock()
	d.busy = true
	d.mu.Unlock()
	msg, err := work()
	if errors.Is(err, errCancelled) {
		msg, err = "", nil
	}
	if err != nil {
		msg = d.describe(err)
	}
	d.mu.Lock()
	d.busy, d.message = false, msg
	d.mu.Unlock()
	d.refresh()
	d.updateTray()
}

// SaveSettings keeps the window's choices; a language picked there is the
// tray's at once too.
func (d *Desk) SaveSettings(s Settings) error {
	lang := pickLang(s.Lang)
	tr := translations(lang)
	d.mu.Lock()
	d.settings = s
	changed := lang != d.lang
	d.lang, d.tr = lang, tr
	cbbLang.Store(lang)
	d.mu.Unlock()
	err := d.writeSettings()
	if changed {
		d.updateTray()
	}
	return err
}

// SetAtLogin makes the tray app start, or not, with each sign-in.
func (d *Desk) SetAtLogin(on bool) error {
	if err := setAtLogin(on); err != nil {
		return errors.New(d.describe(err))
	}
	return nil
}

// TakeAsk returns what the window should ask for now, once: "settings"
// after the tray's Settings, "away" after the tray turned sync away from
// home on, which asks first; "" for nothing.
func (d *Desk) TakeAsk() string {
	d.mu.Lock()
	defer d.mu.Unlock()
	a := d.ask
	d.ask = ""
	return a
}

// openFor shows the window, which then asks for what (TakeAsk).
func (d *Desk) openFor(what string) {
	d.mu.Lock()
	d.ask = what
	d.mu.Unlock()
	d.Open()
}

// writeSettings writes the current settings to desktop.json. It reads them
// under settingsMu, so that of two writes close together the last one
// holds the newer settings, never a copy taken before the other's.
func (d *Desk) writeSettings() error {
	d.settingsMu.Lock()
	defer d.settingsMu.Unlock()
	d.mu.Lock()
	s := d.settings
	d.mu.Unlock()
	if d.settingsPath == "" {
		return errors.New("no configuration folder")
	}
	data, err := json.MarshalIndent(s, "", "  ")
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(d.settingsPath), 0o700); err != nil {
		return err
	}
	return os.WriteFile(d.settingsPath, data, 0o600)
}

// showDetails tells whether messages show the error underneath them: the
// setting when there is one, else as cbb does (CBB_DEBUG=1 or 0, or on in a
// build without a release version).
func (d *Desk) showDetails() bool {
	d.mu.Lock()
	set := d.settings.Details
	d.mu.Unlock()
	if set != nil {
		return *set
	}
	switch os.Getenv("CBB_DEBUG") {
	case "1":
		return true
	case "0":
		return false
	}
	return version.Version == "dev"
}

// describe turns an error into the message for the user, with the error
// underneath when details are on; the log has it either way.
func (d *Desk) describe(err error) string {
	text, detail := d.summary(err)
	log.Printf("%s: %s", text, detail)
	return d.withDetail(text, detail)
}

func (d *Desk) withDetail(text, detail string) string {
	if d.showDetails() && detail != "" && detail != text {
		return text + "\n\n" + detail
	}
	return text
}

// engineText is the window's own text for an error of the engine, by the
// code its details begin with; empty for a code it has no words for.
func (d *Desk) engineText(details string) string {
	code, _, _ := strings.Cut(details, ":")
	switch code {
	case "bus/not_built", "engine/not_written":
		// Not built on the bus, or not written in CBB (docs/bus.md, "Not
		// built").
		return d.T("CBB cannot do this yet.")
	case "commands/not_done":
		return d.T("The device is not connected. Try again when it shows as connected.")
	case "clip/too_long":
		return d.T("This text is too long.")
	case "clip/over_limit":
		return d.T("Not sent: this text is too large for the free server. More goes through your own hub.")
	case "clip/unsent":
		return d.T("Not sent: no other device got this copy.")
	case "clip/no_files":
		return d.T("Not sent: images and files do not go through the free server. They go inside one network or through your own hub.")
	case "process/unknown":
		return d.T("This was not finished. Start it again.")
	case "records/newer":
		return d.T("A newer version of CBB saved this group. Update CBB on this device.")
	case "records/older":
		return d.T("An earlier version of CBB made this group.")
	case "records/key_lost":
		return d.T("This device's security chip does not have the key to its group.")
	case "records/damaged", "bus/broken_record":
		return d.T("The saved group of this device is damaged. Leave the group here, then join again.")
	case "records/full":
		return d.T("This device's storage is full. Free up some space, then try again. If that does not help, restart this device.")
	case "group/already":
		return d.T("This device is already in a group.")
	case "group/root_leaves":
		return d.T("This is the group's main device: close the group instead of leaving it.")
	case "group/settings_full":
		return d.T("The group has no room for another device.")
	case "rights/admins":
		return d.T("The group has 16 admins, and it can have no more.")
	case "group/closed":
		return d.T("The group is closed.")
	case "group/unfinished":
		return d.T("The change is not saved yet. CBB will finish it by itself.")
	case "group/none":
		return d.T("This device is in no group.")
	case "join/not_code":
		return d.T("This is not a code of CBB.")
	case "join/newer":
		return d.T("This code is of a newer version of CBB. Update CBB on this device.")
	case "join/digits":
		return d.T("These are not the digits of a new device. Type all that it shows.")
	case "join/own_code":
		return d.T("This is the code of a new device. Scan it with a device that is in the group.")
	case "join/group_code":
		return d.T("This is the code of a group. Scan it with the new device.")
	case "join/digits_wrong":
		return d.T("Other digits were typed on the main device. Show new digits here.")
	case "join/digits_late":
		return d.T("These digits are over. Show new digits here.")
	case "join/digits_tried":
		return d.T("Wrong digits were typed too often. Show new digits here.")
	case "join/wrong_digits":
		return d.T("These are not the digits of the new device. Show new digits on it, and type them here.")
	case "join/refused":
		return d.T("The person at the main device did not let this device in.")
	case "join/lost":
		return d.T("The main device is out of reach. Add this device once more.")
	case "join/no_answer":
		return d.T("The main device did not answer. Show a new code on it, then try again.")
	case "join/late":
		return d.T("No device joined in time. Add the device again.")
	case "join/tried":
		return d.T("The code was wrong too often. Add the device again.")
	case "join/not_saved":
		return d.T("This device could not save the request of the new one. Check its disk, then add the device again.")
	case "join/unfinished":
		return d.T("The device is in the group, but it did not get all it needs. Remove it, and add it again.")
	case "join/strange_network":
		return d.T("This computer is on a network that is none of the group's. New devices there cannot find it.")
	case "join/no_network":
		return d.T("This device is on no local network where others reach it. Connect it to the network of the other device.")
	case "away/consent":
		return d.T("Allow sync over the internet first.")
	}
	return ""
}

func (d *Desk) summary(err error) (string, string) {
	var dial *control.DialError
	var req *control.RequestError
	var adm *adminError
	switch {
	case errors.As(err, &dial) && dial.Denied:
		return d.T(deniedText), dial.Error()
	case errors.As(err, &dial):
		return d.T("The CBB service is not running on this computer."), fmt.Sprint(dial.Err)
	case errors.As(err, &req):
		// The service answers in English: an error the window has words of
		// its own for shows as these, a text its catalog has shows
		// translated, any other as the window's own general text, with the
		// service's English in the details (docs/api.md, "Errors and logs").
		if t := d.engineText(req.Detail); t != "" {
			return t, strings.TrimSuffix(req.Msg+": "+req.Detail, ": ")
		}
		if t, ok := d.translated(req.Msg); ok {
			return t, req.Detail
		}
		return d.T("The service could not do it. Try again."), strings.TrimSuffix(req.Msg+": "+req.Detail, ": ")
	case errors.As(err, &adm):
		return d.T(adm.msg), adm.detail
	}
	return d.T("Something failed on this computer."), err.Error()
}

// Open shows the window.
func (d *Desk) Open() {
	if d.window == nil {
		return
	}
	d.window.Show()
	d.window.Focus()
}

// openIfNoGroup shows the window when this computer is in no group, so
// that the start window greets the user after the install.
func (d *Desk) openIfNoGroup() {
	d.refresh()
	s := d.snapshot()
	if s.Problem == "" && s.Status != nil && s.Status.Group == "" {
		d.Open()
	}
}

// watch keeps the tray up to date.
func (d *Desk) watch() {
	for range time.Tick(5 * time.Second) {
		d.refresh()
		d.updateTray()
	}
}

// syncTimes are the times the tray's and the window's sync switch turns
// sync off for, 0 for until it is turned on again.
var syncTimes = []struct {
	label string
	ms    int64
}{
	{"For 15 minutes", 15 * 60 * 1000},
	{"For an hour", 60 * 60 * 1000},
	{"For 8 hours", 8 * 60 * 60 * 1000},
	{"Until I turn it on", 0},
}

// updateTray writes the tray's menu: where the group stands, the two
// switches (sync, with a time to turn it off for, and sync away from
// home), the window, its settings, an update, quit (docs/apps.md, "The tray
// app").
func (d *Desk) updateTray() {
	if d.tray == nil || d.app == nil {
		return
	}
	s := d.snapshot()
	d.tray.SetMenu(d.trayMenu(s))
	if state := trayState(s); state != d.trayState {
		d.trayState = state
		setTrayIcon(d.tray, state)
	}
	d.tray.SetTooltip("CBB · " + d.headline(s))
}

// trayMenu is the tray's menu for the state s.
func (d *Desk) trayMenu(s State) *application.Menu {
	menu := application.NewMenu()
	menu.Add(d.headline(s)).SetEnabled(false)
	if s.Message != "" {
		menu.Add(s.Message).SetEnabled(false)
	}
	inGroup := s.Problem == "" && s.Status != nil && s.Status.Group != ""
	if inGroup {
		menu.AddSeparator()
		// A closed group syncs nothing, whatever the switch was.
		over := slices.ContainsFunc(s.Status.Why, func(w control.WhyReason) bool { return w.Code == "group_closed" })
		on := s.Status.Mode != "own" && !over
		label := d.T("Sync")
		if over {
			label = d.T("The group was closed.")
		} else if !on && s.Status.SyncUntilMS > 0 {
			label = fmt.Sprintf(d.T("Sync off until %s"), time.UnixMilli(s.Status.SyncUntilMS).Format("15:04"))
		}
		menu.AddCheckbox(label, on).SetEnabled(!s.Busy && !over).OnClick(func(*application.Context) { go d.SetSync("", !on, 0) })
		if on {
			off := menu.AddSubmenu(d.T("Turn sync off"))
			for _, t := range syncTimes {
				ms := t.ms
				off.Add(d.T(t.label)).SetEnabled(!s.Busy).OnClick(func(*application.Context) { go d.SetSync("", false, ms) })
			}
		}
		away := s.Status.Away != nil
		menu.AddCheckbox(d.T("Internet"), away).SetEnabled(!s.Busy && (on || away)).OnClick(func(*application.Context) {
			if away {
				go d.SetAway(false)
			} else {
				d.openFor("away") // the window asks first
			}
		})
	}
	menu.AddSeparator()
	menu.Add(d.T("Open CBB")).OnClick(func(*application.Context) { d.Open() })
	menu.Add(d.T("Settings")).OnClick(func(*application.Context) { d.openFor("settings") })
	if s.Problem == "" && s.Status != nil && s.Status.Update != "" {
		item := menu.Add(fmt.Sprintf(d.T("Update to %s"), s.Status.Update))
		if s.Status.UpdateCommand != "" {
			// A package manager updates this copy: the window shows its
			// command.
			item.OnClick(func(*application.Context) { d.Open() })
		} else {
			item.SetEnabled(!s.Busy).OnClick(func(*application.Context) { go d.Update() })
		}
	}
	menu.AddSeparator()
	menu.Add(d.T("Quit")).OnClick(func(*application.Context) { d.app.Quit() })
	return menu
}

// headline is the group in a line.
func (d *Desk) headline(s State) string {
	switch {
	case s.Problem != "":
		return d.T("The service does not answer")
	case s.Status == nil || s.Status.Group == "":
		return d.T("This computer is in no group yet")
	}
	// This computer counts too, online as it is the one in front of the user.
	online := 0
	for _, dev := range s.Devices {
		if dev.Online || dev.Self {
			online++
		}
	}
	return fmt.Sprintf(d.T("%d of %d online"), online, len(s.Devices))
}

// BugOffer is the bug report the window asks about in release mode
// (docs/core-api.md, "Bug reports"): the report as "Technical details"
// shows it, whether to offer "Always allow", and the version that fixes
// the break, as the server said.
type BugOffer struct {
	Report      string `json:"report"`
	OfferAlways bool   `json:"offer_always"`
	FixedIn     string `json:"fixed_in"`
}

// Bug reads the bug report of the service's panic before its last
// restart, when the status says one waits. In debug mode the message
// shows the break whole and nothing is asked; a report the core would not
// make again stops waiting. It returns nil when there is nothing to ask.
func (d *Desk) Bug() *BugOffer {
	_, data, err := d.requestHeader(control.Header{Op: control.OpBug}, nil)
	if err != nil || len(data) == 0 {
		if err != nil {
			log.Printf("bug: %v", err)
		}
		return nil
	}
	var o struct {
		Action      string          `json:"action"`
		OfferAlways bool            `json:"offer_always"`
		FixedIn     string          `json:"fixed_in"`
		Report      json.RawMessage `json:"report"`
	}
	if err := json.Unmarshal(data, &o); err != nil {
		log.Printf("bug: the report does not read: %v", err)
		return nil
	}
	var details struct {
		Details string `json:"details"`
	}
	_ = json.Unmarshal(o.Report, &details)
	log.Printf("bug: the service broke and started again: %s", details.Details)
	if d.showDetails() || o.Action != "ask" {
		if d.showDetails() {
			msg := d.T("Something in CBB broke. It started again.") + "\n\n" + details.Details
			d.mu.Lock()
			d.message = msg
			d.mu.Unlock()
		}
		d.BugCancel()
		return nil
	}
	var pretty bytes.Buffer
	if json.Indent(&pretty, o.Report, "", "  ") != nil {
		pretty.Reset()
		pretty.Write(o.Report)
	}
	return &BugOffer{Report: pretty.String(), OfferAlways: o.OfferAlways, FixedIn: o.FixedIn}
}

// BugAllow sends the report the user allowed, and maybe always.
func (d *Desk) BugAllow(always bool) {
	body, _ := json.Marshal(map[string]bool{"always": always})
	if _, _, err := d.requestHeader(control.Header{Op: control.OpBugAllow}, body); err != nil {
		log.Printf("bug: %v", err)
	}
}

// BugCancel drops the report: nothing goes.
func (d *Desk) BugCancel() {
	if _, _, err := d.requestHeader(control.Header{Op: control.OpBugCancel}, nil); err != nil {
		log.Printf("bug: %v", err)
	}
}
