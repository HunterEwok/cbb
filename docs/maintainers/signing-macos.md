<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Signing for macOS

For maintainers. Command-line binaries, Mac app and `.pkg` installer, iPhone app to TestFlight and
Apple Developer account inventory.

## Command-line binaries

When `CBB_APPLE_DEVID_APP_P12`, `CBB_APPLE_DEVID_APP_PASSWORD`, and `CBB_ASC_*` are set in the
`release` environment, `.github/workflows/release.yml` signs `cbb` (`tools.cbb.cli`), `cbb-helper`
(`tools.cbb.helper`), `cbb-forward` (`tools.cbb.forward`), and `cbb-relay` (`tools.cbb.relay`) with
the **Developer ID Application** certificate and hardened runtime (`packaging/macos/sign.sh`), then
notarizes each binary with `notarytool` (`packaging/macos/notarize.sh`). Certificates live only in
a temporary per-step keychain (`packaging/macos/keychain.sh`). Without the secrets, binaries are
signed ad hoc. No binary carries entitlements (`sign.sh` rejects any signature with one). CI's
`buildmac` job signs pull request builds ad hoc with the same hardened-runtime flags and runs each
binary to verify startup.

## Mac app and `.pkg` installer

The `macos-app` job in `release.yml` combines the signed ARM64 and Intel slices of `cbb` and
`cbb-helper` with `lipo`, builds universal `CBB.app`, signs and notarizes `CBB.app`, packages both
with `packaging/macos/pkg.sh` signed by **Developer ID Installer** (`CBB_APPLE_DEVID_INSTALLER_P12`
and `CBB_APPLE_DEVID_INSTALLER_PASSWORD`), notarizes and staples `cbb-X.Y.Z.pkg`, and validates it
with `spctl --assess --type install`. Installing the `.pkg` copies `CBB.app` to `/Applications` and
runs `install.sh` non-interactively for the console user (preserving prior firewall and auto-update
answers). Without the secrets, the release omits `.pkg`. CI's `buildmac` job builds, installs, and
uninstalls an unsigned `.pkg` on every pull request.

The Mac app updates through the signed `.pkg`; planned Sparkle self-updates are tracked in
[Roadmap](../roadmap.md).

## iPhone app to TestFlight

The `testflight` job in `release.yml` (`apps/ios/testflight.sh`) archives the iPhone app with its
share extension, widgets, Apple Watch app, and notification service extension, signs all five
targets manually with **Apple Distribution** (`CBB_APPLE_DISTRIBUTION_P12`,
`CBB_APPLE_DISTRIBUTION_PASSWORD`) and their App Store provisioning profiles (`CBB_APPLE_PROFILES`,
a base64-encoded `.tar.gz` of the five `.mobileprovision` files matched by App ID), exports the
`.ipa`, and uploads it to App Store Connect using `CBB_ASC_*`. Its version is the numeric prefix of
the tag (for example `0.6.0` for `v0.6.0-rc.1`), and its build number is `GITHUB_RUN_NUMBER`. A
manual keys-check run from `main` builds and signs version `0.0.0` without uploading.

Every bundle carries the same privacy manifest, `apps/ios/PrivacyInfo.xcprivacy`: no tracking,
the push token and crash reports as data not linked to the person, and the reasons for the
required-reason APIs (defaults, file timestamps, the monotonic clock). Its data must match the App
Privacy answers in App Store Connect; `testflight.sh` refuses an archive whose app or extension
lacks it.

The App Store's screenshots come from CI's `ios-screens-iPhone` and `ios-screens-iPad` artifacts:
iPhone Home and a device's card (`PhoneHomeUITests`, 1206 × 2622, the required "iPhone with
Dynamic Island (medium display)" size as it is) and the iPad's sidebar, card and settings
(`PadUITests`, 13-inch, turned to landscape 2752 × 2064). The other slots are taken on the Mac's
newest simulators: the same tests on the largest iPhone (1320 × 2868) and on iPhone Duo (its
outer and inner displays), and the watch app launched with `-showcase`, which shows the same
made-up group, captured with `xcrun simctl io <device> screenshot` (Apple Watch Ultra, one size
for every language).

