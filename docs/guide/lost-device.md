<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# If a device is lost or stolen

For anyone whose phone, computer, or other group device is lost or stolen. On this page, you
remove the lost device, move the group to a new main device if your main device is gone, and
turn off remote features on your remaining devices.

Remove a missing device as soon as you notice it is gone. Your remaining devices stay in the group
and continue syncing without needing to pair again.

## 1. Remove the lost device

Only the group's **main device** removes a device, an admin included. The others then refuse
connections from it and give it no more copies. Nobody can remove the main device: if that is the
one you lost, go on with [section 2](#2-if-it-was-the-main-device-move-the-group).

- **When the main device is a phone:**
  1. Open **CBB** and tap the lost device on **Home**.
  2. Tap **Remove** and confirm with your face, fingerprint, passcode, or (on an Aurora OS 5 main
     device) your admin PIN.
- **When it is a computer (terminal):**

  ```sh
  sudo cbb remove NAME
  ```

  Replace `NAME` with the device's name or device ID from `cbb status` (omit `sudo` in an
  administrator terminal on Windows). When several devices are lost, name all of them in this one command.
- **When it is a computer (Mac app or tray app):** Open the lost device's details pane,
  click **Remove**, and confirm.

The removal counts at once, also when no other device is on.

**Result:** Every connected device refuses the removed device immediately, and offline devices
refuse it as soon as they reconnect. A removed device can rejoin only by pairing again as a new
device.

## 2. If it was the main device: move the group

The **main device** holds the group's main key. If the main device is lost or broken, move the
group to another device using your group's **recovery key**—the printed recovery sheet or the YubiKey
you saved when you created the group. A device that is in no group can take the group over too, such as a new
phone: for that, a phone or computer of the group has to be on in the same local network.

The move gives the group a new recovery key: keep it in a safe place. Destroy the used one as soon
as CBB names a device that has the new copy of the group: until then it can still move the group,
and somebody who finds it could act as your main device. On a computer `sudo cbb recovery -destroy`
does it: it erases the key from the YubiKey, or asks whether the sheet is destroyed.

After the move look at the list of devices. If it has a device that you removed earlier, remove it
again.

If the new main device is lost too, before CBB named a device with the new copy of the group, you
need both recovery keys: the one you moved the group with, and the one that this move gave you. Take
a device that was off or elsewhere during that move, or a new one; `cbb recovery` asks for the
second key, and the iPhone, iPad and Mac apps take it under the list of devices (**Add an earlier key**). Devices that the lost main device added have to be added again.

To see which phones and computers have the newest copy of the group, which a move needs, run `cbb group-copy` on a main
device that is a computer.

Nobody can move the group without the recovery key, not even an admin. If you do not have the
recovery key, you cannot move the group: leave the old group on each remaining device (`sudo cbb
leave` or **Leave the group** in the app), create a new group, and pair your devices again.

### Move the group to a phone in the group

1. On another phone that is already in your group, open **CBB** and go to **Settings > Move the
   group to this device**.
2. Provide the recovery key:
   - **Recovery sheet:** Scan the QR code on the sheet or type its text.
   - **YubiKey:** Hold the YubiKey to the phone (NFC) or plug it into the USB-C port (on Aurora
     OS, USB-C only), enter its PIN, and touch the YubiKey when prompted.
3. Review the list of devices in the group and untick the lost main device (and any other device
   you want to exclude). Tap **Continue**.
4. Keep the group's new recovery key: **Write on a sheet** or **Write to YubiKey**. Then confirm with your
   face, fingerprint or passcode.

On a Mac the steps are the same: **Settings > Move the group to this device**. On an iPhone, iPad or Mac in no
group, choose **Restore a group** on the start screen. The apps for Android, HarmonyOS and Aurora OS stop after
step 3 for now, and nothing changes in the group: move it to an iPhone, an iPad or a computer.

**Result:** This phone becomes the group's main device immediately with a new main key. Every
ticked device stays in the group and follows the new main device as soon as it connects; every
unticked device is excluded and refused by the group.

### Move the group to a computer

1. On another computer, in your group or in none, open a terminal (as administrator on Windows) and run:
   - **With the recovery sheet:**

     ```sh
     sudo cbb recovery -leave LOST-DEVICE
     ```

   - **With a YubiKey** (requires `pcscd` on Linux and FreeBSD):

     ```sh
     sudo cbb recovery -yubikey -leave LOST-DEVICE
     ```

   Repeat `-leave NAME` for each device you want to exclude.
2. If the computer has no security chip, `cbb` asks whether the group's main key may lie in a file.
   Whoever copies that file can act as your main device, so answer yes only on a computer you trust.
3. Type the recovery key from the sheet, or enter the YubiKey's PIN and touch it when it blinks.
4. Review who stays and who leaves, and confirm. The list marks the old main device.
5. Print or write down the new recovery key, and confirm that you kept it. With `-yubikey` the new key goes
   onto the YubiKey in place of the sheet.

**Result:** The computer is the group's new main device. Every listed device stays and follows it as
soon as it connects, and every excluded device is refused. Until the last step nothing changes, so you can
stop at any time.

## 3. Turn off remote features if needed

Removing the lost device stops it from acting in your group. If you cannot remove it right away,
or want to lock down your remaining devices immediately, turn these features off
from another device of the group:

| Feature | Command on an admin computer | In an admin phone app |
|---|---|---|
| [Remote paste](remote-paste.md) | `sudo cbb paste-receive off -on DEVICE` (or `-all`) | Open the device page and turn remote paste off |
| [Quick actions](quick-actions.md) | `sudo cbb action off -on DEVICE` (or `-all`) | Open the device page and tap **Turn all off** |
| [Sync over the internet](over-the-internet.md) | `sudo cbb global off -on DEVICE` | Open the device page and turn syncing over the internet off |

**Result:** The affected devices disable those features immediately. Only each device's own user
can turn them back on locally.

## What a thief can access

What someone who steals your device can obtain depends on where that device stores its keys (see
[Keys and attestation](keys.md)):

- **Keys in hardware** (phones with a security chip, Macs with Apple silicon or a T2 chip, and
  Linux or Windows PCs with a TPM 2.0): The keys cannot be copied off the device. On phones, the
  main key signs only after your face, fingerprint, passcode, or (on Aurora OS 5) your admin PIN.
- **Keys in files** (Intel Macs without a T2 chip, Linux and Windows PCs without a TPM, FreeBSD,
  small devices, Aurora OS 4 and Sailfish OS phones, and rootless Linux installs): Anyone who can
  read the disk can copy the key files and impersonate that device until you remove it. Keep full-disk
  encryption enabled (FileVault, BitLocker, or LUKS).

Connect Beyond Borders keeps no clipboard history. Ordinary copies expire after the group's copy
lifetime (5 minutes by default), and hidden texts, such as passwords, after 60 seconds by default.
