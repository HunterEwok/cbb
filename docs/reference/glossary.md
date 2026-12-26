<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Glossary

For all readers looking up the exact terms used in Connect Beyond Borders apps, command-line
tools, and documentation. Where the apps use a dedicated user-facing label, that label appears
first, with the protocol or CLI term in parentheses. Entries are in alphabetical order.

| Term | Meaning |
|---|---|
| **admin** | A device marked as an admin in the group's settings by the main device, which sets and takes back the mark. An admin starts adding a device by [sending its code to the main device](../bus-joining.md#an-admin-carries-the-code), where the person confirms it. It holds no further key beyond its own device key. The apps show the button for remote paste on the main device and on admins. Only the main device holds the keys of the group's owner, which alone sign changes of the group. A device that keeps its keys in a file may be an admin; the apps say what that means before the person makes it one. |
| **Require attestation** (*key level*) | Group setting: with it on (`proven`), only devices whose keys hardware attestation proves can be the main device or an admin; off (`hardware`, default), any device can be. See [Keys and attestation](../guide/keys.md#require-attestation). |
| **admin socket** | Local Unix domain socket used for administrative commands that modify the group or device privileges. Accessible only by root (or administrators on Windows). |
| **agent** | Per-session desktop process (`cbb agent`, also called the desktop connector on Linux) that links the graphical clipboard to the background service. |
| **attestation** | Cryptographic proof from a phone's security chip or a computer's TPM that a key was generated in hardware and cannot be exported. See [Keys and attestation](../guide/keys.md). |
| **blind relay** (*relay*) | Public server of release 0.6 where the devices of a group without a hub meet. They run end-to-end mutual TLS directly between each other; the relay sees temporary pseudonyms, addresses, timing, and volume, never clipboard content. See [How it works](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/how-it-works.md#without-a-hub-a-blind-relay) of that release. |
| **capabilities** | Bitmask advertised by a member (`admin`, `dials`, `hub`) declaring which roles it can perform. |
| **cbb-helper** | Companion Go binary installed alongside `cbb` on computers to provide hardware attestations, desktop clipboard access, Bluetooth LE keyboard, TV remotes, and `uinput` key injection. Omitted on small devices installed with `--no-helper` ([Small devices](../../member/README.md)). |
| **collection** | User-defined subset of devices organized inside an app; stored locally on that installation only. |
| **control socket** | Local Unix domain socket used by everyday CLI commands, desktop agents, and desktop apps to talk to the service. Accessible to members of the `cbb` group (`_cbb` on macOS). |
| **device record** | Signed group record describing one device (name, OS, public keys, key storage tier, role, rights, and capabilities), stored and propagated by every member. |
| **forwarder** | Public server of release 0.6 that passes on encrypted packets between devices that connect over the internet and a hub behind a provider's NAT. Holds no group keys and cannot read clipboard content. See [Running your own servers](../admin/self-hosting.md). |
| **group** | Set of one person's devices sharing a single clipboard, with no central server. Membership and permissions are verified locally from signed group records. See [How it works](../guide/how-it-works.md). |
| **hidden text** | A copy that no screen shows, such as a password: marked by a password manager (skipped automatically) or sent on purpose (`cbb copy -hidden`, **Send as a secret** in the apps). Expires after the group's lifetime of hidden texts (60 s by default) and clears from clipboards then. |
| **hub** | A computer, router, or small board of the group that the internet can reach, which runs the [server with mailboxes](../mailbox.md) for devices that connect over the internet. A phone is never a hub. The server holds no key of the group and reads nothing that it carries. See [The hub](../bus-group.md#the-hub). |
| **Internet** (*over the internet*) | Syncing clipboards over the internet, through the server with mailboxes of a hub. The switch **Internet** turns it on for a device. See [Over a server](../bus-exchange.md#over-a-server). |
| **invitation** | Single-use secret (file or QR code) of release 0.6, made by the main device, with which a device joins over the internet. See [Over the internet](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/over-the-internet.md) of that release. |
| **local network** | The network, over Ethernet or Wi-Fi, where group devices discover each other via mDNS and connect directly over mutual TLS without any server. Computers remember trusted networks; on unfamiliar ones they do not announce themselves. |
| **main device** (*root*) | Device holding the group's root key (the phone that created the group, or a computer running [without the app](../guide/without-app.md)). It alone adds and removes devices, makes admins and sets the group's rules. |
| **member** | Any device admitted to a group. Computers and small devices run `cbb`; phones run their platform apps. |
| **member port** | TCP port on which computers and small devices accept local-network connections (`8764` by default). See [Ports](devices.md#ports). |
| **move the group** (*recovery*) | Replacing a lost or retired main device using the group's recovery key (from the printed recovery sheet or a YubiKey) so another member becomes the new main device (`cbb recovery`). See [If a device is lost](../guide/lost-device.md). |
| **paste helper** | Local helper (`cbb paste-helper`) delivering remote paste into non-desktop targets (`tmux`, Linux text `console`) or synthesizing keystrokes (`uinput`). |
| **quick action** | Preset command (`lock`, `sleep`, `reboot`, `shutdown`, `cancel-shutdown`, `restart`, `keyboard-layout`) or user-defined program that an admin can trigger on a computer after that computer's user explicitly enables it (`cbb action`). See [Quick actions](../guide/quick-actions.md). |
| **recovery key** | Offline two-part key generated when a group is created (shown once on the recovery sheet and optionally sealed to a YubiKey) for moving the group to a new main device if the current main device is lost. |
| **release keys** | Project signing keys pinned in `cbb`, apps, and installers to verify `keys.json`, `release.json`, and `stable.json` before installing updates. |
| **remote paste** | Admin action (`cbb paste -on`) that inserts text, images, or files into the focused app, tmux pane, or console on another device whose user turned remote paste on (`cbb paste-receive`). See [Remote paste](../guide/remote-paste.md). |
| **revocation record** | Signed group record that permanently removes a device from the group so all members refuse its connections. |
| **rootless member** (*rootless*) | Linux installation created without `sudo` (`install.sh --rootless`), running under the user's own account. Syncs clipboards like any member, but cannot act as main device or hub because any process of that user can read its key files. See [Rootless members](../guide/how-it-works.md#rootless-members). |
| **server credentials** | Of release 0.6: short-lived, per-server cryptographic credentials rotated about once a month (and on device removal) so forwarders and blind relays never see permanent device IDs, device names, or group membership lists. |
| **service** | Background daemon (`cbb service`) on computers and small devices, managed by systemd, launchd, rc.d, procd, or Windows Service Manager. |
| **Sync** (*sync*) | Per-device switch (`cbb sync`) controlling whether that device's clipboard exchanges copies with the group. When off, the local clipboard stays private while the device remains connected. |
| **VLESS** | Protocol that carries a connection to a server inside ordinary HTTPS requests to a website (VLESS over XHTTP), for networks that pass nothing else. Nothing uses it yet. See [Protocol](../protocol.md#11-vless). |