When the release is published, `published.yml` (job `app-store`) takes it on to the App Store with
`go run ./tools/stores appstore`: it waits until Apple has processed the build of the release run
(whose run number is the build number), takes the App Store version being prepared (renamed to the
release's version) or makes one, writes every locale's texts of `apps/ios/fastlane/metadata`
(`name`, `subtitle`, `description`, `keywords`, `promotional_text`, `support_url`,
`marketing_url`, `privacy_url`, and `copyright.txt` for the version) with the "What's new" of the
App Store's own release notes (`apps/ios/fastlane/metadata/<locale>/changelogs/<versionCode>.txt`,
written for the Apple apps and never taken from the Android notes, which name Android and Wear OS;
none on the app's first version, which Apple refuses), places the screenshots
of `apps/ios/fastlane/screenshots/<locale>/<set>/` through the App Asset Library, chooses the
build and sends the version to App Review, released as soon as it passes. Each screenshot is
uploaded once, found again by its SHA-256 in its reference name; a set goes to the placement group
whose sizes App Store Connect's reference data matches to its files (name the folder after a group,
such as `IPHONE_DYNAMIC_ISLAND_MEDIUM_PROFILE`, when several match), and a kind of device without
a set keeps what App Store Connect has. A pre-release stays out. Forms (age rating, App Privacy,
review notes) and the first submission's questions stay in App Store Connect; until the build
answers the encryption question the job stops before App Review and says so. Run `published` by
hand from `main` to check that the key finds the app.

The build carries the watch app, and Apple requires Apple Watch screenshots of such an app ("Required
for Apple Watch apps", one size in every language): App Review refuses the submission while App
Store Connect has none, and the job then shows Apple's message. Put them in
`apps/ios/fastlane/screenshots/<locale>/watch/` (the Mac's simulator shots above), or add them in
App Store Connect by hand, where the tool leaves them.

App Store Connect prompts for encryption export compliance on each uploaded build until
`ITSAppUsesNonExemptEncryption` is set in `Info.plist`. App Store provisioning profiles expire
annually: regenerate them in the Apple Developer portal and update `CBB_APPLE_PROFILES`.

## Apple Developer account inventory

Team `U2ZJ8F2JCJ` holds the following assets (all certificates generated on the maintainer's Mac
with dedicated keys via `openssl genrsa 2048` and CSRs—never Xcode automatic signing—and backed up
offline beside the other release keys):

- **Certificates**: Developer ID Application (binaries and `CBB.app`), Developer ID Installer
  (`.pkg`), Apple Distribution (TestFlight and App Store), and Apple Development (local testing on
  maintainer devices). Each `.p12` has its own password.
- **Identifiers**: App Groups `group.tools.cbb` and `group.tools.cbb.push`; App IDs `tools.cbb`
  (both App Groups, NFC Tag Reading, Push Notifications), `tools.cbb.share` (`group.tools.cbb`),
  `tools.cbb.widgets`, `tools.cbb.watchkitapp`, `tools.cbb.push` (`group.tools.cbb.push`), and
  `tools.cbb.mac`.
- **Provisioning profiles**: App Store profiles for the five iPhone App IDs (renewed yearly; edit,
  re-save, and re-download any profile after changing its App ID capabilities).
- **Keys**: App Store Connect API key (App Manager role) for CI, plus two APNs keys (Sandbox for
  development builds and Production for `cbb-push`).

Never revoke a Developer ID certificate when rotating it: revoking invalidates all previously
signed releases. Let the old certificate expire and sign future releases with the new one; existing
timestamped signatures remain valid.

To verify macOS signing and notarization without a release, trigger `release.yml` manually from
`main` with an empty tag input.
