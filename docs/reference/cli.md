<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Command reference

For users and administrators running `cbb` from the command line on Linux, macOS, Windows,
FreeBSD, OpenWrt, OPNsense, or small devices. This page lists every `cbb` command, flag, and
installer option.

Run `cbb help` for the commands most people need, `cbb help advanced` for the admins',
internet-sync and remote-control commands, `cbb help all` for every command a person types, and
`cbb help COMMAND` for one command. `-h`, `-help` or `--help` after any command prints the same and
does nothing else. The lists leave out the commands that systems and installers start (`service`,
`agent`, `paste-helper`, `next`); `cbb help` with the name of one prints its usage. `cbb version`
prints the version, platform, and core ABI.

## Sockets, permissions, and language

All commands except `service`, `agent`, `install`, `confirm-setup`,
`own-command`, `version`, and `help` talk to the running `cbb` service over local sockets:

- **Control socket**: Used by everyday operations (`copy`, `paste`, `watch`, `status`, `config`,
  `sync` on this device, and `agent`). Members of the `cbb` group (`_cbb` on macOS) access it
  without `sudo`.
- **Admin socket**: Used by commands that change the group or device settings (`new`, `pair`,
  `invite`, `remove`, `rename`, `admin`, `keys`, `ttl`, `recovery`,
  `leave`, `mute`, `unmute`, `sync -on`, `paste-receive`, `action`, `keyboard`,
  `remote`, `network`, and `global` changes). Only root (or an administrator on Windows) reaches
  the admin socket directly.
- **Interactive confirmation**: On Linux (polkit), macOS (Touch ID or password), and Windows
  (Windows Hello), running an admin command without administrator rights sends it over the control
  socket and triggers the system confirmation prompt. Commands that modify system files, firewall
  rules, or services (`global on`, `global off`, `global server`, `global allow`,
  `update`, `action enable` for polkit rules on Linux, `confirm-setup`, `confirm-key`, and
  `install`) still require `sudo` or an administrator terminal.

`cbb` accepts flags with one or two leading dashes (`-flag` or `--flag`).

`cbb` speaks Arabic (`ar`), Chinese (`zh`), Hebrew (`he`), Hindi (`hi`), Russian (`ru`),
Spanish (`es`), Swahili (`sw`) or English, chosen in this order, the same as `cbb-helper` and the
installers choose:

1. `CBB_LANG`, when set.
2. The locale: `LANGUAGE` (unless the locale is `C`), `LC_ALL`, `LC_MESSAGES`, `LANG`, the first
   one set deciding; `C` and `POSIX` mean English.
3. With no locale set, the system's language: the first of macOS's preferred languages (of the
   user who ran `sudo`, under `sudo`), Windows's display language, or `/etc/locale.conf` and
   `/etc/default/locale` elsewhere.
4. English, also for a language `cbb` has no translation for.

Its own texts and the messages and errors of the service and the core it shows are all in that
one language (`member/l10n/<language>.json`). Command names, flags and the service's logs stay in
English; with `CBB_DEBUG=1` an error also shows its English details.

## Global flags

Place global flags before the command name:

| Flag | Environment variable | Meaning |
|---|---|---|
| `-state DIR` | `CBB_STATE` | Override the state directory. |
| `-socket PATH` | `CBB_SOCKET` | Override the control socket path. |
| `-debug` | `CBB_DEBUG=1` | Print underlying error details under error messages. |

## cbb

