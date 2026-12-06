// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 HunterEwok

// Package control is the protocol of the service's local control socket,
// which the command line, tmux, the desktop connector, the Mac's pasteboard
// agent and the console helper use.
//
// Every message is a JSON header on one line, followed by Len bytes of raw
// payload, usually a clipboard text. A client sends a request and reads the
// answers; a watcher keeps its connection open, receives writes and reports
// copies on it. Who may connect is decided by the socket's file permissions:
// only root and the cbb group.
package control

import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"slices"

	"github.com/HunterEwok/cbb/internal/release"
)

const (
	maxHeader  = 64 << 10
	maxPayload = 1<<20 + 64 // a text of up to 1 MiB
)

// Operations.
const (
	OpCopy        = "copy"           // client → service: make an event from a deliberate action
	OpPaste       = "paste"          // client → service: ask for the member's own clipboard text
	OpStatus      = "status"         // client → service: ask for the status
	OpNew         = "new"            // client → service: create a group with this device as its root
	OpPair        = "pair"           // client → service: open a pairing window; answers follow
	OpJoin        = "join"           // client → service: join a group with a code
	OpDevices     = "devices"        // client → service: list the group's devices
	OpRemove      = "remove"         // client → service: remove the device Device names (a name or a device ID)
	OpRename      = "rename"         // client → service: give the device Device names the name Name
	OpFreeze      = "freeze"         // client → service: freeze the admin computer Device names
	OpThaw        = "thaw"           // client → service: on the root, unfreeze the admin computer Device names
	OpResolve     = "resolve"        // client → service: on the root, void both histories of every key that signed two; Name answers whose
	OpAway        = "away"           // client → service: Name "on", "off", "hub", "hub-off", "move" (to Device) or "relay": sync away from home
	OpSync        = "sync"           // client → service: On true or false (for ForMS, 0 for until turned on): sync this device's clipboard with the group, or with Device as an admin (no ForMS); answer: SyncOff, SyncOffMS, Muted, MutedMS
	OpMuted       = "muted"          // client → service: where sync and an admin's mute stand, as sync answers
	OpBug         = "bug"            // client → service: the bug report of the panic before the last restart, as the core made it (empty when none waits)
	OpBugAllow    = "bug_allow"      // client → service: the user allowed it (payload {"always"}), and it goes
	OpBugCancel   = "bug_cancel"     // client → service: the user cancelled it: nothing goes
	OpDismiss     = "dismiss"        // client → service: hide the notice whose ID is Value, on this device (Status.Notices)
	OpView        = "view"           // client → service: the tiles to draw (docs/apps.md, "What the member shows")
	OpArrange     = "arrange"        // client → service: the user's change of the tiles' order (Header.Arrange), answered as view
	OpNetwork     = "network"        // client → service: take the networks this device is on now as known
	OpMakeAdmin   = "make_admin"     // client → service: on the root, make the device Device names an admin (AllowFileKey: even with its keys in a file)
	OpTakeOver    = "take_over"      // client → service: on an admin, take the group over from the lost root Device names
	OpDelay       = "takeover_delay" // client → service: on the root, set how long a claim waits to Value, a duration
	OpKeyLevel    = "key_level"      // client → service: on the root, set the group's key level to Value (proven, hardware or files); answer: Below
	OpTTL         = "ttl"            // client → service: on the root or an admin, set how long a copy and a secret live in the group to Value, "COPY [SECRET]", durations, "-" keeping one
	OpRecover     = "recover"        // client → service: claim the group with its recovery key, the payload the sheet's text or QR code, or with Name RecoveryCard the YubiKey's PIN
	OpHandOver    = "hand_over"      // client → service: on the root, hand the group to the admin Device names, whose claim then takes effect at once
	OpHubs        = "hubs"           // client → service: on the root or an admin with hub, sign the table of main hubs Hubs (names or device IDs)
	OpLeave       = "leave"          // client → service: leave the group: delete its keys and files, keep the settings, restart in no group
	OpInvite      = "invite"         // client → service: make a remote invitation on the hub; answers and a question follow
	OpAnswer      = "answer"         // client → service: Consent answers the service's question during a request; to an invitation, Device names the joining device the user was shown
	OpWatch       = "watch"          // watcher → service: start watching, with what the clipboard holds now
	OpCopied      = "copied"         // watcher → service: the clipboard changed
	OpClipboard   = "clipboard"      // watcher → service: what the clipboard holds, without a change
	OpWrite       = "write"          // service → watcher: put this text into the clipboard; with Kind media, the images paste-media gives
	OpPasteOn     = "paste_on"       // client → service: as an admin, have the member Device put the payload where its focus is
	OpReceive     = "paste_receive"  // client → service: Name "on" or "off": remote paste on this device, or off on Device or All
	OpInject      = "inject"         // service → watcher: put the payload where the focus is, a remote paste
	OpInjected    = "injected"       // watcher → service: how the inject with Seq ended: Error empty, or why not
	OpActionSet   = "action_set"     // client → service: set this device's quick action Actions[0]: on or off, and for whom
	OpActionOn    = "action_on"      // client → service: as an admin, have the member Device run its action Name
	OpActionOff   = "actions_off"    // client → service: as an admin, turn every quick action off on Device or All
	OpActionDel   = "action_remove"  // client → service: remove this device's own action Name
	OpAct         = "act"            // service → watcher: run the quick action Name in the watcher's session
	OpActed       = "acted"          // watcher → service: how the act with Seq ended: Error empty, or why not
	OpReply       = "reply"          // service → client: the answer to a request
	OpCopyMedia   = "copy_media"     // client → service: copy images or files, the payload their plain-text alternative; part and data messages follow
	OpPart        = "part"           // client → service in copy-media, or a reply in paste-media: the next part (Part), its bytes in data messages; Done ends the parts
	OpData        = "data"           // client → service in copy-media, or a reply in paste-media: the next bytes of the part
	OpPasteMedia  = "paste_media"    // client → service: ask for the images or files of the member's own clipboard; parts follow
	OpCopiedMedia = "copied_media"   // watcher → service: the clipboard changed to an image, as copy-media carries it
	OpConfig      = "config"         // client → service: show the settings, or set the setting Name to Value
	OpRelease     = "release"        // client → service: the payload a Release in JSON, a signed release cbb update fetched, for the group
	OpReleaseFile = "release_file"   // client → service: an archive of the held release that cbb update installed, Value its SHA-256 and Part its size, its bytes in data messages
	OpReleaseGet  = "release_get"    // client → service: the archive of the held release whose SHA-256 is Value, from this device or its peers; a reply with Part, its bytes, then Done
	OpReleaseHeld = "release_held"   // client → service: the signed release this device holds, a Release in JSON, for cbb update when no update server answers
	OpEntries     = "entries"        // client → service: the signed entry points, keys.json and entries.json in JSON ({keys, entries}), from cbb update or a string, for the group
	OpEntriesGet  = "entries_get"    // client → service: the signed entry points this device holds, in the same JSON
	OpConfirm     = "confirm"        // cbb → service: the challenge that confirms an admin action on Windows (member/src/confirm.rs)
	OpUpdateWay   = "update_way"     // client → service: the VLESS settings, a tunnel.VLESS in JSON, by which cbb update reaches the mirror on the hub's forwarder; empty without VLESS
	OpReleaseWant = "release_want"   // client → service: on a hub, the names of the held release's archives the group's members update from and it does not hold, in JSON, for cbb update to download
	OpKeyboard    = "keyboard"       // client → service: Name "on" (Keyboard the settings), "off", "pair", "accept" or "refuse" (Device the address of the device that asks to pair), "forget" (Device a paired device's address), "type" (the payload) or "" (status): this computer as a Bluetooth keyboard
	OpKeys        = "keys"           // uinput helper (root) → service: may it press Name ("paste" or "enter") for the user Value, under the grant Keys of an inject
	OpMute        = "mute"           // client → service: as an admin, mute Device for ForMS, 0 for until unmute: its copies then stay its own
	OpUnmute      = "unmute"         // client → service: as an admin, end the mute of Device
	OpRemote      = "remote"         // client → service: Name "add" (Address, Value the kind, NewName, Consent), "code" (Code), "cancel", "remove", "pastes" (Value on or off), "type" (the payload), for the TV Device, or "" (status): this device as a TV's remote
)

