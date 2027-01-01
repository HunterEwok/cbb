<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# How it works

For anyone who wants to understand what happens to their copies and how Connect Beyond Borders
connects their devices. Connect Beyond Borders shares one clipboard across your own devices
without an account and without a cloud that keeps your copies.

What the code on `main` cannot do yet is in [On the bus](../bus.md#not-built).

For setup steps, see [Quick start](quickstart.md). For engineering details and the wire format,
see [Design](../design.md) and [Protocol](../protocol.md).

## What happens when you copy

When you copy a text on one device, Connect Beyond Borders encrypts the copy
for your other devices and sends it across the local network. Over the internet it goes through a
server that cannot read it.

How each device sends and receives copies depends on what its operating system allows:

- **Computers and small devices**: Copying sends the copy to your group automatically, and
  incoming copies enter your clipboard automatically while **Sync** is on.
- **Android phones**: The app receives copies in the background automatically. To send copies,
  you can turn on its accessibility service for automatic sending, or tap the app's sync button.
- **iPhone, Aurora OS, and HarmonyOS phones**: Mobile operating systems restrict clipboard
  access in the background. While the app is open on screen, it listens automatically like a
  computer. When you use the sync button or gesture (such as the Action button or Back Tap on an
  iPhone), the phone swaps its clipboard with the group's latest copy. If your phone's clipboard
  is empty, it receives the group's copy without overwriting it.

Connect Beyond Borders protects every copy in layers:

- **End-to-end encryption**: Before a copy leaves the device where you copied it, that device
  encrypts (seals) the copy for only the devices in your group that read copies and signs it
  with its own key. The sealed copy travels inside an encrypted connection (TLS 1.3) where both
  devices verify each other's keys. A server on the way cannot read, alter, or forge a copy.
- **Text, images, and files**: A text you copy goes to every device of your group that is on. Images
  and files stay where you copied them until you send them to one device, for example with
  `cbb send -on DEVICE FILE`. See
  [Images, files and formatted text](images-and-files.md) and
  [Limits and lifetimes](../reference/limits.md#copies).
- **Passwords and other hidden texts**: Connect Beyond Borders skips items that a password manager marks as
  secret. A text that you send as hidden is shown on no screen, expires after a short lifetime
  (60 seconds by default), and clears from clipboards when its time ends. On a phone, **Send as a
  secret** in the Share menu, or in the menu of a long press on the app's icon, sends a text as a
  secret.
- **No clipboard history**: Connect Beyond Borders keeps no history of past copies. Every copy
  carries a group-wide lifetime (5 minutes by default for ordinary copies, and 60 seconds for
  hidden texts). Once that time passes, devices stop writing the copy to clipboards.
- **Pausing sync**: Each device has a **Sync** switch. Turning **Sync** off keeps your clipboard
  private to that device while the device stays connected to the group. Another device
  can also mute one whose clipboard misbehaves.

## The group

Your devices form a **group** that shares one clipboard. Every device keeps a copy of the
group's signed device records, which list every device in the group, its role, and any removed
devices. Because every device verifies these signed records itself, no server decides who is in your
group.

A group belongs to one person. Two people who want separate clipboards create two groups.

Only devices that you admit with a pairing code or QR code can join your group. If you lose a
device, remove it on the main device, and every other device refuses it.
See [If a device is lost](lost-device.md).

Each device has a role in the group:

| Role | Which devices | What it does |
|---|---|---|
| **Main device** (called *root* in command-line tools) | The phone that creates the group, or a computer when you run [without the app](without-app.md) | Holds the group's main key, adds and removes devices, chooses admins, and sets group rules |
| **Admin** | Another phone or a computer chosen by the main device | A computer starts adding a device with `cbb pair`: it takes the code of the new one, and you [confirm it on the main device](without-app.md#3-add-a-second-admin-and-keep-your-recovery-sheet-safe). Sends actions such as [remote paste](remote-paste.md). It removes, renames and invites nobody |
| **Member** | Every computer, phone, and small device (such as a router or Raspberry Pi; see [small devices](../../member/README.md)) | Syncs the clipboard |
| **Rootless member** | A Linux computer installed without administrator rights (`sudo`) | Syncs like any member, but cannot be the main device or an admin ([rootless members](#rootless-members)) |

The [server](#over-the-internet-the-server) where your devices meet over the internet has no role in the group. It is not a
device of it and gets no copies.

A paired Apple Watch, Wear OS watch, or HarmonyOS watch works through its phone to show the
group's devices and toggle syncing over the internet; see [The apps](apps.md).

Where a device keeps its keys determines what a thief can take if the device is stolen:

- **Phones** create their keys inside security hardware—the Secure Enclave on an iPhone, the
  Android Keystore (StrongBox or TEE), the secure element on Aurora OS, or HUKS on
  HarmonyOS—where the keys stay. Signing a group change on the main device asks for your face,
  fingerprint, passcode, or (on Aurora OS) the app's own PIN; everyday syncing works without asking.
- **Computers** keep their member key in hardware when available: the Secure Enclave
  on Macs with Apple silicon or a T2 chip, and the hardware security chip (TPM) on Linux and
  Windows PCs; a computer that is the main device keeps its main key there too. Computers
  without that hardware and small devices keep keys in files that only Connect Beyond Borders
  can read.

For full details on key storage and verification, see [Keys and attestation](keys.md).

### Rootless members

A normal Linux install asks for administrator rights (`sudo`) once so Connect Beyond Borders can
run under its own system account in a tight sandbox. That separation keeps your browser, games,
and other programs from reading your device's keys.

On a Linux computer where you do not have `sudo` (such as a work computer), a rootless install
runs under your own user account. It syncs like any member, but any program you run can copy its
key files and impersonate that device. For that reason, a rootless member can never be the main
device or an admin. The device list labels it **Member, rootless**.

A Steam Deck supports a normal install because its user has `sudo`; see
[Installing on SteamOS](install.md#steamos-steam-deck).

## Two kinds of group

A group can include at least one computer or small device, or it can consist of phones alone.
Both setups work, and you can add a computer to a phones-only group at any time.

| | With a computer or small device | Phones only |
|---|---|---|
| Main device | A phone (in its security hardware), or a computer [without the app](without-app.md) | A phone (in its security hardware) |
| Sync on the local network | Direct encrypted connections | Direct encrypted connections while the apps are open |
| Sync over the internet | Yes | While the apps may run: a phone that sleeps gets a copy when it wakes up in time |

A phone takes connections only while its app is on the screen, because mobile operating systems do not let apps wait
for them in the background. Computers and small devices always do.

Adding a computer that stays on, such as a desktop, home server, router, or Raspberry Pi, gives
you a device that is always there to sync with.

## On the local network

On the local network, your devices find each other automatically through local network discovery
(mDNS) and connect directly over encrypted TLS 1.3 connections. Nothing leaves your network, and
no server sits between your devices. You can turn off any device while the remaining devices
keep syncing.

![On the local network, a phone, laptop, desktop, and Raspberry Pi connect directly to each other with encrypted connections found by mDNS, with no server between them](../images/at-home.svg)

**Known local networks**: Computers remember the local networks where they meet your group
(identified by the network and its router). On an unfamiliar network, such as café or hotel Wi-Fi, a
computer stays quiet: it does not announce itself or accept incoming connections, but it finds and
connects to a device of yours that is there, such as a phone with the app open.

**Separate networks on the local network**: Local network discovery (mDNS) does not cross routers between
separate local networks, such as a dedicated network for smart devices. You can join two local networks in three ways:

- Run Connect Beyond Borders on a router connected to both networks.
- Give a computer or small device the address of a computer on the other network
  ([small devices](../../member/README.md#install)).
- Turn **Internet** on, on the devices of both networks ([over the internet](#over-the-internet-the-server)).

## Over the internet: the server

When a laptop or phone leaves your local network, it cannot find your other devices through local
discovery. To keep syncing, your devices meet at a **server**: `cbb.tools`, which the project runs, or
[one of your own](over-the-internet.md#a-server-of-your-own). A group uses one server, and all its devices use the same one.

![Over the internet, a laptop and a phone connect to the server over TLS 1.3, and so do a desktop and a Raspberry Pi on the local network. The server reads nothing](../images/server.svg)

The server does two things:

1. **It passes things on.** Each device with **Internet** on keeps one HTTPS connection to the server. What another device
   sends it arrives at once.
2. **It keeps a mailbox for each device.** When a device sleeps, a copy waits in its mailbox until the device wakes up
   or the copy's time is over, 5 minutes unless you change it. A quick action or remote paste waits 10 seconds, and
   nothing stays longer than an hour.

- **The server cannot read anything.** Your devices seal everything for each other before they send it, and the server
  has none of their keys. It is not a device of your group.
- **Images and files** go only over a server of your own. `cbb.tools` carries texts, remote pastes and quick actions.
- **On the local network** your devices connect directly. Only what a sleeping device misses goes to its mailbox.
- **When the server does not answer,** your devices say so and go on syncing on the local network.

For setup steps, see [Over the internet](over-the-internet.md).

## What the server can see

| | |
|---|---|
| Your copies, files and commands | No |
| Which device sent something | No |
| Device names, the name or keys of your group | No |
| The network address of each device, and when it is connected | Yes |
| When something comes for a device, and roughly how much | Yes |

Connect Beyond Borders uses no accounts, no cloud storage, and no telemetry. When syncing over
the internet is off, the service on a computer communicates only on the local network. When syncing
over the internet is on, the service communicates only with your local network and the server of your
group. The program enforces this boundary on every system, and Linux and
Windows also enforce it with system network rules.

When a phone app is closed and notifications are on, a device that needs the phone can wake it, for a
file sent to it, say. It asks `cbb.tools` and the phone's push service for that. The push holds nothing of
your copies or your group: the phone takes what waits from your own devices. A copy for the whole group wakes no phone.

For a complete list of what other parties (such as your Wi-Fi network, update checks, and app
stores) can see, read [Privacy: who sees what](privacy.md). For the full technical
specification, see [Design](../design.md) and [Protocol](../protocol.md).