Commands are listed in alphabetical order. The core cannot do some of them yet: these answer
"CBB cannot do this yet." and change nothing: `rename`, and a new level with `keys`. [On the bus](../bus.md#not-built) lists what is not built.

| Command | What it does |
|---|---|
| `cbb action` | Lists this device's quick actions (presets `lock`, `sleep`, `reboot`, `shutdown`, `cancel-shutdown`, `restart`, `keyboard-layout`, plus custom actions) and which are on. They are on once the device [joins a group](../design.md#quick-actions), and off before. |
| `cbb action add NAME [-yes] -- PROGRAM [ARGS...]` | Adds a custom quick action on this device. The signed-in user's session agent runs `PROGRAM` (full path, exact arguments, no shell) and returns only its exit status; the program must exit within 15 s. `-yes` skips the confirmation prompt. |
| `cbb action disable NAME` | Disables quick action `NAME` on this device and removes polkit rights not needed by remaining enabled actions on Linux. |
| `cbb action enable NAME [-yes]` | Enables quick action `NAME` on this device (requires `sudo` on Linux for actions that write `/etc/polkit-1/rules.d/60-cbb.rules`). Prints what the action allows and asks for `yes` unless `-yes` is passed. `reboot` and `shutdown` wait 1 minute (`cancel-shutdown` aborts them). |
| `cbb action off [-on DEVICE \| -all]` | Disables all quick actions on this device, on `DEVICE` or on every device (`-all`). Only each device's own user can re-enable them. |
| `cbb action -on DEVICE NAME` | Runs quick action `NAME` on `DEVICE` (by name or device ID), where its user turned it on. |
| `cbb action remove NAME` | Removes custom quick action `NAME` on this device. |
| `cbb admin NAME` | On the main device (*root*): marks `NAME` (name or device ID) as an admin in the group's settings, needing only the main device's confirmation. A device with its keys in a file may be one; `cbb devices` shows where they are. With attestation required (`cbb keys proven`) only a proven key is an admin's. |
| `cbb admin -revoke NAME` | On the main device: takes the admin rights of `NAME` (name or device ID) back by removing the admin mark from the group's settings. The device stays in the group as a member. |
| `cbb admin -alone on\|off` | On the main device: whether the devices that admins add come in [without a question here](../bus-owner.md#the-locks-of-the-admins). Off by default. When it is on, the main device asks once for each admin: the yes to the first device that an admin adds is good for the next ones. The device of such an admin then opens the key of the whole group, so keep it as safe as the main one. After a move the new main device asks once for each admin again. An admin with its keys in a file is always asked about. |
| `cbb admin -ask NAME` | On the main device: has it ask about the next device that the admin `NAME` adds. Needs no key of the group. |
| `cbb admin` | On the main device: shows the admins, and about whose devices it asks. |
| `cbb config [max-copy\|max-copy-away SIZE]` | Shows or sets the maximum size of images and files this device sends or fetches: `max-copy` on the local network (default `100MiB`, range `1MiB` to `1GiB`) and `max-copy-away` over the internet (default `25MiB`, at most `max-copy`). Accepts `KiB`, `MiB`, `GiB` (and `KB`, `MB`, `GB`). |
| `cbb copy [-hidden]` | Sends standard input (up to 1 MiB of UTF-8) to the group and this device's clipboard. `-hidden` is for a password or the like: no screen shows the text, and it lives as long as the group's hidden texts, 60 s by default. With sync off or this device muted the copy stays here, and the command says so with exit code 0. A text over the limit of a sleeping device's mailbox is refused with exit code 1. |
| `cbb copy -type html -text TEXT FILE` | Sends `TEXT` with the formatting in `FILE` to the group and this device's clipboard. Images and other files go to one device (`cbb send`): `cbb copy FILE` and `cbb copy -image` refuse with exit code 1. |
| `cbb global` | Shows sync over the internet on this device: on or off, the group's server, and whether this device is connected to it. |
| `cbb global allow` | Lets the service reach the group's server at the address it has now, where the system limits the service (Linux with systemd, Windows). Run as root or an administrator; `cbb global` says when it is needed. |
| `cbb global off` | Turns sync over the internet off on this device. |
| `cbb global off -on DEVICE` | On an admin: turns sync over the internet off on `DEVICE` |
| `cbb global on [-yes]` | Turns sync over the internet on for this device, after a confirmation unless `-yes` is passed. |
| `cbb global server` | Shows the server where the group's devices meet over the internet. The secret path of one of your own is not shown, only that it has one. |
| `cbb global server [-yes] -\|LINK\|default` | On the main device: gives the group the server that `LINK` names ([A server of your own](../admin/server.md)), after a confirmation unless `-yes` is passed; every device follows. `-` reads the link from standard input, so that it is in no list of processes and no history of the shell. `default` goes back to the project's server. The new server is asked first, and nothing changes when it does not answer. |
| `cbb help [advanced\|all\|COMMAND]` | Prints the short command summary (also `-h`, `-help`, `--help`, and `cbb` alone, which exits with code 2); `advanced` adds the admins', internet-sync and remote-control commands, `all` lists every command a person types, `COMMAND` its entries. |
| `cbb install [options]` | Windows only: runs `packaging\windows\install.ps1` beside `cbb.exe` in an administrator terminal, forwarding installer options (for example `-Express`, `-Port N`, `-HomeCgnat on`). Use after `winget install` or `winget upgrade`. |
| `cbb invite [-for DURATION] [-o FILE \| -app FILE]` | On the main device, with [sync over the internet](../guide/over-the-internet.md) on: invites one device that is [on another network](../bus-joining.md#from-another-network). Writes the invitation into a new file that only you can read (`cbb.cbbinvite`, or the one of `-o`), and waits. Any device joins by it, as a plain member. Valid for `1h` by default, up to `24h` (`-for`). When a device comes, it shows the name, the kind and the fingerprint, and admits it after you type `yes`; a `no` ends the invitation. The file is deleted when the command ends, and `Ctrl+C` cancels the invitation. `-app FILE` writes the ID of the process into an existing regular file of a desktop app and ends; the app goes on with it over the service's socket. |
| `cbb keyboard [on [-layout us\|ru] [-rate N] [-pastes] \| off \| pair \| accept ADDRESS \| refuse ADDRESS \| forget ADDRESS \| type [TEXT]]` | Linux only (requires `cbb-helper` and BlueZ 5.50+ with Bluetooth 4.0+): turns this computer into a Bluetooth LE keyboard. With no arguments, shows current status. `on` registers the keyboard (`-layout` defaults to `us`; `-rate` sets 5 to 60 characters/s, default 20; `-pastes` routes incoming remote pastes to the Bluetooth keyboard). `pair` makes the keyboard discoverable for 2 minutes and, at a terminal, shows the device that asks to pair and asks whether to let it; one device pairs each time. `accept` and `refuse` answer for the device that asks, `forget` removes a paired device; with no arguments the status lists the paired devices and the one asking. `type` sends `TEXT` or standard input (up to 4,096 characters). `off` disables it. |
| `cbb keys [proven\|hardware]` | Shows whether the group requires attestation, or on the main device sets it ([Keys and attestation](../guide/keys.md#require-attestation)): `proven` (only attested hardware keys may be the main device or an admin) or `hardware` (any key in hardware, default). Cannot require attestation the main device's own key does not pass. Admins already in the group stay until their rights are taken back. |
| `cbb group-copy [-off] [NAME]` | On the main device: shows which phones and computers have the newest [copy of the group](../bus-owner.md#the-copy-of-the-group), which a move with the recovery key needs. With `NAME` (name or device ID) that device keeps a copy, as each does by default; with `-off` it keeps none and erases the one it has. |
| `cbb leave [-close \| -without-closing] [-yes]` | Leaves the group: deletes this device's keys and group files, disables remote paste and quick actions, and preserves other settings. The devices connected now learn it. `-yes` skips the confirmation prompt. The main device of a group with other devices closes the group instead, with `-close` or after a question that names them: the group ends for every device, and this one stays in it to tell those that were off. Run `cbb leave` again once they have all been on ([Closing the group](../bus-group.md#closing-the-group)). When the key for closing is gone from it for good, it asks whether to leave the group to the others, who do not hear of it: `-without-closing` ([When the key for closing is gone](../bus-group.md#when-the-key-for-closing-is-gone)). With `-close -yes` it ends with exit code `78` instead of asking. |
| `cbb mute -on DEVICE [-for DURATION]` | Mutes `DEVICE` (name or device ID, including this device) for `DURATION` (`1ms` to `720h`) or until `cbb unmute -on DEVICE` on any computer of the group. Copies from a muted device do not reach the group. |
| `cbb new [-yes \| -yubikey \| -app FILE] [-keys-in-file] [-sealed]` | Creates a new group with this computer as the main device (*root*), prints the recovery sheet and QR code once, and asks whether you kept them. When you did not, it asks whether to make the group without a kept recovery key; with no again there is no group. `-yubikey` puts the recovery key on the YubiKey plugged in here and asks for its PIN. `-yes` asks nothing, for scripts: whoever reads the output keeps the sheet. `-app FILE` is for desktop apps, which show the recovery key themselves: it writes the code of the group being made into an existing regular file. The keys of the group are in the TPM or Secure Enclave. A computer without either asks whether they may lie in a file, and makes no group without that consent; `-keys-in-file` gives it. With `-yes` or `-app` and without it nobody is asked, and it ends with exit code `79`. On a Mac with macOS 26 the [owner key is in the Secure Enclave](../bus-owner.md#an-owner-key-born-in-the-chip), which asks at the screen before each change of the group; `-sealed` keeps it on the disk, sealed, for a Mac where nobody is signed in. |
| `cbb pair [-app FILE]` | In a group, on the main device: adds a device. When an admin forwarded one, it first says who and asks about that one: no refuses it. Shows a QR code for the new device and takes the eight digits that a new device shows; then asks about the device by its name, and shows what it says it is and where its key is. The code is good for 5 minutes. On a network that is none of the group's it says that a new device there does not find this computer (`cbb network` changes that). The device joins as a plain member; `cbb admin` makes it an admin later. `-app FILE` writes the ID of the process into an existing regular file of a desktop app, which goes on with it over the service's socket; it does not ask about a forwarded device, as the apps cannot say who forwarded it. |
| `cbb pair [-app FILE]` | On an admin: takes the eight digits of a new device and [sends them to the main device](../bus-joining.md#an-admin-carries-the-code), where a person confirms it. Says when the main device has it, asks there, and how it ended. |
| `cbb pair [-app FILE]` | Outside a group: joins one. Says first that this device then allows the others everything: [remote paste](../design.md#remote-paste) with Enter and the consoles, the quick actions, and sync over the internet, which its user turns off with `cbb paste-receive off`, `cbb action off` and `cbb global off`. Shows this device's QR code and eight digits, for the main device to scan or take. After wrong digits Enter shows new ones. |
| `cbb pair -code` | The same with the code of the other device, read from the terminal or standard input, and none shown here. On the main device or an admin: the digits of the new device or the line of its QR code (`cbb://joiner?...`). Outside a group: the line of the main device's QR code (`cbb://pair?...`); it gives up when the main device does not answer for 5 minutes. |
| `cbb pair -invite FILE\|- [-yes] [-app FILE]` | Outside a group: joins [from another network](../bus-joining.md#from-another-network) with an invitation: its file, or with `-` its text on standard input, never as an argument, which other users see. Asks whether this device may reach the group over the internet (`-yes` agrees), shows the fingerprint of this device for whoever invited you, and waits until they answer or the invitation ends. `-app FILE` writes the ID of the process into an existing regular file of a desktop app, which goes on with it. |
| `cbb paste [-terminal [-lines] [-hidden]]` | Prints the text of this device's clipboard while it lives. With sync off that is the last text it has. `-terminal` strips C0 control characters (except tab and line feed), DEL, and C1 control characters, trims trailing line feeds, keeps only the first line unless `-lines` is passed, and refuses a hidden text unless `-hidden` is passed. |
| `cbb paste -o DIR` | Saves the files that other devices sent here into the existing folder `DIR`, or with none the images, HTML or files of the clipboard, and prints the top-level paths written. Saves images as `image.png`, `image.jpg`, or `image.gif`, and HTML as `clipboard.html`. Never overwrites existing files and sets non-executable permissions. |
| `cbb paste -on DEVICE [-type] [-enter] [-hidden]` | Sends standard input (up to 1 MiB) or this device's clipboard (when standard input is a terminal) into the focused app or tmux pane on `DEVICE` where remote paste is enabled. `-type` types key by key (up to 4 KiB), `-enter` presses Enter where allowed, and `-hidden` sends a hidden text (not logged, clipboard cleared afterward). |
| `cbb paste -on DEVICE [-enter] [-image] FILE...`, `cbb paste -on DEVICE [-enter] -copy` | Sends files or folders (`-image` sends one `.png`, `.jpg`, or `.jpeg` file as an image), or the images or files in this device's clipboard (`-copy`), to `DEVICE` alone and pastes them into its focused desktop app. |
| `cbb paste-receive [on [-enter] [-console] [-no-lock-check] \| off [-on DEVICE \| -all]]` | Shows or toggles remote paste on this device. `on` allows the group's devices to paste here; `-enter` allows pressing Enter, `-console` allows Linux text console and root's tmux, and `-no-lock-check` allows pasting on Linux/FreeBSD when logind does not report lock state (running screen lockers still block pastes); `-enter` and `-no-lock-check` are also written to the invoking user's `paste-consent.json` (under `sudo` as that user, and root's), which the session's agent, the tmux and console helpers and the Mac app require as well. `off -on DEVICE` or `off -all` disables remote paste on other devices. |
| `cbb recovery [-yes \| -yubikey \| -app FILE] [-keys-in-file] [-sealed] [-leave NAME]... [-again]... [-slot N]...`, `cbb recovery -destroy` | Makes this computer the main device (*root*) with the group's recovery key, when it is in the group and also when it is in none. It reads the recovery key (sheet text or QR text) from standard input without echo, or with `-yubikey` the PIN of the YubiKey that has it (requires `pcscd` on Linux and FreeBSD). Then it prints the devices of the group and asks whether to go on, shows a new recovery key once, or puts it on the YubiKey, and asks whether you kept it. It looks for a copy of the group on this computer and on the phones and computers of the group in the same local network: for a computer in no group one of them has to be on. Until the end nothing changes. Then it lists the devices again to check, and says when to destroy the used recovery key. It asks also whether the key [moved the group before](../bus-owner.md#when-the-new-host-is-lost-too) to a device that is lost now, and then for the recovery key of that move; `-again` says so instead, once for each such move, and with `-yes` those keys stand on the next lines. `-slot N` names the slot, such as `95`, on a YubiKey with several recovery keys: once for each key, in their order. `-destroy` erases a used recovery key from its YubiKey, or asks whether its sheet is destroyed; it refuses while the key is still needed. `-leave NAME` (repeatable, a name or device ID) names a device that does not stay in the group, such as the lost main device, which the list marks. `-yes` asks nothing, for scripts: whoever reads the output keeps the new recovery key. `-keys-in-file` is the consent of `cbb new`, with the same question and exit code, and `-sealed` is as there. `-app FILE` is for desktop apps, as at `cbb new`, and goes with neither `-yes`, `-yubikey` nor `-leave`. |
| `cbb remote [add [-appletv \| -roku -consent] [-name NAME] ADDRESS \| code \| cancel \| remove TV \| pastes TV on\|off \| type [-tv TV] [TEXT]]` | Controls TVs on the local network (requires `cbb-helper`). With no arguments, lists paired TVs. `add` pairs with an Android TV or Google TV at `ADDRESS` (ports 6466/6467), an Apple TV with `-appletv` (port 49153, requires Allow Access set to Everyone on the Same Network), or a Roku with `-roku -consent` (plain HTTP port 8060, requires Control by mobile apps enabled). `-name` sets a display name. `code` reads the TV's pairing code or PIN from standard input within 2 minutes; `cancel` aborts pairing. `pastes TV on\|off` routes remote pastes to that TV (one TV at a time). `type` sends `TEXT` or standard input (select TV with `-tv` when multiple exist). `remove` forgets a TV. Addresses over the internet are refused. |
| `cbb remove NAME...` | On the main device: removes each `NAME` (name or device ID) from the group, up to 8 at once. No other device has to be on. |
| `cbb rename NAME NEW-NAME` | On the main device: renames `NAME` (name or device ID) to `NEW-NAME` (1 to 64 characters) across the group. |
| `cbb send -on DEVICE FILE...` | Sends files and folders to `DEVICE`, up to its `max-copy`, and prints `Delivered to DEVICE.` once it has them all. On a terminal a line says how much is there meanwhile. Both devices have to be connected, on one network or over a server that takes files. Includes folders recursively, skips links and special files, and cleans names. A computer with a desktop saves them in `CBB` in its downloads folder; one without keeps them until somebody runs `cbb paste -o DIR` there. |
| `cbb status` | Prints version, available updates, this device's role, the group by the first digits of its main device's ID (others after a move), whether the group requires attestation, on the main device [where the owner key is](../bus-owner.md#an-owner-key-born-in-the-chip), sync and mute state, internet-sync state, media size limits, connectivity warnings, and the group's device table (OS, version, role, last seen, clock skew). |
| `cbb sync [on \| off [-for DURATION]]` | Shows or toggles clipboard sync on this device (`on` by default). `off` isolates this clipboard for `DURATION` (`1ms` to `720h`) or until `cbb sync on`; meanwhile nothing that is copied here leaves, also with `cbb copy`, and nothing of the group arrives. |
| `cbb sync -on DEVICE on\|off` | Sets clipboard sync on or off on connected device `DEVICE`. |
| `cbb ttl [COPY [HIDDEN]]` | Shows group-wide copy lifetimes, or on the main device sets them: ordinary copies `1m` to `1h` (default `5m`), hidden texts `5s` to `2m` (default `1m`). Use `-` to keep one value unchanged (for example `cbb ttl - 30s`). |
| `cbb ui` | Opens [the app in this terminal](../guide/apps.md#in-a-terminal), with keys instead of a mouse: the devices, files, adding and joining, settings. On every system but Windows. Run by root it asks for no confirmation; otherwise polkit asks. It needs a terminal of at least 80 columns and 24 lines to show everything without cuts, and ends with exit code 1 where standard input or output is none. The `cbb` for MIPS routers is built without it and says so. |
| `cbb unmute -on DEVICE` | Ends the mute on `DEVICE`. |
| `cbb update [-check \| -timer \| -auto [on\|off] \| -mirror [URL\|default] \| -installed-by get\|brew\|winget\|docker\|package]` | Checks for or installs the newest signed release on the `stable` channel (requires `sudo` or administrator except `-check`; rootless installs update as the owning user). Automatically rolls back if the updated service does not report healthy within 1 minute. `-check` checks without installing. `-timer` runs scheduled daily checks and logs to `update.log`. `-auto` shows (`on`, `off`, `unset`) or sets daily automatic updates. `-mirror` shows or sets an `https://` release mirror (`default` restores GitHub with `dl.cbb.tools` fallback). `-installed-by` records the installation method (run by installers; non-`get` installations print their package manager's update command instead of self-updating). |
| `cbb version` | Prints the `cbb` version, platform, build notes, and Rust core version and ABI (also `-version`, `--version`). |
| `cbb watch [-0]` | Streams incoming text copies from the group to standard output, terminated by a newline (or a NUL byte with `-0`). |

### Rarely needed

System service managers, desktop sessions, and installers normally run these commands. Run them by
hand only for debugging or custom setups.

| Command | What it does |
|---|---|
| `cbb agent` | Connects the desktop clipboard (macOS pasteboard, Windows clipboard, Linux Wayland or X11) to the service. Started automatically at desktop sign-in (`cbbw.exe agent` on Windows; `cbb-agent.service` or XDG autostart on Linux; LaunchAgent on macOS). Only one instance runs per session. |
| `cbb allow joined\|internet`, `cbb allow invitation\|server HOST` | Linux and Windows (root or an administrator): has the system allow the service [what it needs over the internet](../bus-group.md#when-the-server-changes), and after `joined` the quick actions too. The apps run it. Exit code 1 when a part of it did not work. `cbb allow -ask joined\|internet\|invitation\|server` changes nothing: it prints the words to run it with, or nothing when nothing is missing, and reads the invitation or the server's link from standard input. |
| `cbb confirm-key SID KEY`, `cbb confirm-key -remove SID` | Windows only (administrator): registers or removes a user's Windows Hello public key (RSA, at least 2048 bits) for confirming admin actions. Invoked automatically by `cbb` through UAC. |
| `cbb confirm-setup [USER]` | Linux and macOS (root): writes polkit action definitions on Linux (owned by `USER`, default `cbb`) or macOS authorization rights for interactive admin confirmation, and on Linux the quick actions' polkit rule for every preset, which the service runs only while each is on. Run by the installers. |
| `cbb network` | Marks the networks this computer is on as networks of its group: there the service announces itself and takes connections. On other networks it only looks for the other devices and connects to them. Needed where two computers are to meet on a network that is new to both, and after a router change (`cbb status` says that the other computers cannot find this one). |
| `cbb own-paste-consent [enter] [no-lock-check]` | Internal helper invoked by `cbb paste-receive` under `sudo` as the invoking user to write `paste-consent.json` in that user's config directory. |
| `cbb own-command NAME -- [COMMAND...]` | Internal helper invoked by `cbb action add` and `cbb action remove` under `sudo` as the invoking user to write or clear `own-actions.json` in that user's config directory. |
| `cbb paste-helper tmux\|console\|uinput` | Runs a remote paste target helper on Unix: `tmux` (started by `cbb`'s `tmux.conf`), `console` (Linux text console, run as root by `cbb-console.service`), or `uinput` (Linux: a virtual keyboard that presses only a remote paste's keys, run as root by `cbb-uinput.service`). |
| `cbb service [-name NAME] [-state DIR] [-socket PATH] [-user USER] [-port PORT] [-no-listen] [-no-mdns] [-peer HOST:PORT]...` | Runs the background service (normally started by systemd, launchd, rc.d, procd, or Windows Service Manager). `-name` sets the device name; `-state` and `-socket` override paths; `-user` drops privileges to `USER` after opening the mDNS sockets as root (FreeBSD rc.d); `-port` sets the port for the group's other devices (`0`: any free one); `-no-listen` opens none; `-no-mdns` neither announces this device nor looks for the others; `-peer` (repeatable) names the address of a device on the local network to connect to. |

## Without cbb-helper

Small devices installed without `cbb-helper` (`get.sh --no-helper`; see
[Small devices](../../member/README.md)) run the same `cbb` binary, paths, and service. Commands
that require `cbb-helper` report that the helper is missing: `cbb keyboard`, `cbb remote`,
and hardware attestations. Their install has no desktop agent either.

In addition to `cbb pair -code` and `cbb service` flags above, `cbb` provides commands for the ZX
Spectrum Next ([ZX Spectrum Next](../../member/README.md#zx-spectrum-next)):

| Command | What it does |
|---|---|
| `cbb next check-list FILE` | Verifies a signed `keys.json` + `zxnext.json` bundle against pinned release roots and outputs `CBBL` entries for `.cbb update`. |
| `cbb next copy [-hidden] LEN CRC32` | Reads `LEN` bytes in the Spectrum character set from standard input, verifies IEEE CRC-32, and copies the text to the group (`-hidden` for a hidden text). |
| `cbb next image [-mode auto\|lo\|hi] [-tape]` | Converts the latest PNG or JPEG clipboard image to ZX Spectrum Next Layer 2 format (`lo`: 320×256 256-color; `hi`: 640×256 16-color; `auto` chooses automatically). `-tape` plays the image as tape audio via `aplay`. |
| `cbb next link -to HOST:PORT [-port PORT] [-serve ESP-PORT:LOCAL-PORT] [-zone +HH:MM] [-join CODE] [-paste on\|on-enter\|off] [-log FILE] [-trace]` | Bridges `cbb` traffic over the Next's UART and ESP8266. `-to` names the computer to dial through local TCP `-port` (default `8769`); `-serve` exposes a local port via the ESP; `-zone` sets the UTC offset; `-join` joins with the six digits of a pairing window; `-paste` configures remote paste into the Next; `-log` writes logs to a file; `-trace` enables protocol trace output. |
| `cbb next paste [-max BYTES]` | Outputs the latest clipboard text in the Spectrum character set as a `CBB1` frame (truncated to `BYTES` when `-max` is given). |
| `cbb next speed BAUD BYTES`, `cbb next speed-in BAUD BYTES` | Runs UART baud-rate integrity tests (`115200` to `2000000` baud on Linux, up to 1 MiB) in each direction. |

## Installers

| Installer | Options |
|---|---|
| `get.sh` (Linux, OpenWrt, macOS, FreeBSD) | Downloads the platform archive, verifies `SHA256SUMS` and release signatures, and runs the archive's `install.sh`. `--server`, alone, installs or updates [a server of one's own](../admin/server.md) instead. Pass options after `sh -s --`: `--express` (add firewall rules without asking), `--no-firewall` (add no rules, print commands), `--port N` (member port, 1024–65535), `--home-cgnat on\|off` (treat `100.64.0.0/10` as local network), `--auto-update on\|off` (daily self-updates), `--no-helper` (Linux: omit `cbb-helper`), `--no-pair` (skip automatic pairing on devices without the helper), `--console` (Linux: enable console tmux and `cbb-console`), `--uinput` (Linux with helper: enable `cbb-uinput`), `--rootless` (Linux, run without `sudo`: install for the current user only). Set `CBB_VERSION=vX.Y.Z` to install a specific release. |
| Linux `install.sh` (`packaging/linux`) | Installs binaries, systemd units, desktop agent/tray entries, and firewall rules (ufw, firewalld, nftables, iptables; persists answer in `/etc/cbb/firewall.answer`). Options: `--console`, `--uinput`, `--port N`, `--home-cgnat on\|off`, `--auto-update on\|off`, `--express`, `--no-firewall`, `--no-helper`, `--no-pair`, `--rootless`. Without `cbb-helper`, starts `cbb pair` at the end when output is a terminal unless `--no-pair` or `CBB_PAIR=no` is set. `--rootless` runs `install-rootless.sh` without `sudo` (`--port`, `--home-cgnat`, `--auto-update`, `--no-helper`, `--no-pair`; installs under `~/.local/bin`, `~/.config/cbb`, `~/.local/state/cbb` with systemd user units and no firewall, `--console`, or `--uinput`). |
| Linux `uninstall.sh` (`/usr/local/share/cbb/`, `/opt/cbb/share/` on SteamOS, or `~/.local/share/cbb/` for rootless) | Removes binaries, services, update timer, and installer-managed firewall rules. `--purge` also deletes keys and state (`/var/lib/cbb`, or `~/.local/state/cbb`). |
| OpenWrt `install.sh` (`packaging/openwrt`) | Installs `/usr/bin/cbb`, the user and group `cbb`, `/etc/init.d/cbb`, `/etc/config/cbb`, NTP hook, and sysupgrade keep list; firewall rules are managed dynamically by procd/fw4. Options: `--port N`, `--auto-update on\|off` (via cron), `--no-helper` (accepted, no helper on OpenWrt), `--no-pair`, `--express`, `--no-firewall` (accepted, rules are service-managed). Starts `cbb pair` at the end when interactive unless `--no-pair` is set. |
| OpenWrt `uninstall.sh` (`/usr/share/cbb/`) | Stops the service (removing its dynamic firewall rules) and removes installed files and cron entry. `--purge` also deletes `/etc/cbb` (including keys). |
| FreeBSD `install.sh` (`packaging/freebsd`) | Installs `/usr/local/bin/cbb`, the user and group `cbb`, the rc.d script `cbb`, enabled in `rc.conf`, and pf anchor or ipfw rule set 17 (plus OPNsense plugin hook `cbb.inc` on OPNsense). Options: `--port N`, `--home-cgnat on\|off`, `--auto-update on\|off` (via cron), `--express`, `--no-firewall`. |
| FreeBSD `uninstall.sh` (`/usr/local/share/cbb/`) | Removes binaries, the rc.d script, `rc.conf` entries, cron entry, and installer-managed firewall rules. `--purge` also deletes `/var/db/cbb`. |
| macOS `install.sh` (`packaging/macos` or `$(brew --prefix)/opt/cbb/share/cbb`) | Creates the user and group `_cbb`, installs the LaunchDaemon of the service, the LaunchAgent, and application firewall entry. Options: `--in-place` (Homebrew: run agent and CLI from their existing path while keeping a root-owned service binary under `/Library/Application Support/cbb/bin`), `--port N`, `--home-cgnat on\|off`, `--auto-update on\|off` (ignored with `--in-place`), `--express`, `--no-firewall`. |
| macOS `uninstall.sh` (`/usr/local/share/cbb/`) | Removes the LaunchDaemon, LaunchAgent, authorization rights, firewall entry, and installed binaries (run before `brew uninstall`). `--purge` also deletes `/Library/Application Support/cbb`. |
| `install.sh` of the server (`packaging/mailbox`; Linux, macOS, FreeBSD, OpenWrt) | What `get.sh --server` runs. Installs `cbb-mailbox` in `/usr/local/bin` (OpenWrt: `/usr/bin`), its user (`cbb-mailbox`; macOS: `_cbb-mailbox`), and its service: the systemd unit `cbb-mailbox`, the LaunchDaemon `tools.cbb.mailbox`, the rc.d script `cbb_mailbox`, or the procd script `cbb-mailbox`, whose data opens the port from `wan`. No options. Fails when the server does not run after it. |
| `uninstall.sh` of the server (`/usr/local/share/cbb-mailbox/`; OpenWrt: `/usr/share/cbb-mailbox/`) | Removes the program and its service. `--purge` also deletes its key, its link, its settings, and its user (on OpenWrt the user stays). |
| Windows `get.ps1` and `install.ps1` (`packaging/windows`) | `get.ps1` reads options from environment variables (`CBB_PORT`, `CBB_HOME_CGNAT`, `CBB_FIREWALL`, `CBB_AUTO_UPDATE`, `CBB_VERSION`, `CBB_ATTESTATION`, `CBB_VERIFY`, `CBB_ERROR_DETAILS`). `install.ps1` accepts `-Port N`, `-HomeCgnat on\|off`, `-AutoUpdate on\|off`, `-Express`, `-NoFirewall`, `-Details`, and `-Bin PATH`. Always installs the outbound home-only firewall rule. |
| Windows `uninstall.ps1` (`$env:ProgramFiles\cbb`, or Settings, Apps) | Removes the service, agent, tray app, scheduled update task, PATH entry, and firewall rules. `-Purge` also deletes `ProgramData\cbb` and the local `cbb` group; `-Details` prints full error details on failure. |

## Environment variables

All `CBB_*` environment variables and settings files are documented in
[Settings and environment variables](config.md).