// Bool returns a pointer to b, for Header.On.
func Bool(b bool) *bool { return &b }

// RecoveryCard is OpRecover's Name when the recovery key is on a YubiKey.
const RecoveryCard = "yubikey"

// Kinds and the ways a text came, as Header.Kind and Header.Via carry them.
const (
	KindText     = "text"
	KindSecret   = "secret"
	KindMedia    = "media"               // images or files
	ViaCopy      = "copy"                // copied on the member
	ViaPhone     = "phone"               // sent from a phone's app
	ViaUniversal = "universal-clipboard" // reached a Mac through Universal Clipboard
)

// Header is the JSON line of a message. Fields that an operation does not
// use stay empty.
type Header struct {
	Op    string `json:"op"`
	Kind  string `json:"kind,omitempty"`   // KindText or KindSecret; text if empty
	Via   string `json:"via,omitempty"`    // ViaCopy, ViaPhone or ViaUniversal; copy if empty
	Seq   uint64 `json:"seq,omitempty"`    // the order of writes
	TTLMS int64  `json:"ttl_ms,omitempty"` // how long a written secret may stay in the clipboard
	Len   int    `json:"len,omitempty"`    // the length of the payload
	Error string `json:"error,omitempty"`  // a failed request
	// Detail is the underlying error of a failed request, which the
	// command shows in a debug build or with CBB_DEBUG=1.
	Detail string `json:"detail,omitempty"`
	Done   bool   `json:"done,omitempty"` // the last answer to a request

	// Remote paste (design.md, "Remote paste"). Method is "paste" (the
	// clipboard and the paste keys) or "type"; Enter presses Enter after
	// it; Console allows text consoles and root's tmux; All turns remote
	// paste off on every member; Inject, in a watch request, is the target
	// the watcher offers ("desktop", "tmux" or "console"), none if empty;
	// PasteOnly, in a watch request, says the watcher holds no clipboard
	// and only pastes, like the Mac app; Refused, in an injected answer,
	// says the target refused rather than failed. NoLockCheck, in
	// paste-receive on and in an inject, lets a target paste where it
	// cannot tell whether the session is locked.
	Method      string `json:"method,omitempty"`
	Enter       bool   `json:"enter,omitempty"`
	Console     bool   `json:"console,omitempty"`
	All         bool   `json:"all,omitempty"`
	Inject      string `json:"inject,omitempty"`
	PasteOnly   bool   `json:"paste_only,omitempty"`
	Refused     bool   `json:"refused,omitempty"`
	NoLockCheck bool   `json:"no_lock_check,omitempty"`
	// Why, with Refused in an injected answer, is the word of the
	// catalogue the refusal is (cbb_core::wire::why: "locked",
	// "no_target", "enter_off", "app_closed"), which the sender says in its
	// language; empty when none fits.
	Why string `json:"why,omitempty"`
	// Keys, in an inject to a desktop session, is the grant that the
	// session's desktop connector hands the uinput helper, which asks the
	// service with keys whether it may press the paste's keys.
	Keys string `json:"keys,omitempty"`

	// Actions: in action-set, the one action to set. Act, in a watch
	// request, says the watcher runs the quick actions in its session, as
	// the agent does on a Mac and on Windows.
	// Command, in act, is the program and arguments of the user's own
	// action Name.
	Actions []Action `json:"actions,omitempty"`
	Act     bool     `json:"act,omitempty"`
	Command []string `json:"command,omitempty"`

	// Hubs, in hubs, are the group's main hubs in the order they serve, by
	// name or device ID.
	Hubs []string `json:"hubs,omitempty"`
	// Below names, in the answer to key-level, the admins and hubs whose
	// keys the new level would not let in: they stay until removed.
	Below []string `json:"below,omitempty"`
	// Leave, in recover, names the devices that do not stay in the group,
	// by name or device ID, such as a lost root.
	Leave []string `json:"leave,omitempty"`

	// Keyboard, in keyboard on, are the Bluetooth keyboard's settings.
	Keyboard *Keyboard `json:"keyboard,omitempty"`

	Code         string   `json:"code,omitempty"`        // pairing code
	Fingerprint  string   `json:"fingerprint,omitempty"` // of the joiner's certificate, for its QR code
	Address      string   `json:"address,omitempty"`     // a member's address for join
	Addrs        []string `json:"addrs,omitempty"`       // where a listening join waits, for its QR code
	Listen       bool     `json:"listen,omitempty"`      // join: wait for a member to dial this device
	Name         string   `json:"name,omitempty"`        // a device name
	NewName      string   `json:"new_name,omitempty"`    // remote add: the TV's name
	Device       string   `json:"device,omitempty"`      // remove, rename, freeze, thaw, make_admin, take_over, hand_over, sync: the device, by name or ID, whose mode an admin sets, this device if empty; away move: the new hub
	Expires      int      `json:"expires,omitempty"`     // seconds a pairing window stays open; for a listening join, seconds to wait
	Port         int      `json:"port,omitempty"`        // away hub: the UDP port; 0 for the default
	Forwarder    string   `json:"forwarder,omitempty"`   // away hub: the forwarder's address, with its key in ForwarderKey
	ForwarderKey string   `json:"forwarder_key,omitempty"`
	Relay        string   `json:"relay,omitempty"` // away relay: the relay's address, with its key in RelayKey
	RelayKey     string   `json:"relay_key,omitempty"`
	Relays       []string `json:"relays,omitempty"`        // away relay: the relays after the first, each "address pin", which only the root of a group of 0.6 takes
	ObfuscateOn  bool     `json:"obfuscate_on,omitempty"`  // away hub: AmneziaWG on; a hub serves plain WireGuard unless asked, and one set again keeps what it had
	ObfuscateOff bool     `json:"obfuscate_off,omitempty"` // away hub: plain WireGuard, AmneziaWG and VLESS off
	VLESSOn      bool     `json:"vless_on,omitempty"`      // away hub: VLESS at the forwarder on, AmneziaWG with it
	VLESSOff     bool     `json:"vless_off,omitempty"`     // away hub: no VLESS at the forwarder
	Keep         bool     `json:"keep,omitempty"`          // away hub: keep the hub's addresses, port and forwarder where the message gives none
	ForwardOnly  bool     `json:"forward_only,omitempty"`  // away hub with a device: make it a hub that only passes copies on, reading none
	Consent      bool     `json:"consent,omitempty"`       // away on, join with an invitation, admin of a device with file keys: the user agreed to what the warning says; answer: yes
	Force        bool     `json:"force,omitempty"`         // away hub-off: stop the hub even though the group has no other one
	Invite       string   `json:"invite,omitempty"`        // the text of a remote invitation: made by invite, used by join
	Joining      *Joining `json:"joining,omitempty"`       // invite: a device to confirm, before it is admitted
	Status       *Status  `json:"status,omitempty"`
	Devices      []Device `json:"devices,omitempty"`
	// View is the answer to view and arrange: the tiles to draw, as the
	// member builds them (docs/apps.md, "What the member shows").
	View json.RawMessage `json:"view,omitempty"`
	// Arrange is the user's change in an arrange (cbb_core::arrange::Op).
	Arrange json.RawMessage `json:"arrange,omitempty"`

	// Images and files: in a part message, the part whose bytes follow;
	// Value, in config, the setting's new value. Images, Files and HTML,
	// in a watch request, say the watcher's clipboard takes and gives
	// images, files, and formatted text.
	Part  *Part  `json:"part,omitempty"`
	Value string `json:"value,omitempty"`
	// ForMS, in mute, is how long, 0 for until unmute.
	ForMS int64 `json:"for_ms,omitempty"`
	// On is sync's on or off; AllowFileKey lets make_admin take an admin
	// key in a file after the warning.
	On           *bool `json:"on,omitempty"`
	AllowFileKey bool  `json:"allow_file_key,omitempty"`
	// SyncOff, SyncOffMS, Muted and MutedMS answer sync and muted: where
	// sync and an admin's mute stand, how long each lasts, 0 for until
	// it is lifted.
	SyncOff   bool  `json:"sync_off,omitempty"`
	SyncOffMS int64 `json:"sync_off_ms,omitempty"`
	Muted     bool  `json:"muted,omitempty"`
	MutedMS   int64 `json:"muted_ms,omitempty"`
	Images    bool  `json:"images,omitempty"`
	Files     bool  `json:"files,omitempty"`
	HTML      bool  `json:"html,omitempty"`
}

