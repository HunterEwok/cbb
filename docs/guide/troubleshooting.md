<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Troubleshooting

For anyone whose devices are not syncing, failing to pair, or returning errors. Each entry below
lists the **symptom**, **cause**, and **fix**.

## Start with diagnostics

Before changing settings, check what Connect Beyond Borders reports:

- **In a phone or desktop app:** Open **Settings**, turn on **Advanced settings**, and check **Why
  it does not sync** for a plain-language explanation and next step. To show underlying technical
  errors under short messages, tap **Version** seven times in **Settings** and turn on **Show
  error details**.
- **In a terminal:** Run `cbb status` to see whether the service is running, your group status,
  connected devices, and internet-sync state. Prefix any command with `CBB_DEBUG=1` (on Windows
  PowerShell, run `$env:CBB_DEBUG = "1"` first) to print the underlying error:

  ```sh
  CBB_DEBUG=1 cbb status
  ```

- **Check service logs:** On Linux, run `journalctl -u cbb` for the service and
  `journalctl --user` for the desktop clipboard agent. Log paths for macOS, Windows, FreeBSD, and
  OpenWrt are in [Devices, ports and files](../reference/devices.md#files-and-logs), and debug
  switches for every component are in [Error messages and details](../reference/errors.md).

## Commands and service

### "the Connect Beyond Borders service is not running"

- **Cause:** The background service is stopped or failed to start.
- **Fix:** Start the service for your operating system and inspect its log if it exits again:
  - **Linux:** `sudo systemctl start cbb` (rootless: `systemctl --user start cbb`)
  - **macOS:** `sudo launchctl kickstart -k system/tools.cbb`
  - **Windows (administrator PowerShell):** `Start-Service cbb`
  - **FreeBSD:** `sudo service cbb start`
  - **OpenWrt:** `/etc/init.d/cbb start`

### "permission denied" on the control socket after installing

- **Cause:** The installer added your user account to the `cbb` group (`_cbb` on macOS), and new
  group memberships take effect only after your next sign-in.
- **Fix:** Log out and log back in (on Windows, open a new terminal window). Until you sign in
  again, run commands with `sudo cbb ...`.

### "This device's storage is full"

- **Cause:** The disk has no room left, or your quota on it is used up, so CBB saves no change
  and sends no copy.
- **Fix:** Free up some space and do it again. If that does not help, restart the device, or on a
  computer the service: a group that did not start for lack of room starts only then.

### "The saved group of this device is damaged"

- **Cause:** A file of the group on this device is missing or does not open. The other devices are not
  affected.
- **Fix:** Run `sudo cbb leave` on the computer (or tap **Leave the group** in the app), then pair the
  device again. On the main device take the group back with its recovery key instead:
  `sudo cbb recovery` ([If a device is lost or stolen](lost-device.md)).

### `cbb status` says that the owner key signed two different states of the group

- **Cause:** Somebody has a copy of the group's owner key, or the main device was put back from an old backup and
  changed the group again.
- **Fix:** Move the group to another phone or computer with the recovery key: that makes a new owner key
  ([Move the group](lost-device.md#2-if-it-was-the-main-device-move-the-group)). If somebody else could have got into the
  old main device, leave it out of the group in the same step.

## Devices do not see each other on the local network

### `cbb status` warns that devices on the local network cannot connect to this computer

- **Cause:** The computer's firewall blocks incoming **TCP port 8764** (or your custom member
  port) or **UDP port 5353** (mDNS).
- **Fix:** Re-run the installer and answer `y` to the firewall prompt, or add the rules manually
  using the commands in [Installing: the firewall](install.md#the-firewall).

### `cbb status` says that the other computers cannot find this one

- **Cause:** Computers announce themselves and accept local connections only on trusted networks. If you replaced your router or changed subnets, the computer treats the network as
  unfamiliar.
- **Fix:** Mark the current network as a local network: run `sudo cbb network` on the computer, or
  click **Trust this network** in the Mac app or tray app.

### Devices are on different subnets or VLANs

- **Cause:** Local network discovery (mDNS) does not cross routers between separate subnets (for
  example, `192.168.0.x` and `192.168.20.x`).
- **Fix:** Turn **Internet** on, on the devices of both networks ([Over the internet](over-the-internet.md)), run `cbb` on
  a router connected to both subnets, or pass `-peer HOST:PORT` to the service on a small device
  ([Small devices](../../member/README.md#install)).

### Devices on Wi-Fi cannot connect to each other at all

- **Cause:** The router has **Guest Wi-Fi** or **AP / client isolation** enabled, which prevents
  wireless devices from communicating directly.
- **Fix:** Move your devices to your main local Wi-Fi network or disable client isolation on the
  router.

### Two devices are online but never exchange copies

- **Cause:** One device is in a different group, **Sync** is off, or the device is muted.
- **Fix:**
  - Check **Sync** on both devices (`cbb status` or **Home** in the app) and make sure neither
    device is muted.
  - Check the group tag in `cbb status`. If a computer is in the wrong group, run `sudo cbb leave`
    on it, pair it with the right group, and remove its old entry from the wrong group.

### `cbb status` or the app says this device was removed from the group

- **Cause:** The group's main device removed this one, so all other group members refuse its connections.
- **Fix:** Run `sudo cbb leave` on the computer (or tap **Leave the group** in the phone or
  desktop app), then pair the device again as a new device.

## Pairing fails

### The digits are wrong, or the code is over

- **Cause:** The code and the digits of a new device are good for 5 minutes, and after one wrong try
  the digits change.
- **Fix:** Show new ones on the new device (**Show new digits** in an app, Enter in the terminal of
  `cbb pair`) and type all eight digits on the group's main device, or scan the QR code there.

### Phone cannot reach the computer after scanning the QR code

- **Cause:** The phone and computer are on different networks, the computer's firewall blocks TCP
  port 8764, or iOS Local Network access is denied.
- **Fix:**
  1. Confirm both devices are on the same local Wi-Fi or LAN.
  2. Verify the computer's firewall allows TCP port 8764 ([the firewall](install.md#the-firewall)).
  3. On iPhone, enable **Settings > Privacy & Security > Local Network > CBB**.

## Sync over the internet

### A device does not reach the server

- **Cause:** One of these:
  - **Internet** or **Sync** is off on the device, or the device has no internet.
  - The network you are visiting blocks the connection, or wants you to sign in on a web page first.
  - The system's outbound network rule of a computer does not have the server yet.
  - The clock of the device is wrong, so it does not take the certificate of the server.
  - A server of your own is off, its port is closed, or your public address changed.
- **Fix:**
  1. Run `cbb global` on a computer to read which server the group has and the exact failure. On a phone, open
     **Why it does not sync**.
  2. If `cbb global` says that the system's outbound network rule lags behind, run `sudo cbb global
     allow` on that computer.
  3. If it works on mobile data and not on this network, see
     [Networks that block connections](blocked-networks.md).
  4. Check a server of your own: that it runs, that the machine's firewall and your router let its TCP port through
     (8765, or the one you gave), and that the address in its link is the public address your router shows now. A domain
     name that your router keeps up to date spares you a new link. See [A server of your own](../admin/server.md).
  5. If the device was off for long while the group got another server, connect it to the local network once, next to
     another device of the group.
  6. To log the details on Linux, set `CBB_DEBUG=1` on the service and restart it:

     ```sh
     sudo systemctl edit cbb
     ```

     Add these lines, save, and restart:

     ```ini
     [Service]
     Environment=CBB_DEBUG=1
     ```

     ```sh
     sudo systemctl restart cbb
     ```

     Then inspect `journalctl -u cbb`.

### The server is connected, but a copy does not arrive

- **Cause:** One of these:
  - The other device has **Internet** off.
  - The two devices never met on the local network, and both turned **Internet** on after the last change of the group.
  - One of them was off or asleep when the other one joined, and the main device was not on since.
  - The device slept longer than the copy lives, 5 minutes by default.
  - It is an image or a file, and your group uses `cbb.tools`, which carries none.
- **Fix:** Turn **Internet** on there. Turn the main device on. Bring both devices to one local network once, with
  **Internet** on, or change something in the group on the main device, such as the rights of a device. Send images and files
  on the local network or over [a server of your own](over-the-internet.md#a-server-of-your-own).

## Phones

### Android: "Restricted setting" blocks turning on the accessibility service

- **Cause:** Android 13 and later restrict accessibility permissions for apps installed from an
  APK outside an app store.
- **Fix:** Open Android **Settings > Apps > CBB** (App info), tap the **⋮** menu in the top
  corner, tap **Allow restricted settings**, and then turn on **Clipboard sync** in Accessibility
  settings.

### Android: copies from computers stop arriving in the background

- **Cause:** Battery optimization stopped the app's background foreground service.
- **Fix:** Open Android **Settings > Apps > CBB > Battery** and set it to **Unrestricted**.

### iPhone: iOS asks for paste permission every time you sync

- **Cause:** iOS defaults **Paste from Other Apps** to **Ask**.
- **Fix:** Open iPhone **Settings > Apps > CBB > Paste from Other Apps** and choose **Allow**.

### Aurora OS 5: admin PIN is locked

- **Cause:** On an Aurora OS 5 main device, seven wrong admin PIN attempts permanently lock the
  main key's storage in the phone's secure element. The lock outlives leaving the group.
- **Fix:** This phone cannot change the group any more. If you have the group's recovery key, move
  the group to another device
  ([If a device is lost](lost-device.md#2-if-it-was-the-main-device-move-the-group)). This phone
  can be a main device again only after you reinstall **CBB**.

## Still stuck

Open a [GitHub issue](https://github.com/HunterEwok/cbb/issues) and include:

- The output of `CBB_DEBUG=1 cbb status` (and `cbb global` for problems over the internet)
- The relevant lines from the service or app log
- The operating systems and Connect Beyond Borders versions involved

Remove any copied text, personal addresses, or device names you do not want to share. Report
security vulnerabilities privately by following [SECURITY.md](../../SECURITY.md).
