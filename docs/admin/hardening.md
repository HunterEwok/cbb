<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Hardening

For administrators who want to make a group harder to attack beyond the default settings. Items are
ordered by what they protect most, with trade-offs noted for each. For the security analysis behind
each defence, see [Threat model](../threat-model.md).

The defaults are for a household whose devices all belong to one person: every connection uses mutual TLS 1.3
under your group's keys, every copy is sealed end to end, and the background service runs unprivileged in a sandbox.
A device that joins allows the others everything: remote paste with Enter and the text consoles, the quick
actions, and sync over the internet. Where that is too much, turn it off there, as below.

## Protect the group's keys

1. **Keep the main device on a phone with security hardware.** An iPhone (Secure Enclave), Android
   phone (StrongBox or TEE Keystore), Aurora OS 5 phone (OP-TEE with admin PIN), or HarmonyOS phone
   (HUKS) keeps the main key in hardware that requires your face, fingerprint, passcode, or admin
   PIN before each admin signature. A computer acting as the main device (`cbb new`) stores its key
   in a TPM 2.0 or Mac Secure Enclave when available (or in a file otherwise), which still relies on
   operating-system prompts or root privileges rather than biometric approval on a separate device.
2. **Store the recovery key offline and keep a second device in the group.** Only the group's
   **recovery key** (the printed recovery sheet or a YubiKey) can move the group to a new main
   device if your main device is lost, and moving the group requires at least one remaining device
   in the group ([Upgrades and backups](upgrade-and-backup.md)). Keep the recovery key offline and
   away from your devices.
3. **Prefer attested hardware keys (`proven`).** Check the device list in the apps and the `KEYS`
   column of `cbb status`, which prints `proven hardware`, `hardware`, `in a file`, or
   `in a file, rootless` ([Keys and attestation](../guide/keys.md)). Android phones with a locked
   bootloader and verified OS, and Linux or Windows PCs with a discrete TPM 2.0 holding an on-chip
   Endorsement Key certificate, reach `proven hardware`. If your main device and admins all reach
   `proven hardware`, require attestation with `sudo cbb keys proven` on the main computer
   (or **Settings > Advanced settings > Group > Require attestation** in the app).
4. **Encrypt every disk.** Enable LUKS (Linux), FileVault (macOS), BitLocker (Windows), or an
   encrypted volume on a NAS. A key stored in a file is safe only as long as the disk stays
   encrypted.

## Lock down individual devices

- **Admit only devices you control.** Every reading device in the group decrypts every copy sealed
  to it. Remove a device before giving it away or retiring it (`sudo cbb remove NAME`, or **Remove**
  in the app), and remove a lost device immediately
  ([If a device is lost or stolen](../guide/lost-device.md)).
- **Limit the `cbb` group.** On Linux, FreeBSD, and Windows, members of the local `cbb` group—and
  on macOS, members of `_cbb`—can read and send clipboard copies through the control socket. Add
  only the accounts that use that computer's desktop.
- **Keep the service sandbox intact.** On Linux, `cbb.service` runs as user `cbb` with
  `NoNewPrivileges=yes`, `ProtectSystem=strict`, `MemorySwapMax=0`, no capabilities, and restricted
  address families and system calls. Do not add systemd drop-ins that loosen these settings.