// Part is a part of a copy of images or files, as copy-media and
// paste-media carry it: clipboard data of a Type (image/png, image/jpeg,
// text/html), or a file or folder at a Path, names joined by "/".
type Part struct {
	Type string `json:"type,omitempty"`
	Path string `json:"path,omitempty"`
	Dir  bool   `json:"dir,omitempty"`
	Size int64  `json:"size,omitempty"`
}

// Release is a signed release (docs/protocol.md, section 16): keys.json,
// the channel file and release.json, each as published. It goes in the
// payload, which may be larger than a header.
type Release struct {
	Keys    release.File `json:"keys"`
	Channel release.File `json:"channel"`
	Release release.File `json:"release"`
}

// Notice is one of the member's notices about the group: its ID, its kind
// (change_arriving, removals_waiting, root_room_waiting, ack_owed,
// frozen_holding, checkpoint_stuck, returned_after_removal, or refused: a
// command this device refused for a switch its user can turn on, with why,
// by and at_ms) with its arguments (device, devices, percent, removals,
// days_left), and whether the user may hide it.
type Notice struct {
	ID          string         `json:"id"`
	Kind        string         `json:"kind"`
	Args        map[string]any `json:"args,omitempty"`
	Dismissable bool           `json:"dismissable,omitempty"`
}

