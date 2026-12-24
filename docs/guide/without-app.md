<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Without the app

For anyone who wants to create and manage a Connect Beyond Borders group using computers only,
without a phone app. On this page, you create a group on one computer, add more computers on your
local network, and set up a second admin.

![A Linux computer holds the group and adds the Mac and Windows by eight digits](../images/without-app.svg)

A computer that creates a group becomes its **main device** (called *root* in command-line tools). A [rootless Linux install](install.md#without-sudo-rootless) can never be the main
device or an admin, and a Docker container requires `CBB_KEYS_IN_FILE=yes` in its environment
before holding group keys.

## 1. Create the group on a computer

Pick a computer that is on regularly (Linux, macOS, Windows, or FreeBSD) and
[install Connect Beyond Borders](install.md).

1. Run on that computer (omit `sudo` in an administrator terminal on Windows, or click **Create a
   group** in the Mac app or tray app):

   ```sh
   sudo cbb new
   ```

2. Save the **recovery sheet** shown on screen—four lines of letters and digits plus a QR code.
   Print or write it down and store it separately from your devices.

**Result:** This computer becomes the group's main device. On a Mac with Apple silicon or a T2
chip, or a Linux or Windows PC with a TPM 2.0, its keys live in security hardware; otherwise they
live in protected files, which `cbb new` warns about (see [Keys and attestation](keys.md)).
Nothing keeps a copy of the recovery sheet—it is the only way to move the group if this computer
is lost.

## 2. Add computers on the local network

Install Connect Beyond Borders on each additional computer on the same local network, then add it:

1. On the new computer, show its digits:
   - **Terminal:** Run `sudo cbb pair` (omit `sudo` in an administrator terminal on Windows).
   - **Desktop app:** Open **CBB** and choose **Join a group**.

   **Result:** The new computer shows a QR code and eight digits, which are good for 5 minutes.

2. On the main device, type them:
   - **Terminal:** Run `sudo cbb pair` and type the eight digits.
   - **Desktop app:** Click **+**, choose **Add a device** and type the eight digits.

3. The main device asks about the new computer by its name. Confirm it.

If the digits were wrong, both computers say so. Show new ones on the new computer (Enter in the
terminal, **Show new digits** in the desktop app) and type those.

**Result:** Both computers confirm the join, and your clipboards sync automatically. Copy text on
one computer and paste it on the other to verify (see
[Quick start: copy on one, paste on another](quickstart.md#4-copy-on-one-paste-on-another)).

## 3. Add a second admin and keep your recovery sheet safe

Promote a second computer to **admin** so you can still add and remove devices when the main
device is offline. Note that a computer can be promoted to admin only if it paired directly with
the main device.

1. Find the computer's name or device ID with `cbb status`.
2. On the main device, promote the computer:
   ```sh
   sudo cbb admin NAME
   ```

   Only a computer whose keys live in a TPM 2.0 or Secure Enclave can be an admin; one whose keys
   live in files can still be a hub ([Keys and attestation](keys.md#admins-and-attestation)).

**Result:** `cbb status` lists the second computer as an admin, and it can run `sudo cbb pair` and
`sudo cbb remove NAME` for ordinary members.

If the main device is ever lost or broken, move the group to another computer in the group using
your recovery sheet:

```sh
sudo cbb recovery -leave LOST-DEVICE
```

Then type the recovery key from the sheet when prompted (or pass `-yubikey` if you sealed it on a
YubiKey). See [If a device is lost or stolen](lost-device.md) for the complete procedure.

## Joining from another network

An [invitation through a hub](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation)
adds a computer that is not on the local network. The version after 0.6.3
[cannot do that yet](../bus-joining.md#not-built): there, add the computer while it is on the local network.
