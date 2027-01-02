<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Platform parity

For engineers and reviewers: the capabilities supported by each device class and which components
have been tested on physical hardware. For user-facing platform capabilities, ports, and file
paths, see [Devices, ports and files](reference/devices.md). For planned features, see
[What is planned](planned.md).

Devices within a class support the same feature set unless an operating system restriction prevents
it:

- **Computers**: Linux, macOS, and Windows (`cbb` with `cbb-helper`).
- **Phones**: Android, iPhone, Aurora OS (and Sailfish OS, `apps/silica`), and HarmonyOS 5 and
  later (`apps/harmony`).
- **Small devices**: `cbb` without `cbb-helper` on small Linux devices and routers, the Arduino
  Nano ESP32 firmware, and the ZX Spectrum Next (through its Raspberry Pi).

Table markers: **yes** (supported), **OS** (restricted by the operating system; reason noted),
**gap** (not yet implemented for that platform), and
**not yet** (in progress for an experimental small-device target).

## Computers

| Capability | Linux | macOS | Windows | Notes |
|---|---|---|---|---|
| Service, desktop agent, autostart | yes | yes | yes | systemd and desktop autostart; LaunchDaemon and LaunchAgent; Windows Service and sign-in entry |
| Core `cbb` commands (`pair`, `remove`, `admin`, `recovery`, `group-copy`, `invite`, `global`, `copy`, `send`, `paste`) | yes | yes | yes | Single `cbb` binary across all three platforms |
| Skip password-manager secrets | yes | yes | yes | X11/Wayland hint, `ConcealedType`, Windows clipboard formats |
| Send files to one device, take its files | yes | yes | yes | `cbb send -on`, which shows how far they are; of the apps the iPhone, iPad, Mac and Android have the screens ([Files on phones and tablets](apps.md#files-on-phones-and-tablets)), not tried on real devices yet, and the others none ([Files and long texts](bus-exchange.md#files-and-long-texts)) |
| Battery detection | yes | yes | yes | |
| Installer and uninstaller (`--purge` / `-Purge`) | yes | yes | yes | |
| One-line installer with checksum and signature verification | yes (`get.sh`) | yes (`get.sh`) | yes (`get.ps1`) | |
| Package manager | Homebrew | Homebrew | winget (`cbb install` afterward) | Releases generate the winget manifest |
| Custom member port (default `8764`) | yes (`--port`) | yes (`--port`) | yes (`-Port`) | |
| Inbound restricted to local network (in `cbb`) | yes | yes | yes | Member port drops non-local source addresses |
| Inbound restricted to local network (by OS) | yes (ufw, firewalld) | **OS** | yes (Windows Firewall) | macOS application firewall filters per binary, not per IP range |
| Outbound restricted to local network and the group's server (in `cbb`) | yes | yes | yes | `engine/src/cpb/lan.rs`; a TV: `internal/netguard` |
| Outbound restricted to local network and the group's server (by OS) | yes (systemd unit) | **OS** | yes (Windows Firewall rule) | macOS lacks per-address app firewall rules |
| Optional `100.64.0.0/10` local network | yes (`--home-cgnat on`) | yes (`--home-cgnat on`) | yes (`-HomeCgnat on`) | Applied consistently to `cbb`, inbound firewall rules, and outbound limits |
| Skip firewall changes on request | `--no-firewall`, `CBB_FIREWALL=no` | `--no-firewall`, `CBB_FIREWALL=no` | `-NoFirewall`, `CBB_FIREWALL=no` | |
| Error details switch in `cbb` | `-debug`, `CBB_DEBUG=1` | same | same | |
| Error details switch in installers | yes (`CBB_ERROR_DETAILS=1`) | yes (`CBB_ERROR_DETAILS=1`) | yes (`-Details`, `CBB_ERROR_DETAILS=1`) | |
| Text-console helper (`tmux`) | yes (`--console`) | **OS** | **OS** | Intended for headless Linux machines |
| Uninstall from OS app list | — | **OS** | yes (Settings, Apps) | Linux has no single system app list |
| Signed binaries and packages | — | Developer ID, notarized, signed `.pkg` with Mac app | Ready; requires Authenticode certificate | Release workflow signs Windows binaries when a certificate secret is present |
| Hardware-backed device keys | yes (TPM 2.0 via `member/src/tpm.rs` and `internal/tpmkey`) | yes (Secure Enclave on Apple silicon or T2 via `member/src/sekey.rs`) | yes (TPM 2.0; not yet tested on physical PC hardware) | Falls back to service-only files when no hardware is present |
| A server of the group's own, `cbb-mailbox` | yes ([A server of your own](admin/server.md)) | yes | — | Built and tested in CI; not on real machines yet. The screen **Server** of the iPhone, iPad and Mac or `cbb global server` names it on the main device |
| Self-update (manual and daily timer) | yes (`cbb update`) | yes (`cbb update` or Homebrew) | yes (`cbb update` or winget) | [Installing: updating](guide/install.md#updating) |
| Remote paste and quick actions as target | yes | yes | yes | Disabled by default until enabled locally by that device's user |
| Consent-based firewall rules (`--express` / `-Express` skips prompts) | yes | yes | yes | Prints manual commands for nftables and iptables |
| Detect unknown blocking firewall via home check | yes | yes | yes | `cbb status` warns when home peers cannot connect inbound |
| Act as a Bluetooth LE keyboard | yes (`cbb keyboard`, BlueZ) | **OS** | **OS** | macOS and Windows reserve the Bluetooth HID service for the OS |
| Network TV remote (Android TV, Google TV, Apple TV, Roku) | yes (`cbb remote`) | yes | yes | Shared Go helper implementation |
| Group settings in desktop apps (lifetimes, key level, recovery key on YubiKey) | yes (Linux app) | yes (Mac app) | yes (Windows app) | On FreeBSD in `cbb ui` |
| Group notices, and invitations in desktop apps | yes (Linux app) | yes (Mac app) | yes (Windows app) | Shows the notices; invites and joins [from another network](bus-joining.md#from-another-network). `cbb ui` does the same on FreeBSD |
| Tested on physical hardware | yes | yes | not yet | Windows tested in an Arm Windows 11 VM |

## Phones

| Capability | Android | iPhone | Aurora OS | HarmonyOS | Notes |
|---|---|---|---|---|---|
| Create a group, its keys behind the hardware | yes (StrongBox or TEE behind biometrics/lock); no where the Keystore has no such hardware | yes (Secure Enclave behind Face ID/passcode) | yes (OP-TEE behind app PIN on Aurora 5); no on Aurora 4 / Sailfish OS, whose keys are in a file | yes (HUKS behind User Authentication Kit) | Not tried on real phones yet ([On a phone](bus-owner.md#on-a-phone)); Aurora 5.1.5 exposes no OS biometric API to regular apps |
| Owner key [born in the chip](bus-owner.md#an-owner-key-born-in-the-chip) | yes, with KeyMint 5 | yes, with iOS 26 | no: OP-TEE does not know ML-DSA | no: HUKS does not know ML-DSA | Elsewhere the owner key is sealed on the disk. A Mac has it too, with macOS 26: tried on one with Apple silicon, where the bus took the signatures of `cbb-owner-key`. Not tried: a real iPhone, a real Android phone with KeyMint 5, an Intel Mac, a key of another Mac |
| Add a device by its QR code or digits, on the main device | yes | yes | yes | yes | [Through an admin](bus-joining.md#an-admin-carries-the-code) on iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS, and with `cbb pair`; not tried on real phones yet; core QR reader used on Aurora OS |
| Join another group as a member | yes | yes | yes | yes | Not tried on real phones yet; every phone joins as a member; main device promotes admins afterward |
| Manage devices (make admin, remove) | yes | yes | yes | yes | Only the main device; not tried on real phones yet |
| Main-device settings (key level, copy lifetimes, recovery key) | yes | yes | yes | yes | Not built yet on phones ([On the bus](bus.md), "Not built") |
| Move the group with the recovery key (sheet or YubiKey) | yes: sheet, or YubiKey via NFC or USB-C (`UsbManager`, `ccid_bulk`) | yes: sheet, or YubiKey via NFC or USB-C (`CryptoTokenKit` where supported) | yes: sheet, or YubiKey via USB-C through `pcscd` (`pcsc`) | yes: sheet, or YubiKey via NFC (`IsoDep`) or USB-C (`usbManager`, `ccid_bulk`) | The core speaks PIV through the app (`host.card`); the iPhone, iPad, Mac, Android, HarmonyOS and Aurora OS do the whole move, not tried on real devices yet; `cbb recovery` does the whole move, on a computer outside the group too; USB-C card paths not yet tested on physical cards |
| Keep [the copy of the group](bus-owner.md#the-copy-of-the-group) and give it to a new device | yes | yes | yes | yes | The core does it. **Copy of the group** on the iPhone, iPad, Mac, Android, HarmonyOS, Aurora OS, Windows and Linux, and `cbb group-copy` on a computer, choose the devices on the main device |
| Sync over the internet (**Internet**) | yes (background and foreground) | While app is open (**OS**) | While app runs | While app runs or continuous task | Over [the server of the group](bus-group.md#the-server-of-the-group); not tried on real phones yet; iOS suspends background network connections |
| Receive copies automatically | yes (foreground service) | **OS** (while app is open) | yes | While app is in foreground | iOS restricts clipboard reads and writes to the foreground |
| Send copies without a tap | yes (accessibility service) | **OS** | **OS** | **OS** | iOS uses Back Tap / Action button shortcut; Aurora OS and HarmonyOS send when brought to the foreground |
| [Woken by the group](wake.md) while the app is closed | yes (Google's FCM, or UnifiedPush in the F-Droid app) | yes (APNs) | no | After a tap on the notification (**OS**), in mainland China only (Push Kit) | Not tried on a real HarmonyOS phone; the project has no key of Push Kit yet |
| Share sheet / share menu | yes (text, links, images, files up to 1 GiB) | yes (text, links, images, files up to 1 GiB) | yes (text, links, images, files up to 1 GiB) | yes (text, links, images, files up to 1 GiB) | |
| Quick control outside the app | Quick Settings tile, notification **Send** button | Control Center switch (iOS 18+) | App cover: status, and sync on or off | App icon shortcuts and Intents Kit | iOS Control Center switches cannot long-press to open the app (**OS**) |
| Home-screen widget | yes | yes | **OS** (uses app cover) | yes (Form Kit) | |
| Rename a device | yes | yes | yes | yes | Not built yet ([On the bus](bus.md), "Not built"): the engine does not list the action, so no app offers it |
| Group notices and removed/changed-root cards | yes | yes | yes | yes | Driven by core `notices` and `root_changed` |
| Error details switch without developer tools | yes | yes | yes | yes | Revealed by tapping version 7 times in Settings |
| Dynamic wallpaper color theme | yes (Material You) | **OS** | System ambience | no | Material You is Android-only |
| Images, files, and sending remote paste to computers | yes | yes | yes | yes | The iPhone, iPad, Android, HarmonyOS and Aurora OS send and take files ([Files](apps.md#files-on-phones-and-tablets)), not tried on real devices yet. Phones do not receive remote paste; iOS forbids apps from typing into other apps (**OS**) |
| Invite and join [from another network](bus-joining.md#from-another-network) | yes | yes | yes | yes | Any phone joins by an invitation, and the main device sends one; not tried on real phones yet |
| Arrange tiles and local collections | yes | yes | yes | yes | Stored locally per installation; mirrored to paired watches |
| Act as a Bluetooth LE keyboard | yes (where OEM includes HID profile) | **OS** | yes (BlueZ) | yes (HID over GATT, without LED reports) | iOS reserves Bluetooth HID for the OS |
| Tested on physical phone | not yet | yes (iPhone 12 Pro Max) | yes (F+ R570E, Aurora 5.1.5) | not yet | Android tested in CI emulator; HarmonyOS native module, ArkTS, and Node logic tests run in CI |

## Small devices

| Capability | `cbb` on small Linux devices | Arduino Nano ESP32 | ZX Spectrum Next (with Pi) | Notes |
|---|---|---|---|---|
| Join by phone QR code or computer code | yes | not yet | yes (through Pi) | |
| Sync clipboard | yes | not yet | yes (through Pi) | ESP32 Wi-Fi, USB, and BLE keyboard firmware is built; sync is [planned](planned.md) |
| Accept connections from phones and Macs | yes | not yet | yes (through Pi) | |
| Hidden texts (`copy -hidden`) | yes | not yet | yes (`.cbb text -s`, `.cbb copy -s`) | |
| Sync over the internet | yes | not yet | yes (through Pi) | Over [the server of the group](bus-group.md#the-server-of-the-group); not tried on real devices yet |
| Self-update | yes (`cbb update`, Linux and OpenWrt) | not yet | yes (`.cbb update` through Pi) | |
| Error details switch | yes (`-debug`, `CBB_DEBUG=1`) | not yet | yes (`.cbb -d`) | |

## The app's state

Every app draws the same [app state](api.md#the-apps-state), which follows the
[app scenario](scenario.md); the Apple apps are its first implementation. A platform that cannot
follow a row, or whose system rules require otherwise, asks for an extension that names the row and
the reason, and the difference is written here. None is written yet.

## On real devices

This table records what each component implements, how CI verifies it, and what has run on
physical hardware.

| Component | Build and CI status | Tested on physical hardware |
|---|---|---|
| Linux service, desktop clipboard (X11, Wayland), `tmux`, `cbb copy` / `paste` | Built and tested in CI | Yes (Raspberry Pi, Steam Deck) |
| macOS service and pasteboard agent | Built and tested in CI | Yes |
| Windows service, clipboard agent, installer | Built and tested in CI (`windows-latest`) | Windows 11 Arm virtual machine only; not yet on a physical PC |
| FreeBSD and OPNsense service and installer | Built and tested in CI (FreeBSD 15.1 VM) | Not yet |
| OpenWrt service and installer | Built and tested in CI (OpenWrt in QEMU) | Not yet |
| iPhone app (main device, admin, device list) | Built and tested in CI (iOS Simulator) | Yes (iPhone 12 Pro Max): root key in Secure Enclave with Face ID, admitting computers, promoting an admin computer, two-way sync; second phone and recovery not yet tried |
| Android app (full and reproducible F-Droid APKs) | Built and tested in CI (unit tests, emulator, reproducibility) | Not yet |
| Aurora OS and Sailfish OS app (`apps/silica`) | Built (unsigned RPMs for Aurora 5, Aurora 4, Sailfish OS) and Qt host tests in CI | Yes (F+ R570E on Aurora OS 5.1.5); group creation, YubiKey over `pcscd`, a token that seven wrong PINs locked, and sync over the internet not yet tried on the phone |
| HarmonyOS app (`apps/harmony`) | Rust core, N-API module, ArkTS compiler/linter, and Node logic tests in CI (HAP requires HarmonyOS CLI / DevEco Studio) | Not yet |
| Mac app (menu bar) | Built and tested in CI | Yes |
| Linux app (`apps/linux`), with the service and with the engine inside | Its screens, both engines and the service tested in CI under Xvfb, which builds both for amd64 and arm64 | Not yet |
| App for the terminal (`cbb ui`), on every computer but Windows | Its screens and keys, and `cbb ui` in a pseudo-terminal, tested in CI on Linux; the builds for FreeBSD and OpenWrt only compiled | Not yet |
| Windows app (`apps/windows`), with the service and for the Microsoft Store | Its screens and logic tested on Linux and on WinUI in CI, which builds both packages too | Not yet |
| Apple Watch, Wear OS, and HarmonyOS watch apps | Built and tested in CI (Apple Watch, Wear OS, HarmonyOS watch Node tests) | Apple Watch Ultra (device list); Wear OS and HarmonyOS watch not yet |
| `cbb` without `cbb-helper` on small Linux devices | Built and tested in CI e2e | Yes (joined a group on a Raspberry Pi Zero W) |
| Arduino Nano ESP32 firmware | Wi-Fi, USB, and BLE keyboard built and tested in QEMU in CI | Not yet |
| Sync over the internet between computers (`cbb global`, `cbb invite`), in release 0.6.3 | Built and tested in CI | Not yet |
| Sync over the internet for phones and small devices, in release 0.6.3 | Built and tested in CI | Yes: iPhone on mobile data through `cbb.tools` |
| Images, files, and formatted text | Built and tested in CI | Not yet |
| Remote paste and quick actions | Built and tested in CI | Remote paste from iPhone to Mac (on the local network and over the internet); Windows, Linux, and quick actions not yet |
| TPM 2.0 keys (Linux/Windows), Android Key Attestation, key levels (`cbb keys`) | Built and tested in CI against `swtpm` | Windows VM only; physical TPM PCs and Android hardware not yet |
| Hybrid signed releases, `cbb update`, Android self-update | Built and tested in CI with pinned YubiKey roots (`internal/release/roots/roots.pem`) | Not yet exercised on a published user upgrade |
| Project forwarder and open blind relay (`cbb.tools`), for release 0.6.3 | Deployed and tested | The forwarder carried the sync of a phone with a Mac |
| Bluetooth keyboards and network TV remotes (`cbb keyboard`, `cbb remote`) | Built and tested in CI against fake TVs and BlueZ | Yes (typing on an Apple TV 4K) |
| Homebrew (`hunterewok/tap`) and signed macOS `.pkg` / TestFlight | Release workflows configured | Not yet run end to end for a published release |