// Conflict is a conflict of the group's records, for cbb status and the
// apps.
type Conflict struct {
	// Kind is admins (admins that removed or froze each other without
	// seeing it), fork (the recovery key signed two changes at one step),
	// two_histories (a key that signed two histories), admits (two admins
	// admitted one device with different records) or ids (two keys with one
	// device ID).
	Kind string `json:"kind"`
	// Devices name the devices of the signers involved, or their key
	// hashes when no device record names them.
	Devices []string `json:"devices"`
}

// Status describes the service for cbb status.
// WhyReason is one reason why a device does not sync, as the core gives
// it: a stable code the apps say in their words, its level (stop, warn or
// info) and its parameters.
type WhyReason struct {
	Code    string   `json:"code"`
	Level   string   `json:"level"`
	UntilMS int64    `json:"until_ms,omitempty"`
	Device  string   `json:"device,omitempty"`
	Devices []string `json:"devices,omitempty"`
	Value   string   `json:"value,omitempty"`
	Detail  string   `json:"detail,omitempty"`
}

type Status struct {
	Device string `json:"device"`
	Group  string `json:"group,omitempty"` // the group tag; empty when in no group
	// RelayGroup is the group as a blind relay of the owner's lists it:
	// its root key and the two halves of its recovery key in hex,
	// separated by colons (cbb relay -group, cbb status -relay).
	RelayGroup string `json:"relay_group,omitempty"`
	// LeftOldGroup says that the device left a group made before 0.6 when
	// the service started, since 0.6 does not read its records: the group
	// is set up again.
	LeftOldGroup bool `json:"left_old_group,omitempty"`
	// KeyLevel is the group's key level: which keys may be its root, an
	// admin or a hub (proven, hardware or files).
	KeyLevel string `json:"key_level,omitempty"`
	// TTLMS is how long a copy lives in the group, as the group's records
	// set it (five minutes by default); every device's copies carry it.
	TTLMS int64 `json:"ttl_ms,omitempty"`
	// SecretTTLMS is how long a secret lives in the group (a minute by
	// default).
	SecretTTLMS int64 `json:"secret_ttl_ms,omitempty"`
	// KeyProblem says why this device's own key is in a file although the
	// machine has a TPM it may use; empty when nothing failed.
	KeyProblem string `json:"key_problem,omitempty"`
	// Removed says that the group's records revoke this device: its
	// members refuse it until it pairs again.
	Removed bool `json:"removed,omitempty"`
	// Frozen says that the records freeze this admin computer's admin key:
	// the others refuse it until the group's root or an admin phone
	// unfreezes it. Removed is false then.
	Frozen bool `json:"frozen,omitempty"`
	// Stop says how far the group's records stop the exchange: "secrets"
	// (no member sends a secret) or "full" (the members exchange records
	// only), empty when nothing stops; Conflicts say why
	// (docs/protocol.md, section 10, "Stopping the exchange").
	Stop string `json:"stop,omitempty"`
	// Conflicts are the conflicts that stop the group until its root
	// decides.
	Conflicts []Conflict `json:"conflicts,omitempty"`
	// Notices are the member's notices about the group, as the phones'
	// apps show them (docs/apps.md, "Notices"); OpDismiss hides one that
	// is Dismissable.
	Notices []Notice `json:"notices,omitempty"`
	// Newer is how many records of a later version this member keeps: an
	// update of CBB reads them.
	Newer int `json:"newer,omitempty"`
	// CertEndsMS is when this device's member certificate ends, in Unix
	// milliseconds: the members refuse it afterwards, unless an admin
	// renews it before.
	CertEndsMS int64  `json:"cert_ends_ms,omitempty"`
	Role       string `json:"role"`
	OS         string `json:"os,omitempty"` // this device's operating system
	// Mode is shared while sync is on and own while it is off; "" when in
	// no group. SyncUntilMS is when sync that is off turns on again by
	// itself, in Unix milliseconds; 0 for until it is turned on.
	Mode        string `json:"mode,omitempty"`
	SyncUntilMS int64  `json:"sync_until_ms,omitempty"`
	// Bug says that a panic before the last restart waits for the user to
	// allow or cancel its bug report (OpBug, OpBugAllow, OpBugCancel).
	Bug bool `json:"bug,omitempty"`
	// Muted says that an admin muted this device, its copies its own,
	// until MutedUntilMS in Unix milliseconds, 0 for until an admin
	// unmutes it.
	Muted        bool     `json:"muted,omitempty"`
	MutedUntilMS int64    `json:"muted_until_ms,omitempty"`
	Peers        []Device `json:"peers,omitempty"`
	// Unreached lists the members at home that could not connect to this
	// device's member port and sync with it only because it dials them:
	// a firewall here likely drops the port.
	Unreached []string `json:"unreached,omitempty"`
	Port      int      `json:"port,omitempty"` // the member port
	// Quiet lists the interfaces on networks this device has not met its
	// group on: it does not publish itself or take connections there.
	Quiet []string `json:"quiet,omitempty"`
	// Why says why this device does not sync, the reason that stops the
	// most first (cbb_core::why, docs/apps.md "Why it does not sync");
	// empty when everything syncs.
	Why  []WhyReason `json:"why,omitempty"`
	Away *Away       `json:"away,omitempty"` // sync away from home; nil while it is off
	// Paste is remote paste on this device; nil when in no group.
	Paste *Paste `json:"paste,omitempty"`
	// HubAllow lets the group's admins make this computer a hub while sync
	// away from home is off here (cbb global hub allow).
	HubAllow bool `json:"hub_allow,omitempty"`
	// Keyboard is this computer as a Bluetooth keyboard; nil where there
	// is none (not Linux) and it was never turned on.
	Keyboard *Keyboard `json:"keyboard,omitempty"`
	// TVs are the TVs this device is the remote of (cbb remote).
	TVs []TV `json:"tvs,omitempty"`
	// Actions are this device's quick actions, the presets first, as its
	// user set them; empty when in no group.
	Actions []Action `json:"actions,omitempty"`
	// Media is images and files on this device: its limits and the copy
	// being fetched; nil when in no group.
	Media   *Media `json:"media,omitempty"`
	Version string `json:"version"`
	// Release is the newest signed release the group passed around, and
	// Update that version again when this device runs an older one; ""
	// when none checked out.
	Release string `json:"release,omitempty"`
	Update  string `json:"update,omitempty"`
	// UpdateCommand installs Update when a package manager installed this
	// copy (brew upgrade cbb ...), shown instead of an Update button; ""
	// when cbb update installs it.
	UpdateCommand string `json:"update_command,omitempty"`
}