- **Let only CBB's programs drive the service on Linux.** See [Label CBB's programs](#label-cbbs-programs-on-linux).
- **Avoid rootless Linux installs where system installs are possible.** A rootless install
  (`install.sh --rootless`) runs under your user account, so any program you run can copy its key
  files. Use the standard system install whenever you have `sudo`.
- **Pause syncing or mute untrusted clipboards.** Turn **Sync** off (`cbb sync off`) on a computer
  whose desktop clipboard should stay local while remaining connected. Nothing copied there leaves,
  also not with `cbb copy`. To prevent a device from sending copies to the group at all, mute it
  from any computer of the group (`sudo cbb mute -on DEVICE`).
- **Hide passwords and shorten their lifetime.** What a password manager marks is skipped
  automatically, and a text sent with `cbb copy -hidden` is shown on no screen and clears when it
  expires (60 seconds by default). To shorten that, down to 5 seconds, run for example
  `sudo cbb ttl - 15s` on the main device ([Command reference](../reference/cli.md)).

## Label CBB's programs on Linux

On a system with AppArmor or SELinux's targeted policy, the service can tell CBB's programs from the other
programs of a user by the label that the system gives them. Others then get no app API, no remote pastes
and no quick actions. The `cbb` command and the CBB app work as before.

The installer puts the profiles in place and only observes. Look for a few days at what the service
would refuse, and then turn the check on:

```sh
journalctl -u cbb | grep label
sudo sh /usr/local/share/cbb/labels.sh enforce
```

`labels.sh status` names the system and the mode. `labels.sh observe` goes back to the log alone, and
`labels.sh off` takes the profiles away, also for later updates. A mode that the system does not take leaves the one of
before, and `labels.sh` says so. Each closes the window of the app and starts it again in
the tray.

- **What `cbb` may no longer do.** It still reads and writes every file the user may. Under AppArmor in `enforce`
  it loads libraries only from the system's folders, and under a tool that forbids new rights
  (`NoNewPrivileges=yes` in a unit) it starts no other program. Under
  SELinux, in `observe` too, your own actions start programs from a USB disk or a network folder only through a shell: `sh -c /media/disk/tool`.
  Under AppArmor your own rules go into `/etc/apparmor.d/local/cbb`, for the app into
  `/etc/apparmor.d/local/cbb-desktop` and for the service into `/etc/apparmor.d/local/cbb-service`.
- **Keep programs from taking the label under AppArmor.** Ubuntu 25.04 and newer set this; Debian and
  Ubuntu 24.04 do not. It holds for the whole system, and a container tool such as LXD may stop working with it:

  ```sh
  echo 'kernel.apparmor_restrict_unprivileged_unconfined = 1' | sudo tee /etc/sysctl.d/60-cbb-labels.conf
  sudo sysctl --system
  ```

- **Keep programs from debugging others.** AppArmor does not stop a program without a profile from
  debugging `cbb`, also one that it started itself. `kernel.yama.ptrace_scope = 2` leaves debugging to root. Where programs
  may open user namespaces, as on Debian, they can still debug inside their own.
- **Know what it needs.** AppArmor says the label to the service from Linux 6.17 on, and on Ubuntu before
  that. With Debian 13's own kernel the service logs that it cannot tell, and the `cbb` group decides. SELinux
  needs its tools in version 3.6 or newer: Fedora 40, RHEL 9.4 or newer. Users in a confined SELinux domain
  (`staff_u`, `user_u`) get no label, so leave such a computer in `observe`.

The label does not replace the limits above: a script that runs the real `cbb` passes
([threat model](../threat-model.md), "Residual risks").

## Restrict remote paste and quick actions

Both features are on from the moment a device joins, wherever its keys are. Only the device's own user
turns them on again after they were turned off.

- Turn off what you do not use, right after the device joined: `sudo cbb paste-receive off` and
  `sudo cbb action off` for all of it, or `sudo cbb action disable NAME` for one action. Whoever may send
  commands to a device runs every action that is on there, `reboot` and `shutdown` too.
- To keep remote paste without Enter and the consoles, run `sudo cbb paste-receive on` with no
  flags: text with a line break is then never pasted into a terminal or text console.
- Audit local logs when needed: every device logs who sent each paste or quick action (never secret
  text). To disable both features across every device in the group immediately from an admin, run
  `sudo cbb paste-receive off -all` and `sudo cbb action off -all`; only each device's own user can
  turn them back on locally.

## Restrict network exposure

- **Keep inbound firewall rules limited to the local network.** The installers allow TCP 8764 (or
  your custom member port) and UDP 5353 from private address ranges only
  ([Installing: the firewall](../guide/install.md#the-firewall)).
- **Set `CBB_INTERFACES` on computers with multiple networks.** Restrict mDNS and the member port
  to trusted LAN interfaces in `cbb.env`—or `list zone` on OpenWrt—so guest, IoT, and WAN
  interfaces are excluded ([Routers and FreeBSD](routers.md),
  [Settings and environment variables](../reference/config.md)).
- **Turn syncing over the internet off where it is not needed.** Run `sudo cbb global off` on devices
  that never leave the local network, so they stay confined to it. On an
  admin, run `sudo cbb global off -on NAME` to disable it remotely on a lost device.
- **Keep a server of your own apart.** `cbb-mailbox` is a program with a user of its own and none of the group's keys.
  Its port faces the internet, so a machine that keeps nothing else is the best place for it
  ([A server of your own](server.md)). After a device was lost, give the server another path, so that
  the device cannot use its room.

## Keep software verified and current

- **Turn automatic updates on.** Run `sudo cbb update -auto on` on computers installed with
  `get.sh` or `get.ps1` so security fixes reach each computer within a day. `cbb status` marks any
  device running an older release than the newest known to the group with `(old)`.
- **Require build provenance attestations.** `get.sh`, `get.ps1`, and `cbb update` verify every
  release against the project's built-in release root keys and refuse unsigned releases by default.
  Set `CBB_ATTESTATION=require` before running `get.sh` or `get.ps1` (with an authenticated `gh`
  CLI) to also refuse any archive whose GitHub build provenance attestation does not verify
  ([Checking a download](../guide/install.md#checking-a-download)).
- **Watch security advisories.** Security fixes ship in the latest release and are announced in the
  [changelog](../../CHANGELOG.md) and GitHub Security Advisories. To report a vulnerability, follow
  [SECURITY.md](../../SECURITY.md).
