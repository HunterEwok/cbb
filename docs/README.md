<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Documentation

Choose the section that matches your task. Each page states at the top who it is for.

## Using Connect Beyond Borders

User guides in plain language for anyone sharing a clipboard across phones and computers.

| Document | Contents |
|---|---|
| [Quick start](guide/quickstart.md) | Set up the phone app, install on your first computer, and share your clipboard. |
| [How it works](guide/how-it-works.md) | Group roles, end-to-end encryption, and diagrams of how devices connect on the local network and over the internet. |
| [Installing](guide/install.md) | Install, update, verify checksums, configure firewalls, and uninstall on Linux, macOS, Windows, FreeBSD, OpenWrt, and Docker. |
| [The apps](guide/apps.md) | Phone, tablet, watch, Android TV, and desktop apps across all platforms. |
| [Over the internet](guide/over-the-internet.md) | Sync outside the local network too, over `cbb.tools` or a server of your own. |
| [Networks that block connections](guide/blocked-networks.md) | What a network sees of the way to the server, and what helps where it blocks it. |
| [Images, files and formatted text](guide/images-and-files.md) | Supported content types, per-device size limits, and sending or saving files. |
| [Remote paste](guide/remote-paste.md) | Paste text, images, or files from an admin device into the focused app on another computer. |
| [Keyboards and TVs](guide/keyboards-and-tvs.md) | Type into a TV, tablet, game console, or computer as a Bluetooth or USB keyboard, or as a TV remote. |
| [The lab](guide/lab.md) | Experimental features: keyboards, TV remotes, Arduino Nano ESP32, and ZX Spectrum Next. |
| [Quick actions](guide/quick-actions.md) | Lock, sleep, restart, or run approved actions on a computer from an admin device. |
| [Privacy: who sees what](guide/privacy.md) | What networks, servers, update checks, push services, and app stores can observe. |
| [Keys and attestation](guide/keys.md) | Where each device stores its keys, how hardware attestation works, and what a key in a file means. |
| [If a device is lost or stolen](guide/lost-device.md) | Remove a lost device, and move the group to a new main device. |
| [Without the app](guide/without-app.md) | Create and manage a group held by a computer, and pair over SSH or a VPN. |
| [Troubleshooting](guide/troubleshooting.md) | Diagnose logs, firewalls, pairing failures, and cross-network issues. |

## Running servers and many devices

How-to guides for administrators running self-hosted servers, routers, NAS appliances, or small
devices.

| Document | Contents |
|---|---|
| [Running your own servers](admin/self-hosting.md) | Which servers a group needs, and the forwarder and blind relay of release 0.6.3. |
| [A server of your own](admin/server.md) | Run the server where the devices of your group meet over the internet, give the group its link, and move it. |
| [Upgrades and backups](admin/upgrade-and-backup.md) | Upgrade releases, choose what to back up, recover a lost device or main device, and move your own server. |
| [Routers and FreeBSD](admin/routers.md) | Install, configure interfaces and firewalls, and verify Connect Beyond Borders on OpenWrt, OPNsense, and FreeBSD. |
| [Hardening](admin/hardening.md) | Strengthen a group beyond default security settings, with trade-offs for each option. |
| [Docker image](../packaging/docker/README.md) | Run the containerized service on a NAS, home server, or public server. |
| [Small devices](../member/README.md) | Build, install, and run `cbb` without `cbb-helper` on small Linux devices and routers. |

## Reference

Exact specifications and lookup tables without background rationale.

| Document | Contents |
|---|---|
| [Command reference](reference/cli.md) | Every `cbb` command, flag, and installer option. |
| [Settings and environment variables](reference/config.md) | Settings files and the `CBB_*` environment variables. |
| [Devices, ports and files](reference/devices.md) | Platform capabilities, network ports, and file and log paths. |
| [Limits and lifetimes](reference/limits.md) | Size limits, rate limits, timeouts, key lifetimes, and server caps. |
| [Versions and compatibility](reference/compatibility.md) | Cross-version compatibility rules and what updates preserve. |
| [Error messages and details](reference/errors.md) | Error display, exit codes, and diagnostic switches across components. |
| [Glossary](reference/glossary.md) | Definitions of user-facing and protocol terms. |
| [Changelog](../CHANGELOG.md) | Release history and user-visible changes. |
| [Security policy](../SECURITY.md) | How to report a security vulnerability privately. |