// Media describes images and files on this device: the largest copy it
// sends or fetches at home and away from home, in bytes, and the copy it is
// fetching, if any.
type Media struct {
	MaxCopy     int64 `json:"max_copy"`
	MaxCopyAway int64 `json:"max_copy_away"`
	// Fetching is the size of the copy being fetched, Fetched how much of
	// it has arrived; Failed says why the last copy was not fetched.
	Fetching int64  `json:"fetching,omitempty"`
	Fetched  int64  `json:"fetched,omitempty"`
	From     string `json:"from,omitempty"` // the device it comes from
	Failed   string `json:"failed,omitempty"`
}

// Action is a quick action on this device (design.md, "Quick actions"):
// whether it is on, the kinds of admins that may run it (root, phone,
// computer; every kind when empty), and whether admins whose keys are in
// files may run one that hardware alone runs by default.
type Action struct {
	Name    string   `json:"name"`
	On      bool     `json:"on,omitempty"`
	By      []string `json:"by,omitempty"`
	AnyKey  bool     `json:"any_key,omitempty"`
	Command []string `json:"command,omitempty"` // the user's own action: its program and arguments
}

// Paste describes remote paste on this device: the switches its user set
// and the targets the connected watchers offer.
type Paste struct {
	On          bool     `json:"on,omitempty"`
	Enter       bool     `json:"enter,omitempty"`
	Console     bool     `json:"console,omitempty"`
	NoLockCheck bool     `json:"no_lock_check,omitempty"`
	Targets     []string `json:"targets,omitempty"`
}

