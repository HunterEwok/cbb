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
| `cbb service`, `cbb-forward`, `cbb-relay`, `cbb-push` | Never in user output (always in logs) | `CBB_DEBUG=1` in the service environment adds WireGuard tunnel messages, peer closes/resets, and periodic server counts | Service log |
| iPhone app | Debug builds | Settings: tap the version seven times to reveal **Show error details**; launch argument `-ShowErrorDetails YES\|NO` | App log |
| Android app | Debug builds | Settings: tap the version seven times to reveal **Show error details**; in debug builds, launch extra `--ez ShowErrorDetails true\|false` | App log |
| Aurora OS and Sailfish OS app | Release off | Settings: tap the version seven times to reveal **Show error details** | App log |
| HarmonyOS app | Release off | Settings: tap the version seven times to reveal **Show error details** | App log |
| Watch apps (Apple Watch, Wear OS, HarmonyOS watch) | Follows paired phone | Follows the paired phone's **Show error details** switch | Paired phone's app log |
| Mac app | Debug builds | Settings: **Show error details** (also `-ShowErrorDetails YES\|NO` or `defaults write tools.cbb.mac ShowErrorDetails -bool YES`); passes `CBB_DEBUG` to `cbb` commands it runs | Service log |
| Tray app (Linux and Windows) | Debug builds | Settings: tap the version seven times to reveal **Show error details**; passes `CBB_DEBUG` to `cbb` commands it runs | Standard error |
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

When a device refuses an admin's command (a paste, a quick action, sync on or off, mute, a hub
command), it answers with a word of this catalogue
([protocol](../protocol.md), section 15). Every app and `cbb` show the advice for the word in
the user's language, naming the device; the device's own reason goes to the log, and under the
message only with details on. The words live in `core/src/wire.rs` (`why`); the apps keep their
texts in `apps/l10n` (`refused_*`), `cbb` in `member/src/cli.rs` (`refusal`). Through the app
API a refused `command.send` answers `RefusedByTarget` with `why`, and a refused hub command is
the error `command/<word>` ([the app API](../api.md)).

| Word | Meaning | What to do |
|---|---|---|
| `paste_off` | Remote paste is off on the device. | On it: Settings, Advanced, **Paste from other devices**, or `cbb paste-receive on`. |
| `enter_off` | The paste has Enter or line breaks, which the device does not take. | Send one line, or on it allow Enter (`cbb paste-receive on -enter`). |
| `console_off` | Only a text console is open, and pasting into consoles is off. | On it: `cbb paste-receive on -console`. |
| `app_closed` | No app that pastes runs on the device (on a Mac, also one not allowed in Accessibility). | Open the CBB app there; on a Mac, allow it in System Settings, Privacy & Security, Accessibility. |
| `no_target` | No one is signed in, or nothing that pastes runs. | Sign in there, or start CBB. |
| `locked` | The device is locked, or no one is at it. | Unlock it and try again. |
| `busy` | The device did not answer in time. | Try again. |
| `too_many` | Too many commands at once. | Wait a moment and try again. |
| `secrets_stopped` | Secrets are paused in the group until the main device decides. | The main device decides the conflict. |
| `copy_missing` | The images or files of a paste did not reach the device. | Try again. |
| `action_off` | The quick action is off on the device. | Its user turns it on with `sudo cbb action enable`. |
| `action_missing` | The device has no such quick action. | Pick another. |
| `action_not_for_you` | The device runs the action only for other devices. | Send it from another device. |
| `action_key_in_file` | The device runs the action only for devices whose keys are in hardware. | Send it from such a device. |
| `hub_off` | The computer may not be made a hub: sync over the internet is off there, and its user did not allow it. | On it: turn on Over the internet, or Settings, Advanced, **Can be made a hub** (`sudo cbb global hub allow on`). |
| `not_a_hub` | The computer is no hub of the records yet. | The main device makes it a hub first. |
| `no_command` | The device does not have this command (an older version, or a phone). | Update it, or send the command to a computer. |

A refusal its user can lift (`paste_off`, `enter_off`, `console_off`, `app_closed`, `hub_off`,
`action_off`, `action_key_in_file`) stays on the refusing computer for an hour as a notice
([apps](../apps.md#refused-commands)); every other one tells only the sender.

### Exit codes

`cbb` uses the following process exit codes:

| Exit code | Meaning |
|---|---|
| `0` | Command succeeded. |
| `1` | Command failed or user declined a confirmation prompt. |
| `2` | Invalid command, missing or invalid flag, or usage error (prints usage to standard error). |
| `75` | Interactive admin confirmation prompt (polkit, Touch ID, or Windows Hello) was cancelled. |
| `77` | Interactive admin confirmation is unavailable for this user; rerun with `sudo` or as administrator. |
| `130` | `cbb invite` was cancelled by `SIGINT` or `SIGTERM` (and its invitation file was deleted). |

## Reporting a problem

Enable error details, rerun the failing command or action, and include:

1. The full user message and `details:` lines.
2. The `cbb version` output (or the app version from Settings).
3. The relevant section of the service or app log around the failure time, with any private device
   names or IP addresses removed.

For suspected security vulnerabilities, follow [SECURITY.md](../../SECURITY.md) instead of opening
a public issue.
