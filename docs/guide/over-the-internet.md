<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Over the internet

For anyone who wants their devices to keep syncing outside their local network. On this page, you turn on
**Internet** on your devices and choose the server where they meet.

> With release 0.6.3 a group goes over the internet in another way, and that release cannot meet the version on
> this page. Its steps are in [its own guide](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/README.md).

On the local network, your devices connect directly. Over the internet, they meet at a **server**: it passes on what
your devices send each other, and keeps it up to an hour for a device that sleeps. The server cannot read any of it. See
[How it works](how-it-works.md#over-the-internet-the-server) and [Privacy: who sees what](privacy.md).

## 1. Turn it on, on each device

Each device has its own switch, and only its own user turns it on. A device that joins your group has it on already; on the
device where you made the group, and wherever you turned it off, turn it on. Nothing else needs to be set up.

- **Phones:** Open **CBB** and turn **Internet** (the globe) on from **Home**. A phone syncs over the internet while
  its app may run: on Android also in the background, on the other phones while the app is open.
- **Mac app and tray app:** Turn **Internet** on.
- **Terminal:** Run `sudo cbb global on`. On Windows, run `cbb global on` in an administrator terminal. On an OpenWrt
  router you are `root` already, so leave out `sudo`.

Turn **Internet** on while your devices are together on the local network: there they tell each other where they are
reached. Two devices that did not meet there since find each other in one of these ways:

- **The main device tells them.** Whenever you change the group there, for example when you add a device, all devices hear
  where the ones are that use the internet by then. After that the two need neither the main device nor the local network.
- **One of them turned Internet on later.** It finds the other one at once, if the group already knew where that is. If
  both turned it on after the last change of the group, they find each other after the next one.

A device that was off or asleep while another one joined hears of the new one from the main device, so that has to be on
once.

## 2. Check it

1. Run this on a computer. It says whether syncing over the internet is on, which server your group has, whether this
   device is connected to it, and any error:

   ```sh
   cbb global
   ```

2. Turn off Wi-Fi on a phone, so that it uses mobile data, and copy a line of text.

   **Result:** The text arrives on your other devices.

If it does not, see [Troubleshooting: sync over the internet](troubleshooting.md#sync-over-the-internet).

## Which server

A group uses one server, and all its devices use the same one. There are two kinds, and both do the same:

| | `cbb.tools` | A server of your own |
|---|---|---|
| Who runs it | The project | You |
| Your group has it | From the start | Once you give the group its link |
| Texts, remote pastes and quick actions | Yes | Yes |
| Images and files | No | Yes |
| The longest text that waits for a sleeping device | About 64 KB | About 128 KB |
| Can read your copies | No | No |

## A server of your own

Set one up when you want to send images and files over the internet, or when you want no server of somebody else on the
way. It needs a computer, a router or a rented machine that is always on, runs Linux, macOS, FreeBSD or OpenWrt, and can be
reached from the internet. It does not have to be a device of your group.

1. Install the server and print its link: [A server of your own](../admin/server.md) has the steps.
2. On the main device of your group, run this command, paste the link, and confirm:

   ```sh
   sudo cbb global server -
   ```

   **Result:** The command tries the server first. Then all devices of the group go to it by themselves.

3. If a Linux or Windows computer says that its system does not let it reach the new server, run
   `sudo cbb global allow` on it. On Windows, use an administrator terminal, without `sudo`.

What to know about it:

- **The link is a secret.** Whoever has it may use the room of your server, but reads nothing there.
- **When your server is off,** your devices sync on the local network only, and each one says that the server does not
  answer. They do not go to `cbb.tools` by themselves.
- **Inside your home,** the public address of the server may not work: some routers do not lead a connection back in.
  Devices on the same network do not need the server.
- **A main device that is a phone** cannot take the link yet.
- **Back to `cbb.tools`:** Run `sudo cbb global server default` on the main device.

## What goes over the server

Texts, remote pastes and quick actions go over the server as they do on the local network. A device that sleeps gets a
copy when it wakes up, as long as the copy still lives. A quick action or a remote paste waits only 10 seconds.

Images and files go only over a server of your own, and only while both devices are on. With `cbb.tools`, bring both devices to
one network.

## A computer that is not on the local network: an invitation

A new device usually joins on the local network of the main device. When it is somewhere else, a phone as well as a computer,
the main device invites it. **Internet** has to be on there.

1. On the main device, make an invitation:

   - **Phone:** tap **+**, then **Send an invitation**. On Aurora OS it is in the pull-down menu.
   - **Mac app and tray app:** open **Add a device**, then **Send an invitation**.
   - **Terminal:** run `sudo cbb invite`. It writes the invitation into the file `cbb.cbbinvite` and waits; leave it
     open.

2. Send the QR code, the text or the file to whoever has the new device, in a way that only they read.
3. On the new device, open the invitation:

   - **Phone:** choose **Join with an invitation**, then scan its QR code or paste its text. On iPhone and Android you can
     also open its file.
   - **Mac app and tray app:** choose **Join with an invitation** and paste its text.
     The Mac app opens its file too.
   - **Terminal:** run `sudo cbb pair -invite cbb.cbbinvite`.

   **Result:** The new device shows a fingerprint, six groups of five digits.

4. The main device asks about the new one and shows a fingerprint too. Compare the two, for example over the phone, and
   say yes only when all the digits are the same.

   **Result:** The new device is in the group and syncs over the internet.

What to know about it:

- **An invitation is a secret,** good for one device and one hour. `cbb invite -for 24h` makes one for a day. If your
  group has a server of its own, the invitation has its secret path in it.
- **When you say no,** or another device came with the invitation first, it is over. Make a new one.
- **The main device may sleep** in between. The new device tries again by itself, less and less often, up to an hour
  apart. Keep its screen or its command open.
- **When the main device restarts** or you close the invitation there, it is over.

## Turning it off

Turn **Internet** off in the app, or run `sudo cbb global off`. The device then syncs on the local network only. Your
other devices keep their own switches.