// Keyboard describes this computer as a Bluetooth keyboard (cbb keyboard):
// its user's settings, and how it stands.
type Keyboard struct {
	On     bool   `json:"on,omitempty"`
	Layout string `json:"layout,omitempty"` // the host's layout: us or ru
	Rate   int    `json:"rate,omitempty"`   // characters a second
	Pastes bool   `json:"pastes,omitempty"` // remote pastes go to the host
	// Connected is whether a host takes its keys now; VisibleUntilMS when
	// it stops being discoverable, 0 when it is not.
	Connected      bool  `json:"connected,omitempty"`
	VisibleUntilMS int64 `json:"visible_until_ms,omitempty"`
	// Problem is why it is not running, when it is on.
	Problem string `json:"problem,omitempty"`
	// Asking is the device that asks to pair now, which keyboard accept
	// or refuse answers; Hosts are the devices paired with it, which
	// keyboard forget removes.
	Asking *KeyboardHost  `json:"asking,omitempty"`
	Hosts  []KeyboardHost `json:"hosts,omitempty"`
}

// KeyboardHost is a device paired with the Bluetooth keyboard, or asking
// to: its name and its Bluetooth address.
type KeyboardHost struct {
	Name    string `json:"name"`
	Address string `json:"address"`
}

// TV is a TV this device is the remote of: its kind (androidtv or roku),
// its address, and whether remote pastes go to it. Pairing says it shows
// a code that cbb remote code takes.
type TV struct {
	Name    string `json:"name,omitempty"`
	Kind    string `json:"kind"`
	Host    string `json:"host"`
	Pastes  bool   `json:"pastes,omitempty"`
	Pairing bool   `json:"pairing,omitempty"`
}

// Away describes sync away from home on this device.
type Away struct {
	Hub        bool       `json:"hub,omitempty"`        // this device is one of the group's hubs
	Standby    bool       `json:"standby,omitempty"`    // on a hub: a hub above it serves, or it tries those; it is their client
	Port       int        `json:"port,omitempty"`       // the hub's UDP port
	Endpoints  []string   `json:"endpoints,omitempty"`  // the hub's addresses away from home
	Clients    int        `json:"clients,omitempty"`    // on the hub: the devices it admitted
	HubDevice  string     `json:"hub_device,omitempty"` // on a client: the hub; "" until the hub offered its tunnel
	Through    bool       `json:"through,omitempty"`    // on a client: connected to the hub through the tunnel now
	KeysInFile bool       `json:"keys_in_file,omitempty"`
	Obfuscated bool       `json:"obfuscated,omitempty"` // the tunnel speaks AmneziaWG
	VLESS      bool       `json:"vless,omitempty"`      // the clients reach the hub only over VLESS to its forwarder
	Error      string     `json:"error,omitempty"`      // what went wrong last, for the user
	Forwarder  *Forwarder `json:"forwarder,omitempty"`  // on the hub: its forwarder; nil without one
	Relay      *Relay     `json:"relay,omitempty"`      // on a device that meets the others at a relay; nil without one
	Detail     string     `json:"detail,omitempty"`     // the underlying error, for debugging
	// Allow is the group's servers that the service may reach beyond the
	// home network: its hub, forwarder and relay (internal/netguard).
	Allow []string `json:"allow,omitempty"`
}

