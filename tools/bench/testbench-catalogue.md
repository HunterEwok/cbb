<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The bench's test catalogue

For the project maintainer and release testers. This reference lists every test case for the
hardware test bench (`tools/bench`), one row per case, grouped by product area,
along with how it runs and any hardware, account, or dependency it requires. Cases whose required
hardware, account, or dependency is absent stay in the catalogue and list the requirement in the
**Needs** column so coverage reports track them as skipped with a reason.

No scenario runs the cases of [section 10](#10-over-the-internet-w) yet; what the fleet runs of the server with
mailboxes is in section 5.5.

Product functions mapped to these cases live in [testbench-functions.md](testbench-functions.md).
`go run ./tools/bench coverage` parses both documents and reports how many functions have a case,
how many cases run automatically, and how many the harness currently executes, by area (section 17).

The rules that every case follows are numbered `R1` to `R7`: reset, group setup, teardown, copy and
paste, arrival checks, error verification, and packet capture. An ID in brackets at the end of a
description, such as `[C1]`, names the step-by-step case that the row covers.

## 0. How the cases run

### 0.1 Where

| Kind | What | Used for |
|---|---|---|
| **real** | Physical and virtual bench devices, which the inventory names (`inventory.example.toml`): Linux desktop, Windows PC/VM, Mac, small board, remote server, OpenWrt router, FreeBSD host, a server with mailboxes, phones, watches, and TV | End-to-end user behavior on real systems: live clipboards, desktop sessions, installers, sleep/wake, and apps |
| **fleet** | Containers on `controller`, each a member with its own network namespace and state volume (up to 32 members with `cbb-helper` and 8 without), and FreeBSD and OpenWrt VMs in QEMU | Multi-member topologies, disposable groups, destructive faults (`netem`, port blocks, full disk, killed processes), and side-by-side groups |
| **time** | Containers whose clock the bench sets, one by one, with [libfaketime](https://github.com/wolfcw/libfaketime): only the date and the time of day, not how long things last, as when a person sets a clock. The program is an ordinary build that links the system's C library | Clocks that are ahead, behind or changed under a running service |
| **feed** | Local release feed on `controller` signed with bench test keys in the production format ([protocol.md](../../docs/protocol.md), section 16) | Updates, rollbacks, refused downgrades, and tampered or expired manifests without touching production release keys |
| **ui** | UI Automator over `adb` (Android phone, Wear OS, Android TV), XCUITest (iPhone simulator, physical iPhone, Mac app), and headless browser tests for the tray app | App screens, controls, accessibility, localization, and notifications |
| **helper** | Small bench helpers installed by `tools/bench/setup-*` scripts: Windows clipboard scheduled tasks, clipboard-manager stand-ins, password-manager marks, and key-event readers | Actions that require running inside an interactive desktop session |
| **person** | Maintainer guided by the test procedure | Physical steps automation cannot perform: boot disk passwords, hardware prompts, physical power cycling, and moving devices |

### 0.2 How a case checks errors

Every case expecting a refusal or error checks both error modes (`R6`): the default message is
short and states what to do; with `CBB_DEBUG=0` (or **Show error details** off in apps) it
contains no internal error text or detail line; with `CBB_DEBUG=1` (details on) the underlying
cause appears underneath; service logs record the cause in both modes; and no error says only
"Something went wrong". `tools/bench/errshow.go` enforces this for CLI commands.

### 0.3 Combinations

Where a case specifies **every pair**, it runs from every sender type to every receiver type on
the bench (Linux Wayland, Linux X11, headless Linux, Windows, macOS, `cbb` without `cbb-helper`,
container, router, FreeBSD, Android app, iPhone app, Android TV) over every path (single LAN,
cross-subnet `-peer`, a server of the group's own, and the project's server).

Where a case specifies **every role**, it covers the main device (*root*, computer or phone), an
admin (computer with file keys, computer with TPM keys, phone, watch), an ordinary member, a
member without `cbb-helper`, an admin, and a removed device.

### 0.4 The columns

- **How** lists the execution kinds from section 0.1 that verify the case.
- **Needs** is empty when the bench and codebase have everything the case requires; otherwise it
  names the missing account (`Apple account`, `Google account`, `signing`), hardware (`iPhone`,
  `Android phone`, `iPad`, `Apple Watch`, `Wear OS watch`, `Aurora phone`, `TV`, `Apple TV`,
  `Nano`, `ZX Next`, `smart plug`), or `not built` for a feature that does not exist yet.

## 1. Installation, updates and the service's life (I)

| ID | Case | How | Needs |
|---|---|---|---|
| I1 | Fresh install with each installer: `install.sh` (Linux, macOS), `get.sh`, `get.sh --no-helper`, `install.ps1`, `get.ps1`, winget then `cbb install`, Homebrew then `install.sh --in-place`, Docker compose, the OpenWrt apk, FreeBSD's rc.d, the OPNsense plugin; `cbb version` names the build | real, fleet | |
| I2 | Installer options: `--express`, `--no-firewall`, `--port N` and back with `--port 8764`, `--console`, `--uinput`, `--home-cgnat on/off` and `-HomeCgnat`, `CBB_FIREWALL=express/no`, `$env:CBB_PORT`; the kept answers (`firewall.answer`, `cbb.env`, the registry) used by the next run; each firewall (ufw, firewalld, nftables, iptables, Windows Firewall, the macOS application firewall, fw4, pf, ipfw) gets exactly its rules [P6, S12] | real, fleet | |
| I3 | `get.sh` and `get.ps1` check the release: a good build installs; a tampered archive, a wrong signature, an expired manifest, an unknown key and a missing openssl are refused with a clear message; `CBB_VERSION` installs that release | feed | |
| I4 | Uninstall and purge on each system leave nothing: service, agent, units, firewall rules, users and groups, the Apps entry on Windows, the state with `--purge`/`-Purge` and the keys kept without it [L10] | real, fleet | |
| I5 | Install again over an install: the group, mode, settings, quick actions, remote paste switch and keys stay; also several times in a row | real, fleet | |
| I6 | Upgrade between compatible releases one device at a time in a mixed group (see [compatibility.md](../../docs/reference/compatibility.md)): the same group and devices stay intact, copying works between old and new after each step, state and keys survive, and the agent restarts in every running session [L9] | real, fleet | |
| I7 | Downgrade to a compatible previous release over newer state: starts in the same group or refuses with a clear message, and no key is lost [P14] | real, fleet | |
| I8 | `cbb update -check` and `cbb update` on Linux, macOS and Windows from the feed: renamed into place (the running exe moved aside on Windows), the health check passes, the new version runs | feed, real | |
| I9 | Updates refused: a tampered file, a bad signature, an expired manifest, an older version (the highest seen is kept), `min_from` not met, a wrong platform; each named in the message | feed | |
| I10 | A new build that never becomes healthy is rolled back and listed as failed; the next check skips it | feed | |
| I11 | Each install method: Homebrew and winget refresh the service's copy; Docker, apk, pkg and FreeBSD print their own command and change nothing | real, fleet | |
| I12 | Automatic updates: the installers' question, the timer, `cbb update -auto on/off`; in a group one member fetches the signed manifest and archives and the others take them from it | feed, time | |
| I13 | cbb without its helper updates itself on Linux; the Nano updates over the air from a member and rolls back after a bad image | feed, helper | Nano |
| I14 | Android updates its sideloaded APK: the signing certificate is checked first, the update needs no tap, a wrong certificate is refused | ui | Google account |
| I15 | The Mac app from the `.pkg` updates with `cbb update`, by its button and by the daily timer: the service is not restarted twice, the app opens anew and keeps its permissions, an app without the package's receipt stays; the tray app and `cbb status` show that an update is ready | ui | Apple account |
| I16 | The service manager restarts a killed service on each system and in the container [F1] | real, fleet | |
| I17 | Reboot each device: it rejoins with no action beyond booting; Windows syncs before anyone signs in [F2] | real, person | smart plug |
| I18 | Sleep and wake (macOS, the Windows VM, the Linux desktop through `rtcwake`): in sync within 30 s, the clock column right [F3] | real, helper | |
| I19 | The service starts with no network and finds the group when it comes; a device without a real-time clock (the small board, the router) waits for NTP before it checks certificates | fleet, real | |
| I20 | The systemd units' hardening holds (`systemd-analyze security` at or below the recorded score); the TPM reached through `/dev/tpmrm0` only | real, fleet | |
| I21 | Logs: rotated at 1 MiB on Windows and macOS, journald on Linux, syslog on the router; the agent's own log | real | |
| I22 | The release: every archive's `SHA256SUMS`, attestation and signed manifest agree; the Docker image's digest matches the manifest | feed | |
| I23 | Our signed apk feed on OpenWrt: `apk add` from it, its key checked; the mips and mipsle builds boot and sync under QEMU (big-endian) | fleet | |
| I24 | Windows binaries carry a valid Authenticode signature; `cbb update` checks it; SmartScreen lets the installer run | real | signing |
| I25 | The installers' errors: a failed step names its exit status; `CBB_ERROR_DETAILS=1` shows every command and the full Windows error record | real | |
| I26 | A computer that was in a group of 0.6 starts in none: that group's records and keys are erased unread, the settings of its own stay, and `cbb status` says so once | real, fleet | |

## 2. Groups, pairing and roles (G)

### 2.1 Making a group and joining

| ID | Case | How | Needs |
|---|---|---|---|
| G1 | `cbb new` on Linux, Windows, macOS, the router, FreeBSD: the recovery key is shown and asked about; a no to both questions, nobody to answer, the command or the service ended at the question make no group, and the next `cbb new` makes one; a yes to either makes it, and it outlives a kill; a device in a group is refused; a container refuses it, and a container with `CBB_KEYS_IN_FILE=yes` may; cbb without its helper makes one with its keys in files [P35] | real, fleet | |
| G2 | A phone app makes the group: the root key in the Secure Enclave or the Keystore, made with an attestation challenge; the first-launch card | ui | iPhone, Android phone |
| G3 | Each kind of device joins each kind of main device (computer, phone) each of three ways: the eight digits that the new one shows, typed on the main one; the new one's QR code or its line, on the main one; the main one's QR code or its line, on the new one. The main device asks by the new one's name, with what it says of itself (what it is, where its key is), and it is in no group before the yes; then both say that it is in, and it syncs both ways [L1] | real, fleet, ui | |
| G4 | Where joining works: with mDNS blocked by the two lines, which carry addresses; across subnets; through the user's own VPN with private addresses; IPv6 alone; on a public network or in 100.64/10 no code is shown and the reason said, the second unless `CBB_HOME_CGNAT=1`; on a network that is not one of the group's `cbb pair` says so and names `cbb network`, which it does not do itself | fleet, real | |
| G5 | What lets no device in: digits of no device (`cbb pair` asks again), digits that another device shows no more, the right ones after one wrong try until the person asks for new ones, a code 5 min old, one used already, a no; both devices say so, and the next joining works; a new device with an old or used code of the main device stops looking once no code can work any more, says that the main device did not answer, and is in no group; the time of a code counts what the machine slept [L2] | real, fleet, time | |
| G6 | One device at a time: another `cbb pair` on the main device ends the joining before it, which says so and lets nobody in | fleet | |
| G7 | Two devices join by digits at the same moment on one network. With two main devices: at least one joins at the first try; the digits of the other may be used up by it, then both its devices say so and new digits, shown when its person asks, work; none ever lands in the other group. With one main device: the device whose digits were typed joins at the first try, and one whose digits it used up says so at once and joins by new ones | fleet | |
| G8 | Strangers at the open door: the digits are over after 20 wrong tries of one window, one for each digits; a guest that joins nothing has 10 s, 16 messages and 32 KiB each, 16 guests at once, 4 of one address; the door is shut while no code is shown; the core's tests check it (`core/src/bus`), no suite does | fleet, helper | |
| G9 | `cbb pair` and `cbb pair -code` on a member that is neither the main device nor an admin are refused and name both; the member keeps its group | real, fleet | |
| G10 | A computer joins a phone's group by QR code (the phone dials it; fingerprint and code checked); cbb without its helper and the Nano the same; a QR code of another session is refused | ui, fleet | |
| G11 | A second phone joins from its Start screen and becomes an admin; an iPad joins as a phone | ui | iPhone, iPad |
| G16 | A joining broken off: the service of the new or of the main device killed at the question and through the joining, the network cut after the question and back; the new device is whole in the group or keeps nothing of it, the main device lists every device that is in, and after a removal of what it lists the same device joins again | fleet | |
| G47 | An admin takes the code of a new device to the main device with `cbb pair`: the digits, or the line of its QR code; `cbb pair` there names the admin and what the new device says of itself, and asks; nothing happens without a yes. The admin says how it ends: a no, wrong digits, a main device that adds another one, is away (the code waits for it) or started again; when the main device does not reach the new one, that the time is over, no reason and not earlier; the command may end on the admin once the code is there, the next one goes on with it, and another code is refused until then; one whose rights were taken back is refused; no log has a code | fleet | |
| G48 | A device that slept through a removal and then through a move of the group comes back by itself. One that slept through moves to two main devices does not follow on the local network; after 3 days `cbb status` says since when it has not met the main device, and to leave and be added again, which brings it back | time | |
| G49 | `cbb invite` and `cbb pair -invite` over a server of one's own, each new device on a network from which it reaches the server alone: both show one fingerprint, and it syncs both ways after the yes; an invitation used already, past its time or cancelled lets nobody in, and the new device says which of it; when somebody else comes first, the device that comes second says so, and after the no the invitation is over; a main device that sleeps asks once it is awake; two devices that never met sync while the main device is off; the file goes with the invitation, and no log has one, nor a text of the run | fleet | |

### 2.2 Admins, the root and removal

| ID | Case | How | Needs |
|---|---|---|---|
| G20 | `cbb admin NAME` on the main device (*root*), also for a device with its keys in a file: every list shows the mark, also after a restart; `-revoke` takes it back and the device stays; the main device itself, a device that is no admin and an unknown name are refused; a group has 16 admins at most [L5] | real, fleet | |
| G21 | The main device alone changes the group: an admin and any other device are refused, each with the reason, when they make or unmake an admin, remove a device or the main one, set the lifetimes, rename, require proven keys or close the group; nothing changes [L5] | real, fleet | |
| G23 | Remove by name and by the start of a device ID: a member, an admin, a phone, a watch; the removed device erases the group, `cbb status` there says why, its connections close and every member, with and without its helper, refuse it; one that cannot hear of it goes on by itself, and nobody who knows takes a copy or a command from it, until it meets the main device [L3, L7] | real, fleet | |
| G25 | Only the main device tells of a removal: a removed device that was off reaches nobody without it, neither one that knows nor one that was off as well, and erases the group once it meets the main device | fleet | |
| G26 | Move the group with `cbb recovery` when the main device (*root*) is lost, on a member and on a device in no group: it asks about keys in a file, reads the recovery key, shows from when its copy of the group is, who stays and who leaves, and a new recovery key; until the person kept that, a no, a closed command or a killed service changes nothing. A mistyped key, one of another group and a used one open nothing, and the main device refuses. Then every device follows, also one that was off, and one that slept through a removal after the move as well; admins stay admins; the old main device is a member when it stayed in the list, else it hears that it was removed; the group moves back with the new key; when the new main device is lost too before the taker heard of it, the recovery keys of both moves (`-again`) keep one group, and the lost main devices follow once they are found; `cbb status` asks to destroy the used key until `cbb recovery -destroy`; a change that no other device had when the main device was lost is undone, and `cbb` shows the devices and asks to check them [L6] | real, fleet | |
| G28 | Another phone moves the group to itself with the recovery key; no device joins anew, and those that were off follow when they connect | ui, fleet | |
| G30 | `cbb rename` on the main device for any device and itself; every device and app shows the new name; 1 and 64 characters taken, 0 and 65 refused, Unicode names. Until the bus has names, `cbb rename` says that CBB cannot do this yet, and the fleet checks that | real, fleet | |
| G33 | Two at once: two devices tell a third one the opposite (`cbb mute` and `cbb unmute`), and every list shows what that one did last; two changes on the main device both happen; a device joins while another one is removed; every member ends with the same list | fleet | |
| G34 | The key store and admins: a computer whose key is in a file may be an admin; with attestation required (`cbb keys proven`, not written yet), only proven keys | fleet | |
| G36 | A computer of a phone's group becomes an admin with **Make it an admin** and is none after **Remove admin rights**; every device shows it | ui, fleet | |
| G45 | `cbb leave` asks first, a no changes nothing; a yes erases the group, remote paste and the quick actions, and keeps the device's other settings; the devices that are on no longer list it, the main device lists it until it removes it, and one that was off until then; the device joins again; the main device of a group with others is refused, also with `-without-closing` while it can close the group; alone in its group it leaves | real, fleet | |
| G46 | The main device closes the group (`cbb leave` after a question that names the others, `-close`): those that are on erase it, one that was off once it meets the main device; `cbb status` says why; the main device stays in the closed group, also after a kill, changes nothing more and lets nobody in, and leaves after a second question; a device that comes later keeps the group until it leaves | real, fleet | |

There is no G22, G27, G29, G31, G32 or G35: the main device alone signs the state of a group on the bus, so no
admin is frozen, no two histories meet, and no records of several signers converge or run into a limit.

### 2.3 Watches

| ID | Case | How | Needs |
|---|---|---|---|
| G37 | A watch joins through its phone and gets the `watch` role and key (Secure Enclave on the Apple Watch, a TEE key on Wear OS); a watch without a passcode, or with wrist detection off, is not certified | ui | Apple Watch, Wear OS watch |
| G38 | A watch's limits: it turns sync, remote paste, the quick actions and sync over the internet of the others off, as any device may, and changes nothing in the group | fleet, ui | |
| G39 | Delivery from the watch: a reply through the phone, the fallback when the phone sleeps, the Android foreground service; a record sent twice counts once; the phone out of reach | ui | Apple Watch, Wear OS watch |

### 2.4 Every combination of joining and leaving

| ID | Case | How | Needs |
|---|---|---|---|
| G40 | Random walk: 200 steps chosen at random among join, leave, remove, make admin, take the rights back, restart, sleep, network cut, and copy; after each step every member agrees on the device list, is connected to the others and holds the latest text | fleet | |
| G41 | Every pair of new device and main device and every way of G3 joins, syncs both ways, is removed, is then in no group and gets no copy | fleet, real | |
| G42 | Come back: a device removed joins again under the same name, as it is and with its state deleted, each time with a new device ID; the old ones stay out | real, fleet | |
| G43 | Groups side by side: two and ten groups on one network; no text, record or device crosses; neither pairs into the other without a code [S13] | fleet | |

## 3. Clocks and keys (K)

There is no K1, K3, K4, K5, K7 or K14: a device of a group on the bus has no certificate that runs out, so
there is nothing to renew, and the main device alone signs who is in the group.

| ID | Case | How | Needs |
|---|---|---|---|
| K6 | Clocks: devices up to 10 min apart find each other and sync; more than that apart, or in 1970, they do not, and both say that the date or time is wrong on one of them; a device named with `-peer` is reached whatever the clocks say; a clock that is set right under the running service brings the two together [F8] | time | |
| K8 | Keys at rest: TPM keys on Linux (member, admin) and Windows; the Mac's signing key through the agent; phones' keys in hardware; the identity file readable only by the service [S16] | real, helper | |
| K9 | `cbb status` and the devices lists show `in a file`, `hardware` or `proven hardware`, as each device said at the door; who may be the main device and an admin with and without attestation required | fleet, real | |
| K10 | Evidence: a phone's attestation (Android TEE and StrongBox, App Attest), TPM EK chains checked offline, the Intel and AMD fetch only at level 1; a bad chain refused; the revocation list marks a revoked chain `hardware` with the reason | fleet, ui | |
| K11 | Keys in files: `cbb new` where a computer has no hardware for them asks whether they may lie in a file; a no makes no group; with `-yes` nobody is asked, and it ends with exit code `79` and says how to agree; with `-keys-in-file` it makes the group and warns; every list marks such keys, and such a device may be an admin | fleet | |
| K13 | The TPM evidence flow: AK made under the EK, credential activation, the result shown by `cbb status`; Windows through the platform crypto provider | real, helper | |

## 4. Discovery and connections (D)

| ID | Case | How | Needs |
|---|---|---|---|
| D1 | mDNS: every member, with and without its helper, publishes and browses; avahi, systemd-resolved, mDNSResponder and the Windows DNS client keep working beside it | real, fleet | |
| D2 | Two computers that connect to each other keep one connection: the other one does not stay, and goes after 2 s; each connects by itself when the other cannot [P4] | fleet, real | |
| D3 | Whom a member connects to: a place whose marks are of its group, for the port and the time they were made for; not one with copied, old or no marks or those of another group; one that joins (`j=1`) only from the main device while digits are typed there; a phone connects to all and is found only while its app is open | fleet, ui | |
| D6 | Known networks: on one that is not among the group's networks a member opens no port and announces nothing, and `cbb status` says so with what to do; `cbb network` adds the network, and the devices meet | fleet | |
| D7 | Only private, unique-local and link-local addresses are published and accepted; a public source address on the member port is refused by the program and by the unit's limits | fleet | |
| D8 | Only IPv6 between two members; link-local addresses tried last [P19] | fleet, real | |
| D9 | Across subnets: `-peer`; the router's mDNS reflector on and off [P18] | real | |
| D10 | The router's member port refuses its WAN side even with the firewall open by mistake | fleet, real | |
| D11 | A member whose firewall drops the member port still syncs: it connects to the others itself | real, fleet | |
| D12 | A sign of life after 5 s of silence; a connection that is silent for 15 s ends, and the device shows as offline; a network that comes back sooner breaks nothing, right after a joining too; a large message over a slow network does not end the connection | fleet | |
| D13 | Strangers at the port: 4 connections from one address and 16 in all, the next is closed, and the group's devices connect again once they are gone; with no file descriptors left the service says so in its log and recovers | fleet | |
| D14 | Each of 1000 copies reaches a member that reads, also when its computer holds it up for seconds. A member that reads nothing: the others' memory stays bounded, `cbb copy` does not wait for it, the log says that no device said it has the copy, and the group goes on; it shows as offline and gets the next copy when it is back | fleet | |
| D15 | Junk on the member port: random bytes, plain HTTP, a broken TLS hello, a length far beyond any message: each closed or dropped, the service unharmed [S14] | fleet | |
| D16 | Address change: a member's DHCP address changes; a device over the internet moves between networks and stays in the group [F11] | fleet, real | |
| D17 | mDNS records: a random name that changes at each start, `v=3` and the marks (`m=`), new marks every 10 min under the same name; no device ID, name or group in them; an announcement at the start, a goodbye at the stop; queries answered and announcements of others found | fleet | |

## 5. Sync of text (Y)

### 5.1 Content

| ID | Case | How | Needs |
|---|---|---|---|
| Y1 | Short ASCII, every pair [C1] | real, fleet | |
| Y2 | Unicode: Cyrillic, emoji with skin tones, combining marks, right-to-left, CJK, astral planes, a NUL inside (Windows ends at it); invalid UTF-8 refused [C2] | real, fleet | |
| Y3 | Line endings: CR LF, LF, a lone CR, tabs, trailing spaces, no final newline; Windows converts as designed [C3] | real | |
| Y4 | Whitespace only arrives; empty is refused [C4] | real | |
| Y5 | Size: 1 MiB arrives, one byte more is refused with the limit named; 1 MiB through the group's own server [C5] | real | |
| Y6 | Every pair over every path: one LAN, subnets, the group's own server, the project's server | real, fleet | |

### 5.2 Order and convergence

| ID | Case | How | Needs |
|---|---|---|---|
| Y10 | A burst of 10 in a second, then 100 in 10 s: the last wins everywhere [C7] | real, fleet | |
| Y11 | Two, then all members copy at the same moment: every member ends on the same text [C8] | real, fleet | |
| Y12 | A partition: the group split in two halves that each copy. With no server each half keeps its text when they are together again, for a copy goes out once, and the next one is everywhere; with a server that both reach, the later text wins everywhere while the split lasts | fleet | |
| Y13 | A copy made on a device whose clock is up to 10 min ahead or behind takes the clipboard as any other, and the next copy elsewhere follows it; no copy is lost or comes back | time | |
| Y14 | A member killed right after a copy and started with its clock set back: its next copy still takes the clipboard everywhere | time | |
| Y15 | Duplicates: a copy that comes both straight and out of the mailbox is written once; two Macs report one Universal Clipboard item once | fleet, real | |
| Y16 | No passing on: in a line of five members where each sees only its neighbours, with no server, a copy reaches the neighbours alone; once all see each other, the next one reaches everyone | fleet | |

### 5.3 What reaches a member's own clipboard

| ID | Case | How | Needs |
|---|---|---|---|
| Y20 | A live event (under 60 s old) is written; an older one is not | real, fleet | |
| Y21 | A member whose service was away gets none of the copies made meanwhile, hidden or not, and the next one | real, fleet | |
| Y22 | A network drop with no server: the copy made meanwhile does not come later, the next one does | fleet | |
| Y23 | A member that only lost its peers keeps its clipboard | fleet | |
| Y24 | No echo: a written text is not sent back, even 10 s late; Windows clipboard history, a GNOME clipboard manager and KDE's Klipper offering it again make no event [P3] | real, helper | |
| Y25 | A clipboard manager putting back an old text makes no event; a deliberate `cbb copy` of the same text does | real | |
| Y26 | Linux's primary selection gets the text; a mouse selection is not sent | real, helper | |
| Y27 | Auto-paste after a phone's event (Shift+Insert through uinput): only for `phone` events, never for Universal Clipboard, never on the lock screen | real, helper | not built |

### 5.4 Hidden texts

| ID | Case | How | Needs |
|---|---|---|---|
| Y30 | `cbb copy -hidden` arrives and is gone everywhere 60 s after the copy; never on disk or in swap [C6, S10] | real | |
| Y31 | Password managers' marks are not synced automatically: macOS ConcealedType, TransientType and AutoGeneratedType; Windows ExcludeClipboardContentFromMonitorProcessing and CanIncludeInClipboardHistory=0; Linux x-kde-passwordManagerHint [P1] | helper | |
| Y32 | A received hidden text carries the marks on each system, stays out of histories and cloud clipboards, and is given up at its expiry | helper, real | |
| Y34 | The memory of hidden texts: one that a program or a person sends again without the mark stays hidden, on the sender and the receiver; it holds the last 64 | fleet, helper | |
| Y35 | Hidden texts from the phones; `cbb paste -terminal` refuses one without `-hidden` | ui, real | |
| Y36 | A device that joins reads copies from the next one on: the copy made before it joined never reaches it in the clear | fleet | |

### 5.5 The mailbox

A group with a server of its own. The server only helps: it passes on what finds no way between two devices, and keeps
what a device that is not there would miss.

| ID | Case | How | Needs |
|---|---|---|---|
| Y37 | A device that sleeps with its program in memory gets the last copy when it wakes up; on the disk of the server it is not readable; a cut of three seconds loses no copy | fleet | |
| Y38 | Two devices that see only the server are online for each other, sync both ways and send a file | fleet | |
| Y39 | A device whose service started anew does not get the copies of before, and the next one | fleet | |
| Y40 | The lifetimes of `cbb ttl` count while a device sleeps: a hidden text of 5 s and a copy of 1 min do not come after it, a hidden text of 1 min comes after 10 s | fleet | |
| Y41 | The server off: the devices say that they are not connected to it, and those that see each other sync as before; once it is back, the mailboxes work again | fleet | |
| Y42 | The group goes to another server while a device sleeps and the server before still answers: the device hears of it when it wakes up, all are connected to the new one, and with the one before gone two devices that do not see each other sync over the new one | fleet | |

## 6. Sync on and off (M)

| ID | Case | How | Needs |
|---|---|---|---|
| M1 | Sync on and off on every kind of member (Linux with and without a desktop, Windows, macOS, without cbb-helper, container, router, phones, TV): with sync on both directions cross, with sync off neither [P34] | real, fleet, ui | |
| M2 | Deliberate actions with sync off: `cbb copy` keeps the copy on the device and says so; with sync on it goes to the group; a phone's button and remote paste | real, ui | |
| M3 | `cbb paste` with sync off prints the last copy that the device has, its own or one that came before | real | |
| M4 | Sync off survives a restart, reboot and update; every devices list shows it | real, fleet | |
| M5 | `cbb sync -on DEVICE` from any device of the group, with the result there and in every list; to a stopped target an error that says that it is not connected, or within 30 s that no answer came, and nothing changes; `-on` with the device's own name is refused with the command for itself [P34] | real, fleet | |
| M6 | A new device starts with sync on; a device without `sync.json` syncs | fleet | |
| M7 | The phones' automatic paths follow sync: Android's service writes and its accessibility service sends only while sync is on; the iPhone writes a live copy only while sync is on | ui | |
| M8 | `cbb sync off` on a device: `cbb status` says so; it lasts across a restart; `cbb copy` there says that the copy stays on the device, and it does; `cbb sync on` ends it; `-for` ends it by itself | fleet | |
| M9 | `cbb mute -on DEVICE` from any device, the main device muted too: the device's copies reach no one, every devices list says it is muted; any device ends it with `cbb unmute -on DEVICE`, its own user too, and the last command counts, even a shorter mute after a longer one; `-for` ends it by itself; a mute of a device that is not connected is refused with why | fleet | |
| M10 | `cbb ttl`: the main device sets how long a copy and a hidden text live in the group, every member shows it; a copy out of 1m to 1h, a hidden text out of 5s to 2m, or a setting from another device, refused (what the times do: Y40) | fleet | |

## 7. Images, files and formatted text (O)

| ID | Case | How | Needs |
|---|---|---|---|
| O1 | Images: one that is copied stays on its device, and the group keeps its text; `cbb send` and the apps bring a PNG, a 5 MB JPEG, a TIFF on a Mac and a HEIC from an iPhone (sent as JPEG or PNG) to one device, between every pair of desktops and phones [P2] | real, ui | |
| O2 | Files and folders to one device (`cbb send -on DEVICE`), delivered only when they are there whole: a folder of 100 files with subfolders and an empty file; 10 000 entries; 10 001 refused; links and special files left out; names made safe (`..`, `/`, control characters, `CON`, `notes.`, 255 bytes); nothing executable; quarantine on macOS, Mark of the Web on Windows [P2] | real | |
| O3 | `cbb send -on DEVICE FILE...`: the other devices get nothing and the group keeps its text; what was delivered outlives a restart; refused with why by a device with sync off or not connected, and nothing comes later; `cbb copy` takes no files and names `cbb send`; `cbb paste -o DIR` saves what was sent here and never overwrites a file | real, fleet | |
| O4 | Formatted text: HTML from a browser and an office program arrives as HTML where a desktop takes it, as text on phones, cbb without its helper and older connectors; where the two do not fit together, the text goes alone | real, helper | |
| O5 | Limits: `max-copy` from 1 MiB to 1 GiB, `max-copy-away` up to `max-copy`, others refused; a file over the limit of either device is refused, and the sender hears why [P2] | real | |
| O6 | Text-only devices (a small device's `cbb watch` and `cbb paste`, the Nano, the ZX Next) keep their last text when a file is sent to them; on a small device it waits in the service's folder for `cbb paste -o`, never elsewhere | real, fleet | |
| O7 | Transfer faults: a transfer goes on after a cut that ended the connection; the sender or the receiver restarts meanwhile: either it is delivered whole or the sender hears that it is not, and no part of a file is saved as the file; a corrupted chunk (hash mismatch) is refused and fetched again | fleet | |
| O8 | Priority: texts keep flowing during a 500 MB transfer | fleet, real | |
| O9 | A file on its way is on no disk readable, and what is kept of it only for the service; the sender keeps nothing of it a minute after it was delivered nor after a restart; the agent's received folder emptied at start | fleet, real | |
| O10 | A file through a server: through the group's own server it arrives whole; the project's free server takes text alone, and the sender hears why the file does not go | real, fleet | |
| O11 | Phones: the share sheet up to 50 MB on the iPhone and 100 MiB on Android; the button saves files in Files or Downloads; an image already received is nothing new; phones serve their own copies | ui | |
| O12 | Flatpak apps: a file pasted from afar is offered through FileTransfer | helper | |
| O13 | Progress in `cbb status` and the apps' notification | real, ui | |
| O14 | A member with a router's memory (64 MiB) takes a file of 90 MiB and sends it on to another device without running out of memory | fleet, real | |
| O15 | Fetch limits: gets of at most 1 MiB, 4 MiB ahead, 64 gets per connection; chunks padded to 16 KiB; a peer that asks for more is refused | fleet | |
| O16 | GIF images, animated ones too, as `image/gif` on every clipboard (Linux, Windows' `GIF` format, the Mac's `com.compuserve.gif`, the phones), written as they came; a receiver offers the first frame as PNG beside it | real, ui | |
| O17 | Received images and videos in the gallery: the Android album CBB (Pictures/CBB, Movies/CBB), Photos on the iPhone with permission only to add, Pictures/CBB and Videos/CBB on Aurora, an image the button fetches too; other files in Downloads/CBB and Files | ui, person | |

## 8. Remote paste (T)

| ID | Case | How | Needs |
|---|---|---|---|
| T1 | Off by default on every target; `paste-receive on`, `on -enter`, `on -console`, `off`; only the device's own user turns it on | real, fleet | |
| T2 | Linux targets paste and type: X11 (XTEST), wlroots' virtual keyboard, GNOME and KDE through the RemoteDesktop portal (the first paste opens the dialog and is refused, after consent it works, the restore token survives a sign-out), the uinput helper, tmux (the user's and root's), the text console helper | real, helper | |
| T3 | Windows (Ctrl+V and SendInput's Unicode keys, an RDP session) and the Mac app (Cmd+V and Unicode key events) paste and type | real, helper | |
| T4 | The Android accessibility target, cbb without its helper (tmux, console) and the Nano's USB keyboard paste and type | ui, helper | Nano |
| T5 | The text arrives exactly: Unicode, another keyboard layout active, 1 MiB pasted and 4 KiB typed, tabs and newlines; the clipboard's old text is put back after 500 ms unless the user copied meanwhile | real, helper | |
| T6 | Refusals with the reason sent back: a locked session (logind, a screensaver, swaylock, macOS, Windows and its secure desktop), an elevated window on Windows, Secure Input on the Mac, no Accessibility permission, a Mac without the app, no tmux client attached, a login prompt on the console, Enter without `-enter`, root's console without `-console`, a newline to tmux or the console without `-enter` | real, helper | |
| T7 | Who may send: any device of the group, to a device that turned remote paste on; a device that left the group may not | fleet | |
| T8 | Remote paste and quick actions between devices whose clocks are up to 10 min apart work: no two clocks are compared | time | |
| T9 | Rate limits: one a second and 30 a minute per sender; the 31st is refused | fleet, real | |
| T10 | Control characters and escape sequences are removed before the keys go in (`ESC[201~` cannot end bracketed paste) | real, fleet | |
| T11 | A hidden paste: never logged, the clipboard cleared after | real | |
| T12 | The target's notification and log of the last 100 pastes (sender, time, length, result, never the text) | real, ui | |
| T13 | A target not connected to the sender: the sender says so, with the cause when details are on, and the target types nothing, though a third device sees both | fleet, real | |
| T14 | `paste-receive off` from afar (one device, every device) takes effect at once; only the device's user turns it on again | fleet | |
| T15 | The uinput helper serves only the active seat0 session's user, never a login screen, and presses only Shift, Insert and Enter | helper | |
| T16 | "Paste on it…" in the phone apps: typed or from the clipboard, with Enter, as a hidden text, after Face ID or the fingerprint; through a member when the phone is not connected | ui | |
| T17 | Android TV as a target: the TV variant's accessibility target; `cbb remote add` and Android TV Remote v2 (pairing code on the TV, the IME's text) | ui, person | TV |
| T18 | Bluetooth keyboards: the Android phone's HID device, the Nano's BLE keyboard (bonds in flash, erased by a reset), Linux over BlueZ; a phone whose maker left HID out is named | helper, ui | Nano |
| T19 | Other TVs: Apple TV (Companion, or a Bluetooth keyboard), Samsung and LG remotes, Roku (off by default, plain HTTP) | person | TV, Apple TV |
| T20 | The Nano's keyboard layouts, one per target, and its USB console's "reboot to flash" | helper | Nano |
| T21 | Remote paste of images and files: `cbb paste -on DEVICE FILE...`, `-image` for one PNG, JPEG or GIF, `-copy` for the group's copy; the target fetches it, writes an image or files into its clipboard and presses the paste keys on X11, Wayland, GNOME and KDE (the portal, the uinput helper), Windows and the Mac app, so a chat gets the picture; tmux and the console refuse it with the reason; only a copy sealed to the sender too is taken; the phones' "Paste on…" send a picture or files, and the Android app takes an image through its accessibility service | real, fleet, ui | |
| T22 | A command that lies in the mailbox of a sleeping device for more than 10 s is not carried out when it wakes up, and the sender hears that no answer came | fleet | |

## 9. Quick actions (Q)

| ID | Case | How | Needs |
|---|---|---|---|
| Q1 | A device that joins has all presets on, with the polkit rule, and remote paste with Enter and consoles; the group runs them; what its user turns off there is refused and stays off over a restart; leaving turns all of it off | real, fleet | |
| Q2 | `enable` and `disable` with the explanation and `yes`; the polkit rule written and removed on Linux | real, helper | |
| Q3 | Each preset on each system: lock, sleep, reboot (after a minute), shutdown, cancel-shutdown, restart the service; macOS and Windows through the agent, which needs someone signed in; the reboot and restart of cbb without its helper | real, helper | |
| Q4 | Reboot and shutdown run for the main device and for a plain member, also with their keys in files | fleet | |
| Q5 | Own actions: `add NAME -- /full/path args` runs exactly that as the signed-in user, its exit status comes back, it is killed after 15 s; a relative path is refused; `remove` | real | |
| Q6 | `-on DEVICE NAME` from any device of the group, with the result back; a target where it is off says how to turn it on; one that is stopped is not connected; a removed device is refused, also one that does not know it | real, fleet | |
| Q7 | `off -on DEVICE` and `off -all` from any device; only the device's user turns them on again | fleet | |
| Q8 | The phones', watches' and desktop apps' buttons run the same actions; phones ask again before reboot and shutdown; "Turn all off" | ui | |

## 10. Over the internet (W)

A device goes to a server over TCP under TLS 1.3. The server passes on and keeps the packets of the bus as they are;
it is a server of the group's own or the project's.

### 10.1 Turning it on and off

| ID | Case | How | Needs |
|---|---|---|---|
| W1 | `cbb global on` with its warnings and `-yes`; `off` goes to no server any more, and the devices of the local network sync as before [P11, P22] | real, fleet | |
| W2 | The system's limit: the systemd drop-in and the Windows rule `cbb-home-only`; `cbb global allow` after the group went to another server or its address changed; `cbb global` and `cbb status` say when the limit lags | real | |
| W3 | Fail closed: the service reaches only the local network and the group's servers; with the server gone nothing goes elsewhere [S9] | real, fleet | |
| W4 | `cbb global server` with a link, with `-` and the link on standard input, and with `default`; only the main device names one; a link that does not read is refused; the path of the link is in no log, list of programs or report | real, fleet | |
| W5 | `cbb global` and the apps say where it stands: off, on the local network, connecting, connected to which server, and what went wrong | real, ui | |

### 10.2 A server of the group's own

| ID | Case | How | Needs |
|---|---|---|---|
| W10 | A server on Linux, macOS, FreeBSD and the router, installed with `get.sh --server`; the devices reach it by IPv6, by a name and by a forwarded IPv4 port [P11, P20] | real, fleet | |
| W11 | The server is at another address: the person gives the group its new link; the devices take it from the group's settings, one that was away once it meets the main device | fleet | |
| W13 | The server down [F6], hung, rebooting: a device says that it is not connected and sends nothing elsewhere; back, the mailboxes work without anybody's help | real, fleet | |
| W21 | A removed device over the internet: it still knows the server's link, and nothing of the group comes into its mailbox; no sync [S6] | real, fleet | |

### 10.3 The project's server

| ID | Case | How | Needs |
|---|---|---|---|
| W30 | A server with another key or certificate than the group knows: the device sends nothing, says so, and offers no way to go on | fleet | |
| W31 | The free limit: a text of 64 packets (65,465 bytes) goes, a longer one does not, and the sender hears its size and the limit; what was sent before arrives all the same | fleet | |
| W32 | The server's numbers are in its settings file: another free limit holds after a restart of the server, with the same build of the devices | fleet | |
| W33 | Two groups at one server: neither gets anything of the other [S8] | fleet | |
| W40 | The server's log has no address, name of a mailbox, token or anything of a body, in debug mode either; the units' exposure score [S18] | real, fleet | |
| W41 | The push sender: an encrypted push reaches the iPhone and wakes it; cbb.tools stores nothing | ui, real | Apple account |
| W42 | Phones over the internet: the mailbox first when the app wakes; Android in the background; the iPhone while the app runs | ui | |

## 11. The command line, the control socket and errors (U)

| ID | Case | How | Needs |
|---|---|---|---|
| U1 | `cbb status` matches actual state on every system: devices, OS, roles, main device (*root*) and admin marks, key storage, last seen, clock skew, sync state, the internet and its servers, and transfers [P13] | real, fleet | |
| U2 | `cbb version`, `help`, each command's `-h`; unknown flags and commands print the usage; `cbb version` reads the same with and without the helper, and a command that needs the helper says so where it is missing | real | |
| U3 | Local access: a user outside the `cbb` group is refused with the group named; a member of it cannot use the admin socket; the Windows socket's access list [S11] | real | |
| U4 | Errors as 0.2 says for every refusal of this catalogue, in both modes; a development build shows details by default | real, fleet | |
| U5 | The service stopped: every command says it is not running and how to start it, the cause only with details on [F14] | real | |
| U6 | The service hung: commands give up within seconds with a clear message [F13] | real | |
| U7 | Damaged records: the key of the records, their index or a record cut short: every command says that the saved group is damaged, with the file under the details, the service writes nothing over it, and works once it is restored [F10] | real, fleet | |
| U8 | The state directory's disk full: a clear error, and no damaged state once there is room again [F9] | fleet | |
| U9 | `cbb watch` and `watch -0`; `cbb next` frames for the ZX Next | real, fleet | |
| U10 | Logs carry no texts, codes or keys, in either mode [S15] | real | |
| U11 | The control socket's protocol: framing errors, each operation, the watcher protocol (a paste-only watch as the Mac app's), a second agent in one session exits | fleet | |
| U12 | Error details in the apps: off in release builds, on in debug builds; seven taps on the version, the launch argument `ShowErrorDetails` and the tray and Mac apps' switch show the cause under each message | ui | |
| U13 | cbb's `-state`, `-socket`, `-debug`, `CBB_STATE`, `CBB_SOCKET`; `CBB_SOCKET` for a second instance | real, fleet | |
| U14 | Every control of the apps has a name a screen reader reads (VoiceOver, TalkBack, Narrator, Orca), in each of the eight languages, and is at least 48 dp to touch on Android | ui | |
| U15 | Text keeps WCAG AA contrast: every palette of the design tokens, the tray window's every view in each color and appearance, Xcode's audit on the iPhone and the Mac, the Android app's text color in every palette | ui | |
| U16 | Large text: the tray window at twice the size, Android at font scale 2, the iPhone at the largest accessibility size; nothing cut off | ui | |
| U17 | The keyboard reaches every control of the tray window, and the focus shows | ui | |
| U18 | Screenshot regressions: the tray window and the Android screens in English (dark, light), Arabic and Chinese against the pictures in the repository; the iPhone's and the Mac's pictures in every language kept with the test results | ui | |

## 12. Platforms and their desktops (H)

| ID | Case | How | Needs |
|---|---|---|---|
| H1 | Linux desktops: GNOME (XWayland, native Wayland apps, before XWayland started), KDE (data-control, Klipper), sway, Hyprland, XFCE on X11 [P24] | real, fleet, person | |
| H2 | The Linux agent: one per session, started again after an update in every session, reconnects when the display goes, ends with the session | real | |
| H3 | tmux: copy mode goes to the group; the paste key pastes `-terminal` text [P8] | real | |
| H4 | The text console: the login snippet starts tmux; the console helper [P8] | real | |
| H5 | The service's options on a small device: `-peer`, `-no-mdns` (it joins by the line of its QR code then), `-no-listen`, `-addr`, `-name` (the main device asks by it), `-port` [P5] | real | |
| H6 | A container: locked down, restarted, recreated, an admin only by choice [P35] | real, fleet | |
| H7 | Windows: before sign-in, fast user switching, lock, sign-out, RDP, ARM and x64, another port [P9, P16] | real, helper | |
| H8 | macOS: Local Network refused and granted, the application firewall on and "block all", Universal Clipboard, the pasteboard privacy alert, Homebrew [P4, P7, P15, P23, P26] | real, helper, person | |
| H9 | OpenWrt: procd, UCI, the NTP wait, `keep.d` across a sysupgrade, fw4 rules that live and die with the service, `GOMEMLIMIT` | fleet, real | |
| H10 | FreeBSD and OPNsense: rc.d, the pf anchor and ipfw, the desktop connector under Xvfb, the mdns-repeater conflict; pfSense's printed rules | fleet | |
| H11 | cbb on the Nano ESP32: joins by the phone, syncs on the local network, settings in flash, reset; the QEMU self-test | helper, fleet | Nano |
| H12 | The ZX Spectrum Next's dot command over the UART | person | ZX Next |
| H13 | Android TV: the leanback launcher, the D-pad, joining by the QR code on the TV | ui | TV |
| H14 | The Steam Deck's Game Mode and gamescope [P17] | person | |
| H15 | The iPad build and big screens: the layout of each screen in both orientations and split view | ui | iPad |
| H16 | The ZX Next shows the group's latest image: `.cbb show` (Layer 2 in 320×256 with 256 colours or 640×256 with 16, dithered), each new image shown over the program in front while the network runs and the screen given back on a key, `-tape` through EAR; `.cbb speed` and the install's speeds stepping down until a file arrives whole; the files' SHA-256 checked on the Next | fleet, person | ZX Next |

## 13. The apps (A)

| ID | Case | How | Needs |
|---|---|---|---|
| A1 | The iPhone app: create a group, add devices (camera and six-digit code), Devices list, rename, remove, make admin and take the rights back, move the group, Internet switch, send and fetch, and Settings [P27] | ui | |
| A2 | The Android app: the same, plus the foreground service, sending through accessibility, one tap, the share sheet | ui | |
| A3 | The watches: devices, events, the Internet switch, the emergency actions, the quick-action buttons, the phone out of reach [P29, P33] | ui, person | Apple Watch, Wear OS watch |
| A4 | The Mac app: window and menu bar, send and fetch, admin actions behind the password, a cancelled prompt changes nothing, a stopped service explained with details on and off, the remote paste target, Accessibility lost after an update shown [P31] | ui | |
| A5 | The tray app on GNOME, KDE and Windows: the same through pkexec and UAC, in Russian too [P32] | ui | |
| A6 | Notifications of the group's events: one per event, the switches respected, never the clipboard; prompt on the iPhone through the push sender [P28] | ui | |
| A7 | The Dynamic Island: the timer, the shield, the result, never the text [P30] | ui, person | iPhone |
| A8 | Collections: make, rename, move devices, the order of tiles, one level, a device in one collection; Arrange mode with drag, the menu, VoiceOver and TalkBack actions, the keyboard; search and filters; the watch shows the phone's arrangement; the paste picker grouped the same; kept per installation, never in a record | ui | |
| A9 | Languages: all eight (zh en es ru ar sw he hi) in the tray, Android, iPhone and Mac UI tests, nothing English left over or cut off, Arabic and Hebrew from right to left; accessibility labels; every text of every app translated with its placeholders (repocheck); the language menu when the system's language has none | ui | |
| A10 | The F-Droid flavour without Wear OS: builds reproducibly, works without Play services [P33] | ui | |
| A11 | The iPhone's background app refresh runs and syncs | person | iPhone |
| A12 | "Sync clipboard" without opening the app: the app's CBB shortcut added from Settings and run by Back Tap, the Action button, the home-screen widget on both phones, the Control Center control; one line says what it did | ui | |
| A13 | The iPhone's share extension: text and links at once, images and files up to 50 MB, waits until a computer fetched them, at most a minute; a debug build without the app group says there is no group | ui | Apple account |
| A14 | The Start screen: Create a group, Join a group, Restore with the recovery key, the language and settings before a group | ui | |
| A15 | Themes: ten colours in System, Dark and Light; tiles and list; every device icon | ui | |
| A16 | Plain-language paths: a lost phone ("remove it on your other phone"), a group with one admin advised to add a second, errors in one line with the next step | ui | |
| A17 | The Aurora OS app: the signed package installs through the store's installer; it joins by its QR code (a computer of the group scans and dials in); the group's copies reach its clipboard while it is in front; a copy goes out when it comes to the front and from the pull-down menu; the main page shows the members and the last copy; "Leave the group" deletes the membership; the key stays in its OP-TEE token across restarts | person | Aurora phone |
| A18 | Two buttons on every app (the Mac, the tray app, the iPhone, Android, the watches, Aurora): sync on and off and over the internet, each showing where it stands and changing it on every device of the group the button speaks for | ui, real | |
| A19 | The Aurora OS app's further pages: moving the group to this phone using the recovery key (hardware admin key as the new main device), collections and tile ordering, Bluetooth keyboard typing into a paired device in its layout and speed, remote pastes once enabled, and received images and videos in the gallery | person | Aurora phone |

## 14. Security (S)

| ID | Case | How | Needs |
|---|---|---|---|
| S1 | The internet path shows nothing: captures at the server find no marker, name or device ID, and units of one size | real | |
| S2 | The LAN shows nothing: captures on a member find no marker or name; only TLS and mDNS | real | |
| S3 | Whoever breaks into a server reaches nothing on that computer but the server's own folder and port | real, fleet | |
| S4 | A server exposes one port to the internet: nmap from outside | real, fleet | |
| S5 | Without the path of its link nobody opens a mailbox at the group's server: it answers as if there were none | real, fleet | |
| S6 | A removed device over the internet cannot reach anyone and reads nothing of the group at its server | real | |
| S8 | The server learns little: neither its disk nor its log has names, device IDs or what is copied; what a thief takes from it opens nowhere | real, fleet | |
| S9 | Fail closed: nothing leaves for the internet but to the group's servers | real | |
| S10 | Hidden texts never reach a disk | real | |
| S11 | Local access to the sockets | real | |
| S12 | The installers' firewall rules are exactly those listed | real | |
| S13 | Two groups on one network stay apart | fleet | |
| S14 | A stranger on the local network learns nothing and cannot harm a member | fleet | |
| S15 | Logs carry no secrets | real | |
| S16 | Files at rest readable only by the service | real | |
| S17 | Commands: a captured command replayed is refused; one changed in transit is refused | fleet, helper | |
| S18 | The servers keep nothing | real | |
| S20 | Fuzzed member, pairing and control frames for an hour: no crash, no leak | fleet | |
| S21 | A stranger on the network learns no name, no device ID and no group: neither from mDNS nor from the port, which answers nothing and ends the connection in 10 s | fleet | |
| S22 | Signed releases: the envelope checks against the shared vectors on the devices themselves (Go, cbb, both kits) | fleet, ui | |
| S23 | Commands passed on by a member cannot be changed or forged by it | fleet | |
| S24 | A stolen admin computer (its state, with keys in a file, copied to a fresh container): it copies and commands as that computer and changes nothing in the group; once the main device removed the computer, the copy erases the group, and the same state put back copies and commands nothing; the computer itself, back on, hears that it was removed and erases the group too. A computer and a copy of its state that are on at one time while nobody removed it: every other device says that its key is copied and sends neither anything, until the computer leaves and the main device removes it | fleet | |

## 15. Load, concurrency and faults (E)

| ID | Case | How | Needs |
|---|---|---|---|
| E1 | Latency: 200 copies from different members; p50 and p95 at each receiver (p95 at most 2 s on the local network, 5 s through a server) | real, fleet | |
| E2 | Throughput: every member copies every 100 ms for 3 minutes; all end on one text; no restarts; memory and descriptors back to where they started | real, fleet | |
| E3 | Many members: 32 members with cbb-helper and 8 without in one group; all join and within 2 minutes see each other online, a copy reaches all within 5 s, half are removed | fleet | |
| E4 | Big transfers at once: three members send 50 MB files to one while texts flow; each is delivered whole (SHA-256), texts on time | real, fleet | |
| E5 | Many clients on one member: 100 `cbb status` and `paste` at once; 20 joiners with wrong codes at once | fleet | |
| E6 | A server under load: 16 devices over the internet, each copying; the CPU and memory of the server on the router and a small board | fleet, real | |
| E7 | A bad network [F4]: 30% loss, 300 ms delay and reordering at the main device; 20 copies; the last wins, nothing twice | real, fleet | |
| E8 | The member port blocked both ways for a minute [F5]; the next copy reaches the member | real, fleet | |
| E9 | Restarts during everything: members killed at random every 30 s for 10 minutes while copying | fleet | |
| E10 | Soak for 24 h: a copy every 30 s from a random member, a fault every hour, two copies at the same moment every hour after which all have one, memory and descriptors sampled every 5 minutes; flat, no restarts; a line of progress every 10 minutes [Soak] | real, fleet | |
| E11 | The service hung [F13]: SIGSTOP; commands answer within seconds; after SIGCONT it catches up | real | |
| E12 | Small-device budgets: a small device capped as a Raspberry Pi Zero (512 MiB, 0.25 CPU) and as a router (128 MiB, 0.25 CPU) joins a group; idle memory and CPU, 20-copy arrival p95, memory after 200 more copies, and container peak stay within each class's budget (`fleetbudget.go`); a p95 that a busy computer held up does not count (`fleetheld.go`); a real Pi Zero and router confirm measurements before a release | fleet, real | |

## 16. What the bench needs

- `controller` runs the fleet: Docker with bridge and macvlan networks, QEMU for OpenWrt and
  FreeBSD, and a JVM for the Kotlin phone. When `controller` cannot host 40 containers and two
  virtual machines, a second Linux host (such as an x86 mini PC) runs the fleet.
- `mac` runs the iPhone simulator and XCUITest, the Android emulator (phone, Wear OS, Android TV),
  and the Swift kit tests.
- A smart plug power-cycles `small` (`I17`); `rtcwake` wakes the Linux desktop (`I18`).
- `router` serves as a device under test with automatic revert timers for any configuration change.
- A test signing key and local release feed live on `controller`.
- Physical phones and watches verify hardware-only behavior (Secure Enclave, Face ID,
  WatchConnectivity, Wear OS Data Layer, and wrist detection).
- Physical TVs verify `T17`, `T19`, and `H13` (the Android TV emulator covers UI tests).

## 17. How it is run

After staging and installing a build with `go run ./tools/bench -build DIR reset`, run
`go run ./tools/bench all` (passing `-cbb FILE` and `-cbb-time FILE` to include `fleet` and
`time`). It runs `check` and every automated suite in sequence, resets devices with `-quick`
between real-device suites, and writes one combined report along with the coverage table
(`coverage.txt`) and a list of skipped cases with reasons.

`go run ./tools/bench coverage` prints the coverage table alone from this catalogue,
[testbench-functions.md](testbench-functions.md), and the `automated` map in
`tools/bench/catalogue.go`. A case counts as covered in full when its suites supply every execution
kind listed in **How** (either `real` or `fleet` satisfies `real, fleet`; `person` is never
automated). That check compares execution kinds, not every individual step in a case description.

Run any single suite on its own (for example `go run ./tools/bench faults`), and use `-only a,b` to
restrict real-device runs to selected inventory hosts.
