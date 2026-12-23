<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Devices, ports and files

For users and administrators checking platform capabilities, network ports, and file and log
locations. For the engineering capability matrix and platform gaps, see
[Platform parity](../parity.md).

**This page describes release 0.6.3.** The version after it does not create or join a group or sync
over the internet yet; see [On the bus](../bus.md#not-built).

## What each device can do

In the table below, **Computers** covers Linux, Windows, FreeBSD, OpenWrt, and OPNsense. Small
devices such as Raspberry Pi boards and routers typically install `cbb` without `cbb-helper`
(`get.sh --no-helper`; see [Small devices](../../member/README.md)): they store keys in files
(so they are never admins, though one can be a forwarding-only hub), omit `cbb keyboard` and `cbb remote`, and on MIPS routers do not include the tunnel for sync
over the internet. Rootless Linux installs (`install.sh --rootless`) sync like any member but cannot be the
main device, an admin, or a hub.

| Capability | Computers | macOS | Android | iPhone | Aurora OS / Sailfish OS | HarmonyOS |
|---|---|---|---|---|---|---|
| Sync clipboard on the local network | Yes | Yes | Yes | Yes (one gesture or while open) | Yes | Yes |
| Receive copies automatically | Yes | Yes | Yes (foreground service) | While app is open (iOS limit) | Yes | While app is open |
| Send copies automatically | Yes | Yes | With accessibility service | While app is open; one gesture in background (iOS limit) | While app is open (OS limit) | While app is open (OS limit) |
| Images and files | Yes (desktop) | Yes | Yes | Yes (while app runs) | Yes | Yes |
| Main device (*root*) | Yes ([Without the app](../guide/without-app.md)) | Yes | Yes | Yes | Yes | Yes |
| Admin | Yes | Yes | Yes | Yes | Yes | Yes |
| Hub | Yes (except rootless Linux and MIPS routers) | Yes | No | No | No | No |
| Sync over the internet (**Internet**) | Yes (except MIPS routers) | Yes | Yes (including background) | While app is open | While app runs | While app runs (or continuous task) |
| AmneziaWG and VLESS | Yes (except MIPS routers) | Yes | Yes | Yes | Yes | Yes |
| Join from afar by invitation | Yes | Yes | Yes | Yes | Yes | Yes |
| Use a blind relay | Yes | Yes | Yes | Yes | Yes | Yes |
| Receive remote paste | Yes (X11, Wayland, GNOME/KDE, Windows, tmux, Linux text console) | Yes (through Mac app) | No | No (iOS limit) | No | No |
| Run quick actions | Yes (presets and custom) | Yes | No | No | No | No |
| Act as a Bluetooth keyboard | Linux with `cbb-helper` and BlueZ 5.50+ | No (OS limit) | Yes (where supported) | No (OS limit) | Yes (BlueZ) | Yes (HID over GATT) |
| Control TVs (`cbb remote`) | Yes (with `cbb-helper`) | Yes | No | No | No | No |
| Device key storage | TPM 2.0 on Linux and Windows when present, otherwise files; files on FreeBSD, OpenWrt, rootless Linux, and without `cbb-helper` | Secure Enclave (Apple silicon or T2 Mac), otherwise files | Android Keystore (StrongBox or TEE) | Secure Enclave | OP-TEE (Aurora 5); files (Aurora 4 and Sailfish OS) | HUKS |
| Updates ([Installing](../guide/install.md#updating)) | `cbb update` (manual or daily timer); Homebrew, winget, Docker, or OS packages | `cbb update` or Homebrew | Release APK in Settings or F-Droid | App Store / TestFlight | RPM release | HAP release |

Items marked as secret by password managers are skipped automatically. Remote paste targets and
quick actions remain disabled on every device until that device's own user enables them.

## Ports

| Port | Listener | Allowed source | Purpose |
|---|---|---|---|
| TCP `8764` | Every computer and small device | Local network | TLS connections between the group's devices (`cbb/5`). Configurable via `--port` / `CBB_PORT`. |
| UDP `5353` | Every device | Local network | Local network discovery (mDNS). |
| TCP `8765` | Hub | Internet | The [server with mailboxes](https://github.com/HunterEwok/cbb/blob/main/docs/mailbox.md) of its group (HTTPS). Behind a router the port is forwarded. Another port stands in the hub's address. |
| UDP and TCP `8765` | Project open blind relay (`cbb.tools:8765`) | Internet | Default open blind relay for groups without a hub. |
| TCP `8767` | Push service of release 0.6 | Internet | Sealed wake-up push relay for closed phone apps. |
| TCP `8791` | Bug report receiver (`cbb-bug`) | Loopback only | Sealed bug report intake behind nginx (`packaging/linux/cbb-bug.service`). |
| TCP `8792` | Bug report receiver's feed (`cbb-bug -feed`) | Loopback only | The sealed reports, for the collector. |
| TCP `8793` | Collector (`cbb-digest`) | Loopback only | The maintainer's machines' runs behind nginx (`packaging/linux/cbb-digest.service`). |
| TCP `6466`, `6467` | Android TV / Google TV | Home computer (outbound) | Remote control (`6466`) and pairing (`6467`) for [`cbb remote`](cli.md). |
| TCP `49153` | Apple TV | Home computer (outbound) | Companion protocol pairing and remote control for [`cbb remote`](cli.md). |
| TCP `8060` | Roku | Home computer (outbound) | External Control Protocol (plain HTTP) for [`cbb remote`](cli.md). |
| TCP `8769` | `cbb next link` on a ZX Spectrum Next Pi | Loopback only | Local TCP bridge forwarding member traffic over the Next's ESP8266. |

TV ports listen on the TV; `cbb` only opens outbound connections to them. Installers prompt before
adding inbound firewall rules ([The firewall](../guide/install.md#the-firewall)).

## Files and logs

| System | Keys and state | Settings | Logs |
|---|---|---|---|
| Linux (system install) | `/var/lib/cbb` | `/etc/cbb` | `journalctl -u cbb` (service); `journalctl --user -u cbb-agent` (desktop connector) |
| Linux (rootless install) | `~/.local/state/cbb` | `~/.config/cbb` | `journalctl --user -u cbb` (service); `journalctl --user -u cbb-agent` (desktop connector) |
| FreeBSD, OPNsense | `/var/db/cbb` | `/usr/local/etc/cbb` | syslog (`/var/log/messages`) |
| OpenWrt | `/etc/cbb/state` (preserved across sysupgrade) | `/etc/config/cbb` | `logread -e cbb` |
| macOS | `/Library/Application Support/cbb/state` | `/etc/cbb` | `/Library/Logs/cbb/service.log` (service); `~/Library/Logs/cbb/agent.log` (agent) |
| Windows | `ProgramData\cbb\state` | Service registry key ([Settings files](config.md#settings-files)) | `ProgramData\cbb\logs\service.log` (service); `LocalAppData\cbb\agent.log` (agent) |

The [server of a hub](https://github.com/HunterEwok/cbb/blob/main/docs/mailbox-hub.md) has a user, a
folder and a log of its own:

| System | What it keeps | Log |
|---|---|---|
| Linux (system install) | `/var/lib/cbb-hub` | `journalctl -u 'cbb-hub@*'` |
| FreeBSD, OPNsense | `/var/db/cbb-hub` | syslog (`/var/log/messages`) |
| OpenWrt | `/etc/cbb/hub` (preserved across sysupgrade) | `logread -e cbb` |
| macOS | `/Library/Application Support/cbb-hub` | `/Library/Logs/cbb-hub/server.log` |
| Windows | `ProgramData\cbb-hub` | `ProgramData\cbb-hub\logs\server.log` |

Exclude state directories from unencrypted backups and enable full-disk encryption (LUKS,
FileVault, or BitLocker): anyone who copies a device's file-backed keys can impersonate that
device until an admin removes it from the group.