// Forwarder describes a hub's registration on its forwarder.
type Forwarder struct {
	Endpoint   string `json:"endpoint"`
	Registered bool   `json:"registered,omitempty"`
	Seen       string `json:"seen,omitempty"`       // where the forwarder reaches the hub's port
	OverVLESS  bool   `json:"over_vless,omitempty"` // the hub reaches the forwarder only over VLESS
	// EntriesStale: the project's forwarder does not answer and this
	// device holds no signed entry points that have not expired, so a new
	// list may be what it needs (docs/protocol.md, section 16).
	EntriesStale bool   `json:"entries_stale,omitempty"`
	Error        string `json:"error,omitempty"`  // why the hub is not registered
	Detail       string `json:"detail,omitempty"` // the underlying error, for debugging
}

// Relay describes a device's link to its blind relay.
type Relay struct {
	Endpoint  string   `json:"endpoint"`
	Connected bool     `json:"connected,omitempty"` // registered, with its tunnel
	Online    []string `json:"online,omitempty"`    // the other devices of the group on the relay
	Error     string   `json:"error,omitempty"`     // why it is not connected
	Detail    string   `json:"detail,omitempty"`    // the underlying error, for debugging
}

// Joining is a device that used a remote invitation, for the admin to
// confirm with an answer.
type Joining struct {
	ID          string `json:"id"`
	Name        string `json:"name"`
	OS          string `json:"os"`
	Fingerprint string `json:"fingerprint"` // of its key, as cbb pair shows it on the device
}

// Device is a member as status shows it, or a device of the group as
// devices lists it.
type Device struct {
	ID   string `json:"id"`
	Name string `json:"name,omitempty"`
	Role string `json:"role,omitempty"`
	// Caps is what a member can do: "admin", "dials" and "hub", from its
	// record, or from its hello while it has none (docs/protocol.md,
	// section 4, "Capabilities").
	Caps   []string `json:"caps,omitempty"`
	OS     string   `json:"os,omitempty"`      // its operating system; "" when unknown
	Store  string   `json:"store,omitempty"`   // where its keys live: group.StoreFile, StoreHardware, StoreProven or StoreRootless; "" when the member does not say
	SkewMS int64    `json:"skew_ms,omitempty"` // how far its clock is ahead of this one
	// Form, OSVersion, Version and MAC are what its hello says about its
	// device; "" when it says nothing or is not connected.
	Form      string `json:"form,omitempty"`
	OSVersion string `json:"os_version,omitempty"`
	Version   string `json:"version,omitempty"`
	MAC       string `json:"mac,omitempty"`
	// Mode is its sync mode, as its hello says; "" when it says none or is
	// not connected.
	Mode string `json:"mode,omitempty"`
	// Muted says that an admin muted it, as its hello says (this device:
	// as it is), until MutedUntilMS in Unix milliseconds, 0 for until an
	// admin unmutes it.
	Muted        bool  `json:"muted,omitempty"`
	MutedUntilMS int64 `json:"muted_until_ms,omitempty"`

	Admin      bool  `json:"admin,omitempty"`        // it can admit and remove devices
	Root       bool  `json:"root,omitempty"`         // it holds the group's root
	Frozen     bool  `json:"frozen,omitempty"`       // an admin computer another admin froze: no admin, and refused
	Online     bool  `json:"online,omitempty"`       // connected to this member now
	Through    bool  `json:"through,omitempty"`      // on a phone: online only through a connected computer that reaches it
	LastSeenMS int64 `json:"last_seen_ms,omitempty"` // when this member last saw it connected, Unix milliseconds; 0 if never
	Self       bool  `json:"self,omitempty"`         // this device
	Listed     bool  `json:"listed,omitempty"`       // it has a device record; a member that joined before the list existed may have none yet
	MayHub     bool  `json:"may_hub,omitempty"`      // the records let it be a hub: the root's own device, an admin with the hub power, or a hub that only passes copies on
	// ForwardOnly says that its record makes it a hub that only passes
	// the copies on: none is sealed to it (docs/protocol.md, section 11).
	ForwardOnly bool `json:"forward_only,omitempty"`
	Hub         bool `json:"hub,omitempty"` // one of the group's hubs, as this device knows: itself while it is a hub, or a hub whose offer it keeps; Away.HubDevice says which one it uses
	// HubRank is its place in the group's order of hubs, from 1, which
	// every member derives from the records alone (docs/protocol.md,
	// section 11, "Several hubs"); 0 when it may not serve.
	HubRank int `json:"hub_rank,omitempty"`
	// Actions is what this device may do to it now, as the records and the
	// devices' state allow, so that the apps show these and no others.
	Actions []string `json:"actions,omitempty"`
}

