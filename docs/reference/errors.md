<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Error messages and details

For users, administrators, and bug reporters checking how Connect Beyond Borders displays errors,
exit codes, and diagnostic details across every component. For solutions to common problems, see
[Troubleshooting](../guide/troubleshooting.md).

Every component reports errors in two layers:

- **User message**: A short, plain-language summary of what failed.
- **Details**: The chain of underlying errors, their types, and system error codes.

Release builds show only the user message by default; debug builds show both. Each component has a
switch to display details in a release build, and service and app logs always record the full
details.

## The switch on each part

| Part | Details shown by default | Switch to show or hide details | Where full details are always logged |
|---|---|---|---|
| `cbb` CLI | Debug builds (`cfg!(debug_assertions)`) | `-debug` before the command, or `CBB_DEBUG=1` (`true`, `yes`) to show / `CBB_DEBUG=0` (`false`, `no`) to hide (PowerShell: `$env:CBB_DEBUG = "1"`) | Service log ([Devices, ports and files](devices.md#files-and-logs)) |
| `cbb service` | Never in user output (always in logs) | `CBB_DEBUG=1` in the service environment adds every step of the bus | Service log |
| iPhone app | Debug builds | Settings: tap the version seven times to reveal **Show error details**; launch argument `-ShowErrorDetails YES\|NO` | App log |
| Android app | Debug builds | Settings: tap the version seven times to reveal **Show error details**; in debug builds, launch extra `--ez ShowErrorDetails true\|false` | App log |
| Aurora OS and Sailfish OS app | Release off | Settings: tap the version seven times to reveal **Show error details** | App log |
| HarmonyOS app | Release off | Settings: tap the version seven times to reveal **Show error details** | App log |
| Watch apps (Apple Watch, Wear OS, HarmonyOS watch) | Follows paired phone | Follows the paired phone's **Show error details** switch | Paired phone's app log |
| Mac app | Debug builds | Settings: **Show error details** (also `-ShowErrorDetails YES\|NO` or `defaults write tools.cbb.mac ShowErrorDetails -bool YES`); passes `CBB_DEBUG` to `cbb` commands it runs | Service log |
| Windows app | Debug builds | Settings: click the version seven times to reveal **Show error details** | `%LOCALAPPDATA%\cbb\app\log.txt` |
| Linux app | Debug builds | Settings: click the version seven times to reveal **Show error details**; until it is set, `CBB_DEBUG=1` and `=0` decide | `~/.local/state/cbb/app.log` |
| `cbb ui` | Debug builds | Settings: press Enter seven times on the version to reveal **Show error details**; until it is set, `-debug` and `CBB_DEBUG` decide | `~/.local/state/cbb/ui.log`, under `sudo` in root's home |
| POSIX installers (`get.sh`, `install.sh`, `uninstall.sh`) | Off | `CBB_ERROR_DETAILS=1` prints every command as it runs (`set -x`); otherwise failures print only the exit status | Standard error |
| Windows installers (`get.ps1`, `install.ps1`, `uninstall.ps1`) | Off | `-Details` switch or `CBB_ERROR_DETAILS=1` prints the full PowerShell error record and stack trace | Console output |
| `.cbb` on ZX Spectrum Next | Off | `.cbb -d` | `cbb` log on the attached Raspberry Pi |

All environment variables are listed in [Settings and environment variables](config.md).

## What a message looks like

`cbb` prints errors to standard error prefixed with `cbb:`. When details are enabled, the
underlying cause chain follows under `  details:`:

```text
cbb: cannot reach the CBB service at /run/cbb/control.sock; is it running (systemctl status cbb)?
  details: No such file or directory (os error 2) (std::io::error::Error: Os { code: 2, kind: NotFound, message: "No such file or directory" })
```

Apps display the user message, with the detail text below it when **Show error details** is on.

### Refused commands

When a device refuses a command of another one (a paste, a quick action, sync on or off, mute), it
answers with a word of this catalogue ([Commands](../bus-group.md#commands)). Every app and `cbb` show the advice for the word in
the user's language, naming the device; the device's own reason goes to the log, and under the
message only with details on. The words live in `core/src/refusal.rs`; the apps keep their
texts in `apps/l10n` (`refused_*`), `cbb` in `member/src/cli.rs` (`refusal`). Through the app
API a refusal is the error `command/<word>` ([the app API](../api.md)).

| Word | Meaning | What to do |
|---|---|---|
| `paste_off` | Remote paste is off on the device. | On it: Settings, Advanced, **Paste from other devices**, or `cbb paste-receive on`. |
| `enter_off` | The paste has Enter or line breaks, which the device does not take. | Send one line, or on it allow Enter (`cbb paste-receive on -enter`). |
| `console_off` | Only a text console is open, and pasting into consoles is off. | On it: `cbb paste-receive on -console`. |
| `app_closed` | No app that pastes runs on the device (on a Mac, also one not allowed in Accessibility). | Open the CBB app there; on a Mac, allow it in System Settings, Privacy & Security, Accessibility. |
| `no_target` | No one is signed in, or nothing that pastes runs. | Sign in there, or start CBB. |
| `paste_asked` | A desktop of GNOME or KDE asks its user, in a dialog, to allow remote paste. | Allow it there, then paste again. |
| `paste_declined` | The user of that desktop declined in the dialog. It asks again after they sign in again. | Sign out there and sign in, then paste again. |
| `no_field` | What has the focus took no paste, and CBB could not type the text there instead, or no window has the focus. | Click in a text field there. |
| `admin_window` | The window in front runs as administrator, and Windows lets CBB send no keys to it. | Choose another window there. |
| `locked` | The device is locked, or no one is at it. | Unlock it and try again. |
| `busy` | The device did not answer in time. | Try again. |
| `too_many` | Too many commands at once. | Wait a moment and try again. |
| `copy_missing` | The images or files of a paste did not reach the device. | Try again. |
| `action_off` | The quick action is off on the device. | Its user turns it on with `sudo cbb action enable`. |
| `action_missing` | The device has no such quick action. | Pick another. |
| `action_not_for_you` | The device runs the action only for other devices. | Send it from another device. |
| `action_key_in_file` | The device runs the action only for devices whose keys are in hardware. | Send it from such a device. |
| `sync_off` | The exchange is off on the device, so it takes no files. | Turn sync on there. |
| `no_files` | The device saves no files that others send, such as a phone. | Pick a computer. |
| `too_large` | The files are over the limit of the device. | Send less, or raise its `cbb config max-copy`. |
| `no_room` | The disk of the device has no room for the files. | Free some space there. |
| `no_user` | Nobody is signed in on the device, and what was asked runs for its user. | Sign in there. |
| `late` | The command came more than 10 seconds after it was sent, so the device did nothing. | Send it again. |
| `no_command` | The device does not have this command (an older version, or a phone). | Update it, or send the command to a computer. |
| `no_answer` | No answer came. The sender's own word: the device may have done it. | Look at the device before you try again. |

A refusal its user can lift (`paste_off`, `enter_off`, `console_off`, `app_closed`,
`action_off`, `action_key_in_file`) stays on the refusing computer for an hour as a notice
([apps](../apps.md#refused-commands)); every other one tells only the sender.

### What does not go

| Code | Meaning | What to do |
|---|---|---|
| `clip/over_limit` | A device sleeps, and its mailbox takes no text of this length: 64 KB on the project's server. The devices that are connected have it. | Open CBB on that device, or use [a server of your own](../admin/server.md). |
| `clip/no_files` | Files for a device that is reached only over a server with a limit. | Put both on one network, or use [a server of your own](../admin/server.md). |

### Adding a device on an admin

An admin [sends the code of a new device to the main device](../bus-joining.md#an-admin-carries-the-code). These codes
say how that ended.

| Code | Meaning | What to do |
|---|---|---|
| `rights/asks` | The main device asks about each device that this admin adds already. | Nothing to do. |
| `rights/not_admin` | The main device does not have this one as an admin. | Make it an admin on the main device, or add the device there. |
| `join/carrying` | This admin already sends a code. | Finish that one, or close it. |
| `join/main_busy` | The main device is adding another device. | Finish that one there, then try again. |
| `join/main_refused` | The person at the main device said no. | Nothing; ask that person. |
| `join/main_late` | The device did not join in the 5 minutes that a code is good for. No reason is given for the network. | Put the new device and the main one on one local network, and begin again. |
| `join/main_away` | The main device was not reached in that time. | Turn it on, or open CBB on it, and begin again. |
| `join/main_not_saved` | The main device could not save the request. | Check its disk, then begin again. |
| `join/main_ended` | It was closed on the main device without an answer. | Begin again. |
| `join/main_old` | The main device's CBB does not know such a code. | Update it. |
| `join/main_restarted` | The main device started again and does not remember the code. | Look on the main device whether the new one is there. |
| `join/main_failed` | The main device failed; the details name its reason. | Look at its log. |
| `join/request_over` | On the main device: the question is over. | Begin again on the admin. |
| `join/watch` | This is the code of a watch, which only the iPhone it is paired with can add. | Open CBB on that iPhone and add the watch there. |
| `join/watch_main` | The iPhone that the watch is paired with is not the main device. | Make that iPhone the main device, then add the watch. |

### Joining from another network

An [invitation](../bus-joining.md#from-another-network) ends with one of these codes. A server that does not answer is no
end of an invitation: the codes `server/...` say what is wrong with it.

| Code | Meaning | What to do |
|---|---|---|
| `away/off` | Sync over the internet is off on the main device. | Turn it on there, then invite. |
| `away/not_yet` | The main device has not reached the group's server yet. | Try again in a moment; `cbb global` says how it stands. |
| `away/consent` | Nobody agreed that this device goes over the internet. | Agree, or use `-yes`. |
| `join/not_invite` | The text is no invitation, or a part of it is missing. | Copy all of it, or send the file. |
| `join/invite_late` | Its time is over by the clock of this device. | Ask for a new one; check the clock. |
| `join/invite_over` | The server has no door for it any more: it was cancelled, or the main device started again. | Ask for a new one. |
| `join/invite_used` | Another device came with it first. | Tell the person who invited you: somebody else may have read it. |
| `join/invite_refused` | On the main device: you said no. | Make a new one for the device that you meant. |
| `join/invite_ended` | On the main device: the group has another server now, or none. | Make a new one. |
| `server/certificate` | An Apple Watch does not take the certificate that the group's server made itself. | Put [a web site with a certificate of a public CA](../admin/server.md#behind-a-web-server) in front of the server, or sync near the iPhone. |
| `server/old_http` | The web server at the server's address speaks no HTTP/2. | On a server of your own, [turn it on](../admin/server.md#behind-a-web-server) in the web server in front of it. |
| `server/full`, `share/full`, `mailbox/full`, `mailbox/busy` | The server has no room, or your network has used its share. | Try again later, or use [a server of your own](../admin/server.md). |

### Exit codes

`cbb` uses the following process exit codes:

| Exit code | Meaning |
|---|---|
| `0` | Command succeeded. |
| `1` | Command failed or user declined a confirmation prompt. |
| `2` | Invalid command, missing or invalid flag, or usage error (prints usage to standard error). `-h` is no error: it prints the usage to standard output and ends with `0`. |
| `75` | Interactive admin confirmation prompt (polkit, Touch ID, the Mac's security chip, or Windows Hello) was cancelled. |
| `77` | Interactive admin confirmation is unavailable for this user; rerun with `sudo` or as administrator. |
| `78` | `cbb leave -close -yes` on a main device that does not have the key for closing the group any more. |
| `79` | `cbb new -yes` or `-app` on a computer that keeps no keys in hardware, without `-keys-in-file`. |
| `130` | `cbb invite` was cancelled by `Ctrl+C`, `SIGTERM` or `SIGHUP`: the invitation is over and its file is deleted. |
| `141` | The program that read the output has closed it, as `cbb … \| head` does. |

## Reporting a problem

Enable error details, rerun the failing command or action, and include:

1. The full user message and `details:` lines.
2. The `cbb version` output (or the app version from Settings).
3. The relevant section of the service or app log around the failure time, with any private device
   names or IP addresses removed.

For suspected security vulnerabilities, follow [SECURITY.md](../../SECURITY.md) instead of opening
a public issue.
