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

	"github.com/HunterEwok/cbb/internal/release"
)

const (
	maxHeader  = 64 << 10
	maxPayload = 1<<20 + 64 // a text of up to 1 MiB
)

// Operations.
const (
	OpCopy        = "copy"          // client → service: make an event from a deliberate action
	OpPaste       = "paste"         // client → service: ask for the member's own clipboard text
	OpStatus      = "status"        // client → service: ask for the status
	OpNew         = "new"           // client → service: create a group with this device as its root
	OpRecoveryKey = "recovery_key"  // client → service: what the person does with the recovery key of the group being made, whose code Code is: Name is one of Recovery…
	OpPair        = "pair"          // client → service: add a device by the payload, its digits or code, or by a code of this one when it is empty
	OpJoin        = "join"          // client → service: join a group by the payload, the code of the main device, or by a code of this one when it is empty
	OpProcess     = "process"       // client → service: the person's part in the joining Code: Name is next, yes, no, digits, typed or close
	OpDevices     = "devices"       // client → service: list the group's devices
	OpRemove      = "remove"        // client → service: remove the device Device names (a name or a device ID)
	OpRename      = "rename"        // client → service: give the device Device names the name Name
	OpFreeze      = "freeze"        // client → service: freeze the admin computer Device names
	OpThaw        = "thaw"          // client → service: on the root, unfreeze the admin computer Device names
	OpResolve     = "resolve"       // client → service: on the root, void both histories of every key that signed two; Name answers whose
	OpAway        = "away"          // client → service: Name "on", "off", "hub", "hub-off", "move" (to Device) or "relay": sync over the internet
	OpSync        = "sync"          // client → service: On true or false (for ForMS, 0 for until turned on): sync this device's clipboard with the group, or with Device that one's (no ForMS)
	OpMuted       = "muted"         // client → service: where sync and the mute stand, as sync answers
	OpBug         = "bug"           // client → service: the bug report of the panic before the last restart, as the core made it (empty when none waits)
	OpBugAllow    = "bug_allow"     // client → service: the user allowed it (payload {"always"}), and it goes
	OpBugCancel   = "bug_cancel"    // client → service: the user cancelled it: nothing goes
	OpDismiss     = "dismiss"       // client → service: hide the notice whose ID is Value, on this device
	OpView        = "view"          // client → service: the tiles to draw (docs/apps.md, "What the member shows")
	OpArrange     = "arrange"       // client → service: the user's change of the tiles' order (Header.Arrange), answered as view
	OpNetwork     = "network"       // client → service: take the networks this device is on now as known
	OpMakeAdmin   = "make_admin"    // client → service: on the group's host, make the device Device names an admin (never one whose keys are in a file)
	OpKeyLevel    = "key_level"     // client → service: on the root, set the group's key level to Value (proven or hardware)
	OpTTL         = "ttl"           // client → service: on the group's host, set how long a copy and a secret live in the group to Value, "COPY [SECRET]", durations, "-" keeping one
	OpRecover     = "recover"       // client → service: claim the group with its recovery key, the payload the sheet's text or QR code, or with Name RecoveryCard the YubiKey's PIN
	OpHubs        = "hubs"          // client → service: on the root or an admin with hub, sign the table of main hubs Hubs (names or device IDs)
	OpLeave       = "leave"         // client → service: leave the group: delete its keys and files, keep the settings
	OpInvite      = "invite"        // client → service: make a remote invitation on the hub; answers and a question follow
	OpAnswer      = "answer"        // client → service: Consent answers the service's question during a request; to an invitation, Device names the joining device the user was shown
	OpWatch       = "watch"         // watcher → service: start watching, with what the clipboard holds now
	OpCopied      = "copied"        // watcher → service: the clipboard changed
	OpClipboard   = "clipboard"     // watcher → service: what the clipboard holds, without a change
	OpWrite       = "write"         // service → watcher: put this text into the clipboard; with Kind media, the images paste-media gives
	OpPasteOn     = "paste_on"      // client → service: have the device Device put the payload where its focus is
	OpReceive     = "paste_receive" // client → service: Name "on" or "off": remote paste on this device, or off on Device or All
	OpInject      = "inject"        // service → watcher: put the payload where the focus is, a remote paste
	OpInjected    = "injected"      // watcher → service: how the inject with Seq ended: Error empty, or why not
	OpActionSet   = "action_set"    // client → service: set this device's quick action Actions[0]: on or off, and for whom
	OpActionOn    = "action_on"     // client → service: have the device Device run its action Name
	OpActionOff   = "actions_off"   // client → service: turn every quick action off on Device or All
	OpActionDel   = "action_remove" // client → service: remove this device's own action Name
	OpAct         = "act"           // service → watcher: run the quick action Name in the watcher's session
	OpActed       = "acted"         // watcher → service: how the act with Seq ended: Error empty, or why not
	OpReply       = "reply"         // service → client: the answer to a request
	OpCopyMedia   = "copy_media"    // client → service: copy images or files, the payload their plain-text alternative; part and data messages follow
	OpPart        = "part"          // client → service in copy-media, or a reply in paste-media: the next part (Part), its bytes in data messages; Done ends the parts
	OpData        = "data"          // client → service in copy-media, or a reply in paste-media: the next bytes of the part
	OpPasteMedia  = "paste_media"   // client → service: ask for the images or files of the member's own clipboard; parts follow
	OpCopiedMedia = "copied_media"  // watcher → service: the clipboard changed to an image, as copy-media carries it
	OpConfig      = "config"        // client → service: show the settings, or set the setting Name to Value
	OpRelease     = "release"       // client → service: the payload a Release in JSON, a signed release cbb update fetched, for the group
	OpReleaseFile = "release_file"  // client → service: an archive of the held release that cbb update installed, Value its SHA-256 and Part its size, its bytes in data messages
	OpReleaseGet  = "release_get"   // client → service: the archive of the held release whose SHA-256 is Value, from this device or its peers; a reply with Part, its bytes, then Done
	OpReleaseHeld = "release_held"  // client → service: the signed release this device holds, a Release in JSON, for cbb update when no update server answers
	OpEntries     = "entries"       // client → service: the signed entry points, keys.json and entries.json in JSON ({keys, entries}), from cbb update or a string, for the group
	OpEntriesGet  = "entries_get"   // client → service: the signed entry points this device holds, in the same JSON
	OpConfirm     = "confirm"       // cbb → service: the challenge that confirms an admin action on Windows (member/src/confirm.rs)
	OpUpdateWay   = "update_way"    // client → service: the VLESS settings, a tunnel.VLESS in JSON, by which cbb update reaches the mirror on the hub's forwarder; empty without VLESS
	OpReleaseWant = "release_want"  // client → service: on a hub, the names of the held release's archives the group's members update from and it does not hold, in JSON, for cbb update to download
	OpKeyboard    = "keyboard"      // client → service: Name "on" (Keyboard the settings), "off", "pair", "accept" or "refuse" (Device the address of the device that asks to pair), "forget" (Device a paired device's address), "type" (the payload) or "" (status): this computer as a Bluetooth keyboard
	OpKeys        = "keys"          // uinput helper (root) → service: may it press Name ("paste" or "enter") for the user Value, under the grant Keys of an inject
	OpMute        = "mute"          // client → service: mute Device for ForMS, 0 for until unmute: its copies then stay its own
	OpUnmute      = "unmute"        // client → service: end the mute of Device
	OpRemote      = "remote"        // client → service: Name "add" (Address, Value the kind, NewName, Consent), "code" (Code), "cancel", "remove", "pastes" (Value on or off), "type" (the payload), for the TV Device, or "" (status): this device as a TV's remote
)

