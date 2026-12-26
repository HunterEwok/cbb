<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Over the internet

For anyone who wants their devices to keep syncing outside their local network. On this page, you make one
of your computers a **hub** and turn on syncing over the internet on your other devices.

> With release 0.6.3 a group reaches its hub in another way, and that release cannot meet the version on
> this page. Its steps are in [its own guide](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/over-the-internet.md).

On the local network, your devices connect directly. Over the internet, they meet at the hub: it passes on what
your devices send each other and keeps it for a device that sleeps. The hub's server cannot read any of it. See
[How it works](how-it-works.md#over-the-internet-the-hub) and [Privacy: who sees what](privacy.md).

## 1. Choose the hub

A **hub** is a computer, a router or a small board of your group that runs Linux, OpenWrt, macOS or FreeBSD. A
Windows computer, a phone, a watch and a [Linux install without root](install.md#without-sudo-rootless) are
never a hub.

- **It stays on.** Pick a home server, a NAS, a router or a Raspberry Pi. While the group's hub is off, your devices
  sync on the local network only.
- **The internet reaches it.** The hub needs a public IPv4 address of its own, or a router with one that
  forwards a TCP port to it.
- **There may be several.** When the hub does not answer for a minute, a device goes to the next one it knows.

## 2. Turn it on, on the hub

Run these commands on the hub. On an OpenWrt router you are `root` already, so leave out `sudo`.

1. Turn on syncing over the internet and agree to it:

   ```sh
   sudo cbb global on
   ```

   **Result:** A computer with a public address of its own is a hub now, and you can skip the next two steps.

2. Behind a router, name the address by which the internet reaches your network, and a port:

   ```sh
   sudo cbb global hub 203.0.113.7:8765
   ```

   A domain name that leads to your network works as well. The command asks whether to open the port in this
   computer's firewall.

3. In your router's settings, forward that **TCP port** to the hub. Look for **Port Forwarding** or **Virtual
   Server**.

The apps have the same switch: turn **Internet** on in the Mac app or the tray app. On the page of another
computer of yours, **Make it a hub** makes it one, once its own user has turned **Internet** on there and
an address leads to it.

## 3. Turn it on, on the other devices

A device learns of the hub when it meets your group on the local network, so do this there.

- **Computers and small devices:** Run `sudo cbb global on`, or `cbb global on` in an administrator terminal on
  Windows. In the Mac app or the tray app, turn **Internet** on.
- **Phones:** Open **CBB** and turn **Internet** (the globe) on from **Home**. A phone syncs over the internet while
  its app may run: on Android also in the background, on the other phones while the app is open.

## 4. Check it

1. Run this on each computer. It says whether syncing over the internet is on, which hub the device uses, and any
   error:

   ```sh
   cbb global
   ```

2. Turn off Wi-Fi on a phone, so that it uses mobile data, and copy a line of text.

   **Result:** The text arrives on your other devices.

If it does not, see [Troubleshooting: sync over the internet](troubleshooting.md#sync-over-the-internet).

## When the internet cannot reach your network

Many internet providers put several homes behind one public address (carrier-grade NAT). No port forwarding
helps there: ask the provider for a public IPv4 address. Until then your devices sync on the local network only.

## No computer for a hub

A group of phones alone syncs on one local network, while the apps are open. To sync over the internet, add a
computer, a router or a small board that can be a hub.

## What goes through the hub

Copies, remote pastes, quick actions and files go through the hub as they do on the local network. A device that
sleeps gets a copy when it wakes up, as long as the copy still lives; files need both devices awake.

## A computer that is not on the local network: an invitation

A new device joins on the local network of the main device or of an admin. It cannot be invited from another network
yet.

## Turning it off

- **Stop a computer being a hub:** Run `sudo cbb global hub off` on it, or `sudo cbb global hub off -on NAME` on
  another computer of yours. In the apps, open its page and choose **Stop being a hub**. Your devices go to the next hub. When there
  is none, the command refuses until you add `-yes`, because syncing over the internet ends with it.
- **Turn it off on a device:** Run `sudo cbb global off`, or turn **Internet** off in its app. The device syncs on
  the local network only, and a hub stops being one.