// Can reports whether d is a member with the capability c.
func (d Device) Can(c string) bool { return d.Role == "member" && slices.Contains(d.Caps, c) }

// Message is a header and its payload.
type Message struct {
	Header
	Payload []byte
}

// answerFields stand beside an answer's ok, not in it.
var answerFields = []string{"error", "detail", "details", "why", "done", "len", "seq"}

// requestFields stand beside a request's or a message's args: its
// payload's length and the sequence number that its answer repeats.
var requestFields = []string{"len", "seq"}

// marshalEnvelope writes h as it goes on the wire: a request or a watcher's
// message as {"op", "args", "len", "seq"}, an answer as {"ok", "len",
// "seq", "done"} or {"error", "detail", "why", "seq", "done"}, the envelope of cbb_member_call
// (docs/core-api.md, "Operations").
func marshalEnvelope(h Header) ([]byte, error) {
	flat, err := json.Marshal(h)
	if err != nil {
		return nil, err
	}
	var fields map[string]json.RawMessage
	if err := json.Unmarshal(flat, &fields); err != nil {
		return nil, err
	}
	op := h.Op
	delete(fields, "op")
	out := map[string]any{}
	if op == "" || op == OpReply {
		for _, k := range answerFields {
			if v, ok := fields[k]; ok {
				out[k] = v
				delete(fields, k)
			}
		}
		if _, failed := out["error"]; !failed {
			out["ok"] = fields
		}
	} else {
		for _, k := range requestFields {
			if v, ok := fields[k]; ok {
				out[k] = v
				delete(fields, k)
			}
		}
		out["op"] = op
		out["args"] = fields
	}
	return json.Marshal(out)
}

// unmarshalEnvelope reads into h the header that line carries: a
// request's or a message's args, or an answer's ok, with the fields
// beside them.
func unmarshalEnvelope(line []byte, h *Header) error {
	var outer map[string]json.RawMessage
	if err := json.Unmarshal(line, &outer); err != nil {
		return err
	}
	inner := []byte("{}")
	op := json.RawMessage(`"` + OpReply + `"`)
	if v, ok := outer["op"]; ok {
		op = v
		if a, ok := outer["args"]; ok && string(a) != "null" {
			inner = a
		}
	} else if v, ok := outer["ok"]; ok && string(v) != "null" {
		inner = v
	}
	var fields map[string]json.RawMessage
	if err := json.Unmarshal(inner, &fields); err != nil {
		return errors.New("args or ok is not an object")
	}
	if fields == nil {
		fields = map[string]json.RawMessage{}
	}
	fields["op"] = op
	for _, k := range answerFields {
		if v, ok := outer[k]; ok {
			fields[k] = v
		}
	}
	flat, err := json.Marshal(fields)
	if err != nil {
		return err
	}
	*h = Header{}
	return json.Unmarshal(flat, h)
}

// Write sends a message.
func Write(w io.Writer, m *Message) error {
	m.Len = len(m.Payload)
	if m.Len > maxPayload {
		return errors.New("control: the text is larger than 1 MiB")
	}
	line, err := marshalEnvelope(m.Header)
	if err != nil {
		return err
	}
	if len(line) > maxHeader {
		return errors.New("control: header too long")
	}
	// One write for the whole message.
	var buf bytes.Buffer
	buf.Write(line)
	buf.WriteByte('\n')
	buf.Write(m.Payload)
	_, err = w.Write(buf.Bytes())
	return err
}

// Reader reads messages from a connection.
type Reader struct {
	r *bufio.Reader
}

// NewReader returns a reader for r.
func NewReader(r io.Reader) *Reader { return &Reader{r: bufio.NewReaderSize(r, 4096)} }

// Read reads the next message.
func (r *Reader) Read() (*Message, error) {
	var line []byte
	for {
		chunk, isPrefix, err := r.r.ReadLine()
		if err != nil {
			return nil, err
		}
		line = append(line, chunk...)
		if len(line) > maxHeader {
			return nil, errors.New("control: header too long")
		}
		if !isPrefix {
			break
		}
	}
	var m Message
	if err := unmarshalEnvelope(line, &m.Header); err != nil {
		return nil, fmt.Errorf("control: bad header: %w", err)
	}
	if m.Len < 0 || m.Len > maxPayload {
		return nil, fmt.Errorf("control: bad payload length %d", m.Len)
	}
	if m.Len > 0 {
		// Read the payload as it arrives, rather than allocating what the
		// header promises before a byte of it came.
		p, err := io.ReadAll(io.LimitReader(r.r, int64(m.Len)))
		if err != nil {
			return nil, err
		}
		if len(p) != m.Len {
			return nil, io.ErrUnexpectedEOF
		}
		m.Payload = p
	}
	return &m, nil
}
