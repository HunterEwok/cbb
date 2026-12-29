<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# What is planned

For anyone who wants to know what comes to Connect Beyond Borders. The list names what the project
intends to build. It is no promise, and the order may change. What works today is in the
[README](../README.md#status) and in [Platform parity](parity.md).

## On every device

- **Clipboard history.** Kept only on the device, encrypted, off until you turn it on, and without
  secrets.
- **Several groups on one device**, such as one for home and one for work.
- **Guests:** a device that leaves the group by itself on a day you choose.
- **A phone in the pocket.** A closed app learns of a new copy through a push that carries no text.
- **Remote paste onto phones.**

## Phones, watches and headsets

- **App stores:** the App Store, Google Play, F-Droid, RuStore and AppGallery, beside the downloads
  on GitHub.
- **Watches:** on Wear OS and HarmonyOS, the same actions as on the Apple Watch.
- **Apple Vision Pro:** the iPad app first, then an app of its own.

## Computers and routers

- **Mac:** updates inside the app, and a version for the Mac App Store.
- **Keys in the chip:** the main device's key in the TPM or the Secure Enclave of a computer, and
  proof from the chip's maker that a key is in it.
- **OpenWrt:** pages for the router's own web interface, and sync over the internet on 32-bit MIPS
  routers.

## Devices that are hard to type into

- **Remotes** for Samsung and LG televisions, and the TV remotes inside the phone apps.
- **Arduino Nano ESP32:** joining a group, receiving copies and updates over the air.
- **ZX Spectrum Next:** sound, files and screenshots from the group, and copying from the Next.
- **Other Arduino boards** with an ESP32 for their Wi-Fi.

## Sync over the internet

- **A connection like that of a browser.** Whoever watches the network cannot tell the way to the server from a visit to
  a website. It comes once rustls, the library of our TLS, lets a program shape its first message.
- **A server of your own from the phone.** The app of the main phone takes the server's link.

To suggest something or to help, see [Contributing](../CONTRIBUTING.md).