## For engineers

Architecture, wire specifications, security analysis, and testing guides for contributors,
implementers, and security reviewers.

| Document | Contents |
|---|---|
| [Design](design.md) | System architecture (arc42): goals, context, building blocks, runtime, deployment, cross-cutting concepts, quality, and risks. |
| [Threat model](threat-model.md) | Assets, adversaries, trust boundaries, threats with defences and source locations, and residual risks. |
| [On the bus](bus.md) | The core's second level on the Ciphered Private Bus: its parts, its records, how devices find each other and keep in touch. |
| [The exchange between devices](bus-exchange.md) | What devices say to each other in the protocols of the bus: copies, files, the way through a mailbox, and which copy is current. |
| [The owner of a group](bus-owner.md) | How a group is made on the bus, its owner key and recovery key, and where each is kept. |
| [Joining a group](bus-joining.md) | How a new device and the host find each other, what the person carries between them, and what happens when it fails. |
| [Settings, commands and leaving](bus-group.md) | What the devices of a group on the bus say to each other beside copies: the group's settings, commands, what is turned off, leaving. |
| [The server with mailboxes](mailbox.md) | The requests and answers between a device and the server. |
| [The settings of that server](mailbox-settings.md) | The file with everything that the server may hold, and what is not in it. |
| [The device's side of that server](mailbox-client.md) | How a device checks the server, asks it, waits, connects again, and what it says when that fails. |
| [Waking a closed phone](wake.md) | The service that asks Apple, Google, Huawei and UnifiedPush to wake a phone: its requests, the address of a phone, and what it writes down and sees. |
| [Protocol](protocol.md) | The texts and files beside the bus: names, the control socket, the recovery sheet, signed releases, attestations, and registries. |
| [The core's entry point](core-api.md) | Byte-in/byte-out ABI (`cbb_core::api` through `ffi/`) used by phone apps and external bindings, plus error codes. |
| [The app API](api.md) | The Protobuf messages between an app's screens and its engine (in the `cbb` service, in the app through `ffi/`, or a fake), errors, compatibility, and the contract vectors. |
| [The shared screens](screens.md) | The logic of the apps' screens in one place: how it works, its names and examples, and how to add a screen. |
| [HTTP/2 in the core](http2.md) | The core's HTTP/2 for both sides: how a caller uses it, and its limits. |
| [Cryptography](cryptography.md) | Every cryptographic primitive, library, key type, size, lifetime, and storage location. |
| [Keys in the TPM](tpm.md) | How `cbb` uses the TPM of a Linux or Windows computer: the commands, the protected session, how a chip is known again, the errors. |
| [Testing](testing.md) | Test levels, interoperability vectors, cross-implementation tests, and the test bench. |
| [Differential fuzzing](differential.md) | How CI compares the three parser implementations (Go, Rust core, Kotlin kit), runs native fuzzers, and promotes failures to test vectors. |
| [Platform parity](parity.md) | Capability matrix by device class (computers, phones, small devices) and real-hardware testing status. |
| [The app scenario](scenario.md) | What a person sees and does on every screen of every app and the console, as numbered rows the API and the scenario tests follow. |
| [What every screen has in common](scenario-common.md) | The scenario's states on every screen, the actions that wait for another device, and the kinds of devices. |
| [The Flatpak of the Linux app](flatpak.md) | How the project's own Flatpak is built and checked, what it may reach on the computer and why, and what it cannot do. |
| [App specification](apps.md) | Behavior and user interface specification for the phone and desktop apps. |
| [What is planned](planned.md) | What the project intends to build next, by kind of device. |
| [Contributing](../CONTRIBUTING.md) | Repository conventions, build commands, and test suites for every component. |
| [Releases and their checks](releases.md) | How to check the signatures of a release by hand, and what GitHub checks. |
| [Your own build and your own keys](own-build.md) | How to replace pinned release keys and update addresses in a custom build, and how to verify reproducible releases. |
| [The servers' budget](relay-budget.md) | What strangers can make the project's servers do, how their traffic is watched, and how abuse is handled. |