// What OpRecoveryKey's Name asks: to see the recovery key of the group being
// made, that the person kept it or goes without it, or that they want no group.
const (
	RecoveryShow  = "show"
	RecoverySaved = "saved"
	RecoverySkip  = "skip"
	RecoveryClose = "close"
)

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
	// catalogue the refusal is (cbb_core::refusal: "locked",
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
	// Leave, in recover, names the devices that do not stay in the group,
	// by name or device ID, such as a lost root.
	Leave []string `json:"leave,omitempty"`

	// Keyboard, in keyboard on, are the Bluetooth keyboard's settings.
	Keyboard *Keyboard `json:"keyboard,omitempty"`

	Code    string   `json:"code,omitempty"`     // remote code: the code the TV shows
	Address string   `json:"address,omitempty"`  // remote add: the TV's address
	Name    string   `json:"name,omitempty"`     // a device name
	NewName string   `json:"new_name,omitempty"` // remote add: the TV's name
	Device  string   `json:"device,omitempty"`   // remove, rename, freeze, thaw, make_admin, sync: the device, by name or ID; sync without it is this device's; away move: the new hub
	Consent bool     `json:"consent,omitempty"`  // away on, admin of a device with file keys: the user agreed to what the warning says; answer: yes
	Force   bool     `json:"force,omitempty"`    // away hub-off: go on although it is the last hub
	Status  *Status  `json:"status,omitempty"`
	Devices []Device `json:"devices,omitempty"`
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
	// On is sync's on or off.
	On     *bool `json:"on,omitempty"`
	Images bool  `json:"images,omitempty"`
	Files  bool  `json:"files,omitempty"`
	HTML   bool  `json:"html,omitempty"`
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
// frozen_holding, checkpoint_stuck, device_left, returned_after_removal, or
// refused: a command this device refused for a switch its user can turn on,
// with why, by and at_ms) with its arguments (device, devices, name, percent,
// removals, days_left), and whether the user may hide it.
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
	// LeftOldGroup says that the device left a group made before 0.6 when
	// the service started, since 0.6 does not read its records: the group
	// is set up again.
	LeftOldGroup bool `json:"left_old_group,omitempty"`
	// KeyLevel is the group's key level: proven when it requires
	// attestation of its root's and admins' keys, else hardware (D-151).
	KeyLevel string `json:"key_level,omitempty"`
	// KeysIn says where the key of the group's records on this computer is:
	// "tpm", "secure-enclave" or "file".
	KeysIn string `json:"keys_in,omitempty"`
	// Port is the open port for the group's other devices; 0 when there is
	// none.
	Port int `json:"port,omitempty"`
	// Quiet lists the interfaces of this device while it is on none of its
	// group's networks, where it keeps silent (cbb network changes that).
	Quiet []string `json:"quiet,omitempty"`
	// TTLMS is how long a copy lives in the group, as the group's records
	// set it (five minutes by default); every device's copies carry it.
	TTLMS int64 `json:"ttl_ms,omitempty"`
	// SecretTTLMS is how long a secret lives in the group (a minute by
	// default).
	SecretTTLMS int64 `json:"secret_ttl_ms,omitempty"`
	// Frozen says that the records freeze this admin computer's admin key:
	// the others refuse it until the group's root or an admin phone
	// unfreezes it.
	Frozen bool `json:"frozen,omitempty"`
	// Stop says how far the group's records stop the exchange: "secrets"
	// (no member sends a secret) or "full" (the members exchange records
	// only), empty when nothing stops; Conflicts say why
	// (docs/protocol.md, section 10).
	Stop string `json:"stop,omitempty"`
	Role string `json:"role"`
	OS   string `json:"os,omitempty"` // this device's operating system
	// Mode is shared while sync is on and own while it is off; "" when in
	// no group. SyncUntilMS is when sync that is off turns on again by
	// itself, in Unix milliseconds; 0 for until it is turned on.
	Mode        string `json:"mode,omitempty"`
	SyncUntilMS int64  `json:"sync_until_ms,omitempty"`
	// Bug says that a panic before the last restart waits for the user to
	// allow or cancel its bug report (OpBug, OpBugAllow, OpBugCancel).
	Bug bool `json:"bug,omitempty"`
	// Muted says that this device is muted, its copies its own, until
	// MutedUntilMS in Unix milliseconds, 0 for until it is unmuted.
	Muted        bool     `json:"muted,omitempty"`
	MutedUntilMS int64    `json:"muted_until_ms,omitempty"`
	Peers        []Device `json:"peers,omitempty"`
	// Why says why this device does not sync, the reason that stops the
	// most first (cbb_core::why, docs/apps.md "Why it does not sync");
	// empty when everything syncs.
	Why []WhyReason `json:"why,omitempty"`
	// Paste is remote paste on this device; nil when in no group.
	Paste *Paste `json:"paste,omitempty"`
	// HubAllow is the Hub setting: on, this computer is one of the group's
	// hubs while sync over the internet is on here (cbb global hub allow).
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
	// What the tray shows as well, and the service gives once the way over
	// the internet and the commands between the devices are written
	// (docs/bus.md, "Not built"): sync over the internet, nil while it is
	// off; the notices about the group; the conflicts that stop it; and how
	// many records of a later version this member keeps.
	Away      *Away      `json:"away,omitempty"`
	Notices   []Notice   `json:"notices,omitempty"`
	Conflicts []Conflict `json:"conflicts,omitempty"`
	Newer     int        `json:"newer,omitempty"`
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
// sends or fetches on the local network and over the internet, in bytes, and the copy it is
// fetching, if any.
type Media struct {
	MaxCopy     int64  `json:"max_copy"`
	MaxCopyAway int64  `json:"max_copy_away"`
	Failed      string `json:"failed,omitempty"`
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

// Away describes sync over the internet on this device.
type Away struct {
	Hub       bool   `json:"hub,omitempty"`        // this device is one of the group's hubs
	HubDevice string `json:"hub_device,omitempty"` // on a client: the hub it uses
	Through   bool   `json:"through,omitempty"`    // on a client: connected to the hub over the internet now
	Relay     *Relay `json:"relay,omitempty"`      // on a device that meets the others at a relay; nil without one
	Error     string `json:"error,omitempty"`      // what went wrong last, for the user
	Detail    string `json:"detail,omitempty"`     // the underlying error, for debugging
}

// Relay describes a device's link to its blind relay.
type Relay struct {
	Endpoint string `json:"endpoint"`
	Project  bool   `json:"project,omitempty"` // the project's own relay, which the apps name
}

// Device is a member as status shows it, or a device of the group as
// devices lists it.
type Device struct {
	ID    string `json:"id"`
	Name  string `json:"name,omitempty"`
	Role  string `json:"role,omitempty"`
	OS    string `json:"os,omitempty"`    // its operating system; "" when unknown
	Store string `json:"store,omitempty"` // where its keys live: group.StoreFile, StoreHardware, StoreProven or StoreRootless; "" when the member does not say
	// Form, OSVersion, Version and MAC are what its hello says about its
	// device; "" when it says nothing or is not connected.
	Form      string `json:"form,omitempty"`
	OSVersion string `json:"os_version,omitempty"`
	Version   string `json:"version,omitempty"`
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
	LastSeenMS int64 `json:"last_seen_ms,omitempty"` // when this member last saw it connected, Unix milliseconds; 0 if never
	Self       bool  `json:"self,omitempty"`         // this device
	Listed     bool  `json:"listed,omitempty"`       // it has a device record; a member that joined before the list existed may have none yet
	// ForwardOnly says that its record makes it a hub that only passes
	// the copies on: none is sealed to it (docs/protocol.md, section 11).
	ForwardOnly bool `json:"forward_only,omitempty"`
	Hub         bool `json:"hub,omitempty"` // one of the group's hubs, as this device knows: itself while it is a hub, or a hub whose offer it keeps; Away.HubDevice says which one it uses
	// What the tray shows as well, and the service gives once hubs are
	// written: what the member can do ("admin", "dials", "hub"), whether it
	// may be a hub, and its network card's address.
	Caps   []string `json:"caps,omitempty"`
	MayHub bool     `json:"may_hub,omitempty"`
	MAC    string   `json:"mac,omitempty"`
	// Actions is what this device may do to it now, as the records and the
	// devices' state allow, so that the apps show these and no others.
	Actions []string `json:"actions,omitempty"`
}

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
