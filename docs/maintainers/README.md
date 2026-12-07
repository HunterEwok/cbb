<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Maintaining

For the project maintainer. This page documents repository settings, GitHub Actions workflows,
release procedures, offline signing keys, server monitoring, abuse handling, and platform
distribution that live outside the source tree. Checked boxes mark one-time settings that are
already in place.

| Page | Contents |
|---|---|
| [Repository](repository.md) | Account, Repository settings (General, Moderation, Code security, Actions, Environments, Rulesets, Release secrets) |
| [CI](ci.md) | CI, Dependencies and SDKs, Workflow rules |
| [Releases](releases.md) | Releases (Prepare and publish a release, Release archives, Test builds, What a release is built from, A rehearsal of a release) |
| [Signed releases](signed-releases.md) | Signed releases (Root keys and release keys, Channel key and automatic renewal, Publishing with release-sign, Entry points and server key pins, Renewal reminders and key compromise, The status key, TPM makers' certificates, Two signatures: Hardware post-quantum halves (Mac), Server post-quantum halves (`cbb.tools`)) |
| [Server](server.md) | Watching cbb.tools (An abuse report), Backups (Restore one file, Restore the whole server), Ways out carry only cbb |
| [Distribution](distribution.md) | Homebrew, winget, The OpenWrt feed, The ZX Spectrum Next's files, The mirror |
| [Signing for Windows](signing-windows.md) | Signing for Windows |
| [Signing for macOS](signing-macos.md) | Signing for macOS (Command-line binaries, Mac app and `.pkg` installer, iPhone app to TestFlight, Apple Developer account inventory) |
| [Android](android.md) | Android signing key, Firebase for push (The push service's VAPID key) |
| [Bug reports and the collector](bugs-and-collector.md) | Bug reports, The collector |
| [Signing for Aurora OS](signing-aurora.md) | Signing for Aurora OS |
| [Publishing to the stores](stores.md) | Publishing to the stores (What each release does: `apps/stores.toml`, Release to everyone, The sets to upload by hand, The store pages, Keys) |
| [F-Droid](f-droid.md) | F-Droid |
| [Google Play](play.md) | Google Play |
| [RuStore](rustore.md) | RuStore |
| [AppGallery](appgallery.md) | AppGallery |
| [Sailfish OS stores](sailfish.md) | Sailfish OS stores |
| [Signing for HarmonyOS](signing-harmony.md) | Signing for HarmonyOS |
| [Store pictures](store-pictures.md) | Store pictures |

The [test bench](testbench.md), its [catalogue](testbench-catalogue.md),
[functions](testbench-functions.md) and [cases](testbench-cases.md), and the
[security audit](security-audit.md) are on pages of their own in this directory.
