<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Threat model

For engineers and security reviewers: what Connect Beyond Borders protects, which adversaries it
models, where its trust boundaries sit, and which defence and source code address each threat.
Items not yet implemented are marked **open**. For the normative wire specification, see
[Protocol](protocol.md); for vulnerability reporting, see [SECURITY.md](../SECURITY.md).

**On the bus.** The service and the phones run on the [Ciphered Private Bus](bus.md), which proves
who is in the group and seals what passes between two devices. A defence whose path is not in this
repository is that of release 0.6, and the path is one of
[its sources](https://github.com/HunterEwok/cbb/tree/v0.6.3).

## Assets

| Asset | Why it matters |
|---|---|
| Clipboard content | Passwords, codes, private text, images, and files |
| Hidden texts (marked by a password manager or `-hidden`) | Most sensitive copies; no screen or log may show them, and they must expire promptly |
| Group authority keys (the owner key at the main device, the recovery key) | Whoever holds one can admit devices and read future copies: with the owner key until the group moves to another main device, with the recovery key until it is used |
| Device keys | Whoever holds them can impersonate that device until it is removed |
| Device control (remote paste, quick actions, sync modes) | A device of the group can type into another one or lock, sleep, or restart it |
| Group metadata (device list, names, activity timing) | Reveals to a server or network which devices exist and when they communicate |
| Distributed binaries and packages | A tampered release executes code on user devices |

## Adversaries

| Adversary | Capabilities | Out-of-scope assumptions |
|---|---|---|
| **Device on the local network** (guest, IoT device) | Observe and inject LAN traffic, spoof mDNS, run a rogue member | Cannot break TLS 1.3 or signatures |
| **Network on the path** (café Wi-Fi, ISP, censor) | Observe, drop, tamper with, or block internet traffic | Cannot break TLS 1.3 or signatures |
| **Server operator** (of the project's server with mailboxes, hosting provider) | Inspect what passes, keep logs, drop, delay or repeat packets, take the disk | Cannot read inside TLS to another server, the wrapper of a unit, or the bus |
| **Thief with a physical device** | Read unencrypted disk contents; access whatever a phone lock permits | Cannot use hardware-gated phone keys without the user's face, fingerprint, passcode, or app PIN |
| **Compromised member** | Perform any member action; read copies sent to it | Cannot exceed its role, read what goes to another device alone, or speak for it |
| **Compromised server of the person's own** | Like the operator of a server: withhold or repeat packets, see when and how much | Cannot read what the bus sealed, forge what a device says, or act as the main device |
| **Compromised admin** | Everything a compromised member can; give the main device the code of another device than the person means, and read the code of a new device that the person gives it | Cannot admit, remove or rename a device, or change a setting of the group: the main device does it, and asks its person |
| **Local user on a shared computer** | Run processes under their own user account | Cannot read service state files or connect to the admin socket |
| **Supply-chain attacker** | Tamper with dependencies or build infrastructure | Cannot sign releases with the project's offline release keys |

**Out of scope:** An attacker with root or administrator privileges on a group device, and the
operating system's local clipboard (readable by any process running under the signed-in user).

## Trust boundaries

1. **The device.** On computers, the service runs under its own unprivileged account; the admin
   socket admits only root or Windows administrators, and the control socket admits only root and
   the `cbb` group (`_cbb` on macOS). On phones, authority keys stay in hardware behind biometrics
   or passcode. On Aurora OS 5, the key of the group owner sits in OP-TEE behind the app's own PIN; because Aurora OS provides no trusted input path, the PIN passes through app memory to
   OP-TEE, and the app wipes its own bytes of it at once and clears the dialog's fields (copies
   Qt Quick keeps of a field's text are out of its reach), stopping anyone holding an unlocked
   phone (compromised code inside the app or root is out of scope).
2. **The local network.** Every connection uses TLS 1.3 with certificates that name nobody. Inside it
   each end proves first that it knows the secret of the group, and the bus then proves the device ([On the bus](bus.md#over-the-local-network)). The port accepts only
   private, unique-local, and link-local addresses (and on routers, only home-zone interfaces).
3. **What is between two devices.** The bus encrypts every message for one device and proves who sent it. A
   server with mailboxes passes the bus's packets on, and cannot read, alter or
   forge them.
4. **The internet.** Over the internet, members reach a [server with mailboxes](mailbox.md), the project's
   or one that the person runs, over TLS 1.3. The server sits on this boundary, holds no key of the
   group, and carries only what the bus sealed.
5. **The release pipeline.** Binaries build in CI with pinned actions, `SHA256SUMS`, and build
   provenance, and are signed outside CI with the project's offline hybrid keys.

## Threats and defences

STRIDE categories: **S**poofing, **T**ampering, **R**epudiation, **I**nformation disclosure,
**D**enial of service, **E**levation of privilege.

| # | Boundary | STRIDE | Threat | Defence | Where |
|---|---|---|---|---|---|
| 1 | Local network | I | A LAN observer reads traffic | The bus encrypts every message under the keys of the session; TLS 1.3 around it hides which devices speak | `core/src/bus`, `engine/src/cpb/lan.rs` |
| 2 | Local network | S | A rogue LAN device impersonates a member (for example via mDNS) | A device counts as online once a packet opens under the keys of its session, which only a device of the group has; a connection that only repeats an announcement ends after a minute, and such connections are few (`docs/bus.md`, "Over the local network") | `core/src/bus/link.rs`, `core/src/bus/node.rs` |
| 34 | Local network | I | A stranger, or a device that was removed, recognizes the group's devices from place to place by what they send | A device connects only to an announcement with a mark of the group's secret, and names itself only after the other end proved that secret, bound to the TLS exporter of this connection; the secret changes at each removal, and the one before serves 24 hours (`docs/bus.md`, "The local secret") | `core/src/bus/recognition.rs`, `core/src/bus/local.rs`, `core/src/bus/link.rs` |
| 35 | Local network | I | Someone records connections and breaks the key exchange later | X25519MLKEM768 is the only key exchange between two devices; the bus's messages inside have keys of their own | `core/src/tls/provider.rs` |
| 3 | Local network | S | An attacker guesses or intercepts a pairing code | CPace inside TLS bound to the TLS exporter: one online guess per attempt, 3 attempts per 5-minute window, no offline guessing; code never passed on the command line | `core/src/join`, `member/src/pair.rs`, `member/src/joining.rs` |
| 4 | Local network | S | Man-in-the-middle attack during phone QR pairing | QR code carries the pairing secret spent in CPace bound to the TLS exporter, as in threat 3 | `core/src/join`, phone kits |
| 5 | Local network | D | Flood of TCP connections | At most 16 connections of strangers, 4 from one address, each with 10 seconds, 8 messages and one deadline for its whole handshake; at most 1,024 connections and 1,024 places in all; a device of the group that is online keeps its connection. Residual (Low): a LAN host using multiple addresses can fill the strangers' places and delay a device that connects | `core/src/bus/link.rs`, `engine/src/cpb/lan.rs` |
| 6 | Internet | I, T | Path observer reads or alters internet traffic | The bus seals every message between two devices; around it goes TLS 1.3 to a server whose key or certificate the device checks before it sends anything ([A server's address](mailbox.md#a-servers-address)); **open**: there is no cover traffic | `core/src/bus`, `engine/src/mailbox/trust.rs` |
| 7 | Internet | S, D | Strangers reach the open port of a server of the person's own | The server is a program apart, which holds no key of a group and needs no device of one beside it; it answers only who names its secret path, and everybody else as a web server does; handshakes, waiting connections, and work are limited by source ([shares](mailbox.md#shares-of-a-source)). On Linux it closes itself to all files but its own folder | `mailbox/src/server.rs`, `mailbox/src/gate.rs`, `mailbox/src/confine.rs` |
| 39 | Internet | S | A device that was removed, or a server that the group left, uses what it knows at the next server | The path of a server lets a removed device use its room, never read. Each server has mailboxes of its own: what the one before heard opens, erases and closes nothing at the next, and does not show which mailboxes belong together ([When the server changes](bus-group.md#when-the-server-changes)) | `core/src/bus/away.rs`, `core/src/bus/card.rs` |
| 8 | Internet | I | Censor detects and blocks the way to a server | There is one connection to a server, handshakes are few, and lengths and pauses are random. A server behind a website on port 443, with its secret path, answers a probe as the website does. **Accepted**: this promises no way around a block. The first message of TLS shows rustls and no browser, and a censor can block by it, by the address or by the name, and see a connection that stays open for days | `engine/src/mailbox/wire.rs`, `core/src/mailbox/pad.rs` |
| 40 | Internet | S | Someone reads an invitation on its way (a messenger, a photo of the QR code) and comes with it first | It lets nobody in: the person at the main device compares the fingerprint of whoever came with the one that the new device shows. A No ends the invitation, and the device that comes second hears that another one was first. The new device knows the main device by the hash of its code, so the reader cannot play the main device to it. **Accepted and disclosed**: the reader can use up the invitation, and gets the secret path of a server of the person's own, which gives room there and nothing to read ([From another network](bus-joining.md#from-another-network)) | `core/src/bus/node/far.rs`, `core/src/bus/joining.rs` |
| 41 | Internet | D | Whoever has an invitation floods its door | The door is a mailbox with the limits of the server. Until the bus knows a guest, the main device takes 16 messages of it, and 256 KiB in a minute from all guests; it goes to no other server for them. The end of the invitation closes the door | `core/src/bus/node/far.rs`, `mailbox/src/gate.rs` |
| 9 | Internet | I | Server learns device identities | A mailbox has a name made from a random secret, and the server sees no name, no device key, and not who a tag is; it can work out which mailboxes belong together ([What the server can see](mailbox.md#what-the-server-can-see)) | `core/src/mailbox`, `mailbox/src/boxes.rs` |
| 10 | Internet | I | Server observes communication timing and addresses | **Accepted and disclosed**: the server sees addresses, timing, and sizes; `cbb` and the apps ask for consent before a device goes over the internet | `member/src/global_cli.rs` |
| 11 | Internet | D | One group or few hosts exhaust a shared server | Multi-level payer caps per address, network, wide network, and IPv6 provider ([The servers' budget](relay-budget.md), [shares](mailbox.md#shares-of-a-source)) | `mailbox/src/gate.rs`, `mailbox/src/budget.rs`, `mailbox/src/limits.rs` |
| 12 | Device | I | Thief copies keys from disk | Hardware key storage where available (phones, Linux and Windows TPM 2.0, Mac Secure Enclave); service-only file permissions otherwise. **Accepted and disclosed**: where a device keeps its key is its own word, said at the door before its connection is protected; the person sees it as such, a device that did not say shows as unknown, and a changed program or somebody on the path can claim hardware. The kind of a device (computer, phone, watch or small device) is the same unprotected word at the door: the main device notes it once, and a false one is not corrected later | `member/src/tpm.rs` ([what it protects from](tpm.md#what-it-protects-from)), `member/src/sekey.rs`, `internal/tpmkey`, `internal/sekey`, `internal/group/keys.go` |
| 13 | Device | E | Thief uses a phone's root or admin key | Hardware enforces user verification (face, fingerprint, passcode, or OP-TEE PIN) per signature; Android binds verification via `CryptoObject`. Where the chip makes ML-DSA keys, the owner key is [born in it](bus-owner.md#an-owner-key-born-in-the-chip) and cannot be copied | Phone kits (`SecKeySigner`, Android Keystore `Keys`/`Authenticator`, OP-TEE, HUKS) |
| 14 | Group | S | Removed device continues participating | The host signs a state of the group without the device; every device that has it begins no session with the removed one and seals nothing to it ([Removing a device](bus-group.md#removing-a-device)) | `core/src/bus` |
| 15 | Group | E | Stolen admin computer changes the group | Only the main device makes an admin and takes the rights back; an admin signs no change of the group, and what it may start, adding a device, a person confirms at the main device (threats 36 and 37), or at the admin itself where the group owner allowed that. The apps say before the yes that whoever copies the key file of an admin acts as it. When the group owner lets admins add devices alone, the owner key opens only with a secret that the admin keeps under the user verification of its system, and the host signs nothing but the admission. **Accepted and disclosed**: who has such an admin device and passes its verification can add a device unseen; a changed program on the host can keep the secret that comes and sign anything with it; and an old copy of the lock put back on the same host opens with the same secret. The message that ends the group does not open with it. The keys of the group owner lie in a file only with the consent of the person who makes the group or moves it to a device without hardware for them | `core/src/bus/settings.rs`, `engine/src/cpb/owner.rs`, `engine/src/cpb/locks.rs` |
| 36 | Group | S, E | An admin that was broken into gives the main device the code of its own device in place of the new one, under the name the person expects | The main device accepts nothing by itself, unless the group owner lets this admin add devices alone (threat 15). Its question names the admin that brought the code and what the device says of itself. **Accepted and disclosed**: the name, the kind and the place of the key are the device's own word, so a person who expects a device at this moment may say yes to the wrong one; the new device then goes on showing its code, and the person removes the other one | `core/src/bus/carried.rs`, `core/src/bus/node/joining.rs`, `engine/src/cpb/joining.rs` |
| 37 | Group | S | An admin that was broken into uses the code of a new device to play the main device, and leads the new one into a foreign group | **Accepted and disclosed**: the code is all that a new device knows of its group. No question comes up at the main device, and the new device shows other devices than the person's own; the person leaves the group there and joins again with the code scanned on the main device | `core/src/bus/joining.rs` |
| 38 | Local network | I | An admin that was broken into puts addresses into a code to learn which of them answer the main device | A code has 6 addresses at most; the main device tries only private ones, never itself. Whatever goes wrong on the way, the admin hears the same word, and not before the five minutes of the code are over; wrong digits are told of typed digits alone, never of a QR code (`docs/bus-joining.md`, "An admin carries the code") | `core/src/bus/carried.rs`, `engine/src/cpb/lan.rs` |
| 16 | Group | E | Main device (*root*) is lost | The recovery key (ML-DSA-87), which no device keeps, moves the group to another device and keeps the remaining ones. That device makes an owner key of its own, so the one in the lost device signs nothing for whoever knows of the move | `core/src/bus/moving.rs`, `cbb recovery` |
| 17 | Group | T | A device pushes the order of copies far ahead | A copy more than 2 minutes ahead of the group's time is refused | `core/src/bus/clip.rs` |
| 18 | Group | T, R | Replayed or forged command (paste, action, mode) | The bus proves the sender and gives a request to the target once at most; a command older than 10 s is refused; the target logs pastes and actions by sender | `core/src/bus/command.rs`, `member/src/remotepaste.rs`, `member/src/actions.rs` |
| 19 | Device control | E | A device types into or restarts another one without user consent | Only a device of the group sends commands. **Accepted and disclosed**: the devices of a group are one person's, so one that joins allows all of it, and says so before (`cbb pair`, **Before you join** in the apps). Its user turns remote paste, Enter, the consoles and each action off there, and only there on again; any device turns them off on all others; nothing is typed on lock and login screens | `member/src/remotepaste.rs`, `member/src/actions.rs`, `member/src/lockcheck.rs` |
| 20 | Device control | E | Pasted text executes as a shell command | Control characters are stripped; text containing line breaks is rejected where the user turned Enter off; the session's agent, the tmux and console helpers and the Mac app press Return or skip the lock check only when the user's own `paste-consent.json` (unwritable by the service account) allows it too | `member/src/agent/put_in.rs`, `member/src/pastehelper.rs`, Mac app `PasteTarget` |
| 21 | Device control | E | Custom quick action abused as an arbitrary shell | Runs by full path with fixed arguments and no shell, as the signed-in user, with a 15 s timeout, configured only in that user's `own-actions.json` (unwritable by the service account) | `member/src/agent/own.rs`, `member/src/actions.rs` |
| 22 | Device | I | Another local user reads the clipboard via the service | Control socket restricts access to root and the `cbb` group (`_cbb` on macOS); group changes require the admin socket or interactive confirmation | `internal/control`, `member/src/control.rs`, `member/src/sys/acl_windows.rs` |
| 23 | Device | E | Network parser bug compromises the host | Memory-safe languages (Rust and Go); unprivileged service inside a systemd sandbox (`NoNewPrivileges`, `ProtectSystem=strict`, no capabilities, restricted address families and syscalls) | `packaging/linux/cbb.service` |
| 24 | Device | I | Hidden text persists past its lifetime | It is unsealed only in memory, has no formatting, leaves the clipboard after the group's lifetime of hidden texts (60 s default), and a server erases its packets then; what was on its way lies on a disk only under a key that was never there | `member/src/board.rs`, `core/src/bus/clip.rs` |
| 25 | Device | E | Received file executed as a program | Received files have non-executable permissions, receive macOS quarantine attributes and Windows Mark of the Web, and have path names sanitized | `member/src/files.rs` (`mark_download`), Mac app `PasteTarget` |
| 26 | Release | T | Tampered release binary reaches users | CI builds with pinned actions, `SHA256SUMS`, and build provenance; offline hybrid signing (ECDSA P-256 + SLH-DSA-SHA2-128s) outside CI with root keys on two YubiKeys (slot 82), release keys on YubiKeys (slot 83) or Mac Secure Enclave, and a channel key on `cbb.tools` renewing only `stable.json`; installers and updaters verify against pinned roots, also what another device of the group gives | `.github/workflows/release.yml`, `internal/release`, `core/src/release.rs`, `packaging/get.sh`, `tools/release-sign` |
| 27 | Release | T | Vulnerable or unauthorized dependency | Minimal dependencies; `govulncheck`, OSV-Scanner (Rust, Android, Windows app, tray app, npm), and `cargo-deny` (licenses and sources) run in CI | `.github/workflows/ci.yml` |
| 28 | Intermediaries | I, T, S | Whoever is between two devices reads, modifies, or forges a copy | The bus encrypts each message for one device and authenticates the sender; the wrapper of a unit in a mailbox hides the bus's header from the server and proves nothing, so nothing rests on it | `core/src/bus`, `core/src/bus/unit.rs` |
| 29 | Intermediaries | I | The server infers what passes | Units of one size; what waits in a mailbox goes in 1, 2, 4 up to 64 units; the wrapper hides sender, session and length; **accepted**: the server sees the address of a device, when it is connected, which mailbox gets how many units and how long they may lie | `core/src/mailbox/unit.rs`, [The exchange](bus-exchange.md#over-a-server) |
| 30 | Release | T | Network attacker tampers with ZX Spectrum Next files fetched over HTTP | Each `CBB` binary verifies the SHA-256 of the overlay, driver, and Pi `cbb` it installs; `.cbb update` accepts a newer `CBB` only from signed `zxnext.json` verified by the Pi's `cbb` against pinned release roots and rejects downgrades; **accepted**: the initial `.http` bootstrap trusts the network (see Residual risks) | `apps/zxnext/src/cbb.c`, `member/src/next.rs`, `internal/release/zxnext.go` |
| 31 | Internet | I | A push platform (APNs, FCM, Push Kit, UnifiedPush) or `cbb-wake` learns what a phone is woken for | A push holds nothing of the group: it says only whether the person sees a notification, and the phone shows one phrase of its own (on HarmonyOS the service sends that phrase, always the same). What waits comes from the device that has it, over the bus. The request names no group, no device and no reason; **accepted**: both see when a phone is woken (see Residual risks) | `core/src/bus/waking.rs`, `core/src/wake.rs`, `member/src/pushd` |
| 32 | Device | I, E | Bug in an iOS app extension leaks signing keys | The share extension holds no keychain access group at all: it only leaves what it shares in the app group's queue. The app has no extension that opens a push: iOS shows the one phrase that the app itself holds | `apps/ios/ShareExtension/ShareExtension.entitlements`, `tools/repocheck/entitlements.go` |
| 33 | Internet | D, S | A stranger, or a device that was removed, wakes a phone | Only the devices of the group have the address of a phone. The service seals it with a key that nobody else has, so nobody makes one. It limits how often a phone is woken and how often one source asks. After a removal each phone gets another address, and the service takes the old ones no more; **accepted**: until a phone has asked for it, the removed device can wake it, no oftener than these limits | `member/src/pushd/address.rs`, `member/src/pushd/budget.rs`, `member/src/pushd/voids.rs` |

## Residual risks

- **Compromised readers**: Any device with reading rights can read all future group copies, and
  anyone holding the owner key or the recovery key can add a reader. Restrict the group to devices you
  control, and keep authority keys in hardware.
- **File-backed keys**: Devices without a TPM 2.0 or Secure Enclave (and small devices) store keys
  in files that an attacker with disk access can copy. Use full-disk encryption and remove a lost
  device immediately.
- **A command carries no signature of its own.** The bus proves to the target which device sent it, but the
  target cannot prove that to somebody else later. Its log is its own word.
- **A removed device still knows the mailboxes** of the others. It can put junk there, up to the
  room of the tier (4 MiB on the project's server) and for at most an hour each. The devices drop it, since the bus does not know
  the sender, but a full mailbox takes no copy meanwhile. A device that leaves the group
  and joins again has a new mailbox.
- **A server of one's own on a Mac or FreeBSD** has a user of its own, but no sandbox of the system around it as on Linux
  ([A server of your own](admin/server.md)). Whoever breaks into it can open connections and read what every user may read.
- **Server metadata**: A server observes client IP addresses and activity times (threat 10).
- **What the local network shows**: Everybody on it sees that CBB is used there, by the announcements and
  by the search for them, which address connects to which, when, and how much is sent. A computer
  announces itself and opens its port only on the networks where it met its group, and only searches
  on others. A phone announces itself on every network while its app is on the screen; with its
  exchange off it does nothing there.
- **A mark played back** within 20 minutes in another place, or put in front of an address by who
  took it, makes a device of the group connect. That shows that some device of the group is there, not
  which one. Who passes a whole connection on between two networks learns that both have a device of one
  group; the bus still proves both ends to each other.
- **The secret of the local network taken out of a device** shows, until that device is removed, that a
  device of the group is near, but not which, and gives no copy. The devices that did not meet the host
  since a removal are still recognized by the removed device, and name themselves to it.
- **A lost host** in a stranger's hands holds the return keys. It recognizes each device that did not
  meet the new host yet, and that device names itself to it. So does whoever has the recovery key, from which the
  return keys are made.
- **A lost host** also holds the former secret of the local network, by which the new host recognizes devices
  until each of them has come and a day more, at most 35 days, and for a day after each removal meanwhile. So long it sees that the new host is near, and so does a device
  of the group that is removed after the move. When all have come the new host takes only the present secret.
- **A used recovery key** signs no change of the group for a device that knows of the move, and opens no copy made after
  it. It can do two things to a device that was off since before the move: together with a copy from then it makes a main
  device of the group as it was, or ends that group, and the device follows whom it meets first. And it can confirm another owner key
  to a device that heard of the move and has no list of devices from it yet; the next move ends that.
  So destroy it as soon as
  CBB says that another device has the new copy; a key on a YubiKey CBB erases itself
  ([Moving the group](bus-owner.md#moving-the-group)).
- **A changed program on the host** cannot take an [owner key that was born in the chip](bus-owner.md#an-owner-key-born-in-the-chip) away.
  It can still show the person one change and have another one signed when they confirm, since a chip signs bytes and does not know what they
  say; on an iPhone and a Mac the changes of the next 30 seconds too. On a Mac those bytes pass through the session of the person at the screen, so a program that
  took over CBB's own programs there can have others signed. What the chip knows its key by goes to the agent for a signature
  alone, and is of no use without the person.
- **A copy of the group may be behind.** The device that takes the group over sees only the copies in its
  reach. When none of the devices there heard of the last removal, the list has the removed device again, and no
  warning says so. After every move look at the list of devices, and remove again whoever does not belong there.
- **Phones and computers of the group keep a copy of it**, and so does a stolen one. It has the names of the
  devices, the group's settings and no key. With the recovery key and any of these devices the group can be
  taken, so keep the key apart from them. On the main device you choose which devices keep a copy.
- **A device that takes the group over from outside it** asks for the copy on the local network. Who listens there
  sees that it asks and about how much comes, and no name of a device. A device that was removed can answer it: name a
  later state, say that the key was used, or give its old copy. The copies of other devices count beside it, and the
  person sees who gave the one that is used. It can also take up the few answers a minute that a device of the
  group gives, which delays the new device.
- **A clock set by a stranger** makes an old mark fit again, or keeps two devices from finding each
  other; the app then says that a clock is wrong. The proof uses no time.
- **The devices of a group see what the others are**: Every device tells each other one of its group,
  and nobody else, its system and the system's version, its kind, the version of CBB and, on Linux, the
  MAC address of its network card. A version of a system tells which of its faults are still open there.
- **Push metadata**: Push platforms and `cbb-wake` see when a phone is woken, and whether it shows a
  notification. A platform also knows the app and the phone, and `cbb-wake` the push token, the network address of
  the device that asks and, of HarmonyOS, the phone's language (threat 31). Without notifications for a closed app in the phone's settings there is none of it.
- **ZX Spectrum Next initial download**: The first `.http -h cbb.tools -u /zxnext -f CBB` download
  runs over plain HTTP because neither `.http` nor the ESP8266 supports TLS. On an untrusted
  network, download `cbb-zxnext.tar.gz` from the signed release and copy `CBB` to the SD card
  manually (`apps/zxnext/README.md`, "What is checked").
- **An admin that was broken into** knows the codes of the new devices that the person gives it, which the
  bus means for the new device and the main one alone. It can put its own device in the place of the new one
  (threat 36) or lead the new one into a group of its own (threat 37). Both need the person at that moment, and both
  show afterwards. To keep the code from any admin, scan it on the main device.
- **Addresses in a code** (threat 38): the main device tries the private addresses that an admin gives it, also
  one in another network that it reaches over a route or a VPN. It says nothing of what it found, but
  whoever listens there sees it come.
- **A faulty root**: Members trust the root's checkpoints, which say what stays in the group; a
  member counts any checkpoint that keeps more than the honest writer would ([protocol](protocol.md),
  "Checkpoints"). A root device whose client writes wrong checkpoints (a bug or a modified
  build, not a stolen key: the person still controls it) can therefore leave the group in states
  the honest writer never makes. Five of them stay: records that a member's waiting checkpoints
  keep aside fit one root's room, so checkpoints that keep more than that split the members (the
  limit N-1); a device whose admission such a checkpoint leaves out, without a removal, never
  learns it is out of the group and keeps waiting for copies; a checkpoint that leaves out
  every device leaves the members who counted it apart from the rest until the next change of
  root (`cbb recover`); a checkpoint that leaves out the root's own device leaves the root
  alone, as the other devices no longer talk to it, until the next change of root; and a new
  root's checkpoint that prunes the new root's own first records leaves a device that takes the
  change later, after a restart or back from away, waiting for them until the next change of
  root. None of them lets a device read more than it may. Keep the root on an
  official build; the group simulator runs a root that writes such checkpoints and expects only
  these (`sim::KNOWN`, [testing](testing.md)).
- **Programs of the user on Linux**: On Linux and the other Unix systems the service cannot tell
  CBB's programs from other programs of the same user, unless the administrator turned on the
  labels of the next point: a program may connect and then start
  `cbb agent` in its place, or start it with a library of its own. So every program of a user
  in the socket's group counts as CBB's: it may speak the app API as that user and take the
  remote pastes and quick actions meant for that user's session, no more than it can already do
  with the session's clipboard (below). Changing the group still takes the admin socket and the
  person's confirmation. Keep only your own users in the group; on a Mac and on Windows the
  service checks the program's signature instead.
- **Labels on Linux**: With `labels.sh enforce` the service takes only programs with the label of CBB from
  AppArmor or SELinux ([design](design.md#labels-on-linux)). The label says which program connected, not who
  asked it to: a script of the user that runs the real `cbb` passes, and so does one that presses keys in a
  window of CBB. Under AppArmor two more ways stay open to a program without a profile, as most
  programs of a user are. It may debug `cbb` with `ptrace` and run its own code in it, since AppArmor asks only the
  profile of a debugger; the setting `kernel.yama.ptrace_scope` leaves it to root from the value 2 on, except where
  programs may open user namespaces. And it may take the label on by itself (`aa-exec -p cbb`) while
  `kernel.apparmor_restrict_unprivileged_unconfined` is 0, as on Debian and Ubuntu 24.04. So under AppArmor the label stops a program that does not
  aim at CBB, and not one that does. The policy for SELinux closes both ways, but not for a user in a domain
  other than `unconfined_t`, whose `cbb` gets no label. The window loads plugins of GTK and GStreamer, and under SELinux also
  those that the user's own folders and variables name. Therefore the label takes away no confirmation, and whoever is root passes in any case.
- **Local OS clipboard**: Any process running as the signed-in user can read the local clipboard;
  Connect Beyond Borders cannot isolate copies from other programs on the same desktop.
- **Hardware testing coverage**: Components not yet tested on physical hardware are listed in
  [Status](../README.md#status); Linux and Windows TPM paths in particular are tested against a
  software TPM and a virtual machine.
